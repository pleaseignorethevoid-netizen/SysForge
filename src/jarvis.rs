//! Jarvis: a free, offline assistant. Runs an open-weight model (Qwen3-4B-Instruct-2507,
//! Apache-2.0) inside SysForge with llama.cpp. No account, no API key, nothing leaves the PC
//! after the one-time model download.

use crate::tweaks::{TASKS, TWEAKS};
use eframe::egui::{self, Color32, RichText};
use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::model::{LlamaChatMessage, LlamaModel};
use llama_cpp_2::sampling::LlamaSampler;
use llama_cpp_2::token::LlamaToken;
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ---------------- Model definition ----------------

struct ModelSpec {
    label: &'static str,
    repo: &'static str,
    revision: &'static str,
    file: &'static str,
    size: u64,
    sha256: &'static str,
}

/// Pinned to a commit so the file can never change underneath us; verified by SHA-256.
const MODEL: ModelSpec = ModelSpec {
    label: "Qwen3 4B Instruct (2507), Q4_K_M · Apache-2.0",
    repo: "unsloth/Qwen3-4B-Instruct-2507-GGUF",
    revision: "a06e946bb6b655725eafa393f4a9745d460374c9",
    file: "Qwen3-4B-Instruct-2507-Q4_K_M.gguf",
    size: 2_497_281_120,
    sha256: "3605803b982cb64aead44f6c1b2ae36e3acdb41d8e46c8a94c6533bc4c67e597",
};

const N_CTX: u32 = 8192;
const MAX_NEW_TOKENS: usize = 1024;

fn models_dir() -> PathBuf {
    let dir = crate::util::env_path("LOCALAPPDATA")
        .unwrap_or_else(|| PathBuf::from("."))
        .join(r"SysForge\models");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn model_path() -> PathBuf {
    models_dir().join(MODEL.file)
}

// ---------------- Download ----------------

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .redirects(0)
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(60))
        .user_agent(concat!("SysForge/", env!("CARGO_PKG_VERSION"), " (model-downloader)"))
        .build()
}

/// Resolves the Hugging Face URL to its signed CDN location (which expires, so we do this per attempt).
fn resolve(agent: &ureq::Agent) -> Result<String, String> {
    let url = format!("https://huggingface.co/{}/resolve/{}/{}", MODEL.repo, MODEL.revision, MODEL.file);
    let resp = agent.head(&url).call().map_err(|e| e.to_string())?;
    if let Some(size) = resp.header("X-Linked-Size").and_then(|s| s.parse::<u64>().ok()) {
        if size != MODEL.size {
            return Err(format!("Unexpected model size from server ({size} bytes)."));
        }
    }
    match resp.status() {
        301 | 302 | 303 | 307 | 308 => {
            let loc = resp.header("Location").ok_or("Redirect without a location")?;
            Ok(if loc.starts_with("http") { loc.to_string() } else { format!("https://huggingface.co{loc}") })
        }
        200 => Ok(url),
        s => Err(format!("Unexpected HTTP status {s}")),
    }
}

fn download_once(
    agent: &ureq::Agent,
    part: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64),
) -> Result<(), String> {
    let cdn = resolve(agent)?;
    let mut offset = fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    if offset > MODEL.size {
        let _ = fs::remove_file(part);
        offset = 0;
    }
    if offset == MODEL.size {
        return Ok(());
    }
    let mut req = agent.get(&cdn);
    if offset > 0 {
        req = req.set("Range", &format!("bytes={offset}-"));
    }
    let resp = match req.call() {
        Ok(r) => r,
        Err(ureq::Error::Status(416, _)) => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    let mut file = OpenOptions::new().create(true).append(true).open(part).map_err(|e| e.to_string())?;
    match resp.status() {
        206 => {}
        200 => {
            file.set_len(0).map_err(|e| e.to_string())?;
            offset = 0;
        }
        s => return Err(format!("Unexpected HTTP status {s}")),
    }
    let mut reader = resp.into_reader();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("cancelled".into());
        }
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        offset += n as u64;
        progress(offset);
    }
    file.flush().map_err(|e| e.to_string())?;
    if offset < MODEL.size {
        return Err("Connection closed early".into());
    }
    Ok(())
}

fn sha256_file(path: &Path, progress: &mut dyn FnMut(u64)) -> Result<String, String> {
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 4 << 20];
    let mut done = 0u64;
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        done += n as u64;
        progress(done);
    }
    Ok(hex::encode(hasher.finalize()))
}

// ---------------- Inference engine (worker thread) ----------------

#[derive(Clone, PartialEq)]
enum Status {
    Missing,
    Downloading { done: u64, speed: f64 },
    Verifying { done: u64 },
    Loading,
    Ready { gpu: bool },
    Error(String),
}

enum Cmd {
    Load { gpu: bool },
    Generate { prompt_msgs: Vec<(String, String)> },
    Unload,
}

#[derive(Clone)]
struct ChatLine {
    user: bool,
    text: String,
}

struct Shared {
    status: Status,
    lines: Vec<ChatLine>,
    streaming: Option<String>,
    busy: bool,
    stats: Option<String>,
}

/// Streams valid UTF-8 out of token byte pieces (a character can span tokens).
struct Utf8Stream(Vec<u8>);
impl Utf8Stream {
    fn push(&mut self, bytes: &[u8]) -> String {
        self.0.extend_from_slice(bytes);
        match std::str::from_utf8(&self.0) {
            Ok(s) => {
                let out = s.to_string();
                self.0.clear();
                out
            }
            Err(e) => {
                let valid = e.valid_up_to();
                let out = String::from_utf8_lossy(&self.0[..valid]).into_owned();
                if e.error_len().is_some() {
                    self.0.clear(); // invalid bytes: drop them
                } else {
                    self.0.drain(..valid);
                }
                out
            }
        }
    }
}

fn build_prompt(model: &LlamaModel, msgs: &[(String, String)]) -> String {
    let chat: Option<Vec<LlamaChatMessage>> = msgs
        .iter()
        .map(|(r, c)| LlamaChatMessage::new(r.clone(), c.clone()).ok())
        .collect();
    if let (Ok(tmpl), Some(chat)) = (model.chat_template(None), chat) {
        if let Ok(p) = model.apply_chat_template(&tmpl, &chat, true) {
            return p;
        }
    }
    // Fallback: ChatML, which Qwen models use.
    let mut p = String::new();
    for (r, c) in msgs {
        p.push_str(&format!("<|im_start|>{r}\n{c}<|im_end|>\n"));
    }
    p.push_str("<|im_start|>assistant\n");
    p
}

fn worker(rx: Receiver<Cmd>, shared: Arc<Mutex<Shared>>, cancel: Arc<AtomicBool>, ctx_ui: egui::Context) {
    llama_cpp_2::send_logs_to_tracing(llama_cpp_2::LogOptions::default().with_logs_enabled(false));
    let backend = match LlamaBackend::init() {
        Ok(b) => b,
        Err(e) => {
            shared.lock().unwrap().status = Status::Error(format!("AI engine failed to start: {e}"));
            return;
        }
    };
    let threads = std::thread::available_parallelism().map(|n| (n.get() / 2).clamp(2, 12)).unwrap_or(4) as i32;
    let set_status = |s: Status| {
        shared.lock().unwrap().status = s;
        ctx_ui.request_repaint();
    };

    let mut next = rx.recv().ok();
    'outer: while let Some(cmd) = next.take() {
        let Cmd::Load { gpu } = cmd else {
            next = rx.recv().ok();
            continue;
        };
        set_status(Status::Loading);
        let path = model_path();
        let load = |layers: u32| {
            let params = LlamaModelParams::default().with_n_gpu_layers(layers);
            LlamaModel::load_from_file(&backend, &path, &params)
        };
        let (model, on_gpu) = match (gpu, load(if gpu { 999 } else { 0 })) {
            (true, Ok(m)) => (m, true),
            (false, Ok(m)) => (m, false),
            (true, Err(_)) => match load(0) {
                Ok(m) => (m, false),
                Err(e) => {
                    set_status(Status::Error(format!("Couldn't load the model: {e}")));
                    next = rx.recv().ok();
                    continue;
                }
            },
            (false, Err(e)) => {
                set_status(Status::Error(format!("Couldn't load the model: {e}")));
                next = rx.recv().ok();
                continue;
            }
        };
        let cparams = LlamaContextParams::default()
            .with_n_ctx(NonZeroU32::new(N_CTX))
            .with_n_batch(N_CTX)
            .with_n_threads(threads)
            .with_n_threads_batch(threads);
        let mut ctx = match model.new_context(&backend, cparams) {
            Ok(c) => c,
            Err(e) => {
                set_status(Status::Error(format!("Couldn't create the AI context: {e}")));
                next = rx.recv().ok();
                continue;
            }
        };
        set_status(Status::Ready { gpu: on_gpu });
        // Tokens currently in the KV cache, so follow-up messages only process what's new.
        let mut cached: Vec<LlamaToken> = Vec::new();

        loop {
            let Ok(cmd) = rx.recv() else { break 'outer };
            match cmd {
                Cmd::Load { .. } | Cmd::Unload => {
                    next = Some(cmd);
                    drop(ctx);
                    drop(model);
                    if matches!(next, Some(Cmd::Unload)) {
                        next = rx.recv().ok();
                    }
                    continue 'outer;
                }
                Cmd::Generate { prompt_msgs } => {
                    cancel.store(false, Ordering::Relaxed);
                    let started = Instant::now();
                    let prompt = build_prompt(&model, &prompt_msgs);
                    let tokens = model.vocab().tokenize(prompt.as_bytes(), false, true);
                    let result = (|| -> Result<(usize, usize), String> {
                        if tokens.len() + MAX_NEW_TOKENS > N_CTX as usize {
                            return Err("This conversation is too long for Jarvis's memory. Click \"New chat\".".into());
                        }
                        // Reuse the cached prefix; drop everything after it.
                        let mut common = cached.iter().zip(&tokens).take_while(|(a, b)| a == b).count();
                        if common == tokens.len() {
                            common -= 1; // always decode at least one token to get logits
                        }
                        if ctx.clear_kv_cache_seq(Some(0), Some(common as u32), None).is_err() {
                            ctx.clear_kv_cache();
                            common = 0;
                        }
                        cached.truncate(common);
                        let new = &tokens[common..];
                        let mut batch = LlamaBatch::new(new.len().max(1), 1);
                        let last = new.len() - 1;
                        for (i, t) in new.iter().enumerate() {
                            batch.add(*t, (common + i) as i32, &[0], i == last).map_err(|e| e.to_string())?;
                        }
                        ctx.decode(&mut batch).map_err(|e| e.to_string())?;
                        cached.extend_from_slice(new);

                        let seed = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map(|d| d.as_millis() as u32)
                            .unwrap_or(42);
                        // Qwen3-Instruct-2507 recommended settings.
                        let mut sampler = LlamaSampler::chain_simple([
                            LlamaSampler::top_k(20),
                            LlamaSampler::top_p(0.8, 1),
                            LlamaSampler::temp(0.7),
                            LlamaSampler::dist(seed),
                        ]);
                        let mut utf8 = Utf8Stream(Vec::new());
                        let mut pos = cached.len() as i32;
                        let mut generated = 0usize;
                        for _ in 0..MAX_NEW_TOKENS {
                            if cancel.load(Ordering::Relaxed) {
                                break;
                            }
                            let tok = sampler.sample(&ctx, batch.n_tokens() - 1);
                            sampler.accept(tok);
                            if model.vocab().is_eog(tok) {
                                break;
                            }
                            let piece = utf8.push(&model.vocab().token_to_piece(tok, false, None));
                            if !piece.is_empty() {
                                if let Some(buf) = shared.lock().unwrap().streaming.as_mut() {
                                    buf.push_str(&piece);
                                }
                                ctx_ui.request_repaint();
                            }
                            batch.clear();
                            batch.add(tok, pos, &[0], true).map_err(|e| e.to_string())?;
                            ctx.decode(&mut batch).map_err(|e| e.to_string())?;
                            cached.push(tok);
                            pos += 1;
                            generated += 1;
                        }
                        Ok((new.len(), generated))
                    })();
                    let mut s = shared.lock().unwrap();
                    let text = s.streaming.take().unwrap_or_default();
                    s.busy = false;
                    match result {
                        Ok((prompt_new, generated)) => {
                            let secs = started.elapsed().as_secs_f64().max(0.01);
                            s.stats = Some(format!(
                                "{generated} tokens in {secs:.1}s ({:.1} tok/s, {prompt_new} prompt tokens processed)",
                                generated as f64 / secs
                            ));
                            let text = strip_think(&text);
                            s.lines.push(ChatLine { user: false, text });
                        }
                        Err(e) => {
                            cached.clear();
                            ctx.clear_kv_cache();
                            s.lines.pop();
                            s.stats = Some(e);
                        }
                    }
                    ctx_ui.request_repaint();
                }
            }
        }
    }
}

fn strip_think(s: &str) -> String {
    let mut out = s.to_string();
    while let (Some(a), Some(b)) = (out.find("<think>"), out.find("</think>")) {
        if b < a {
            break;
        }
        out.replace_range(a..b + 8, "");
    }
    out.trim().to_string()
}

// ---------------- Actions Jarvis can suggest ----------------

pub enum Action {
    ApplyTweak(&'static str),
    RunTask(&'static str),
    OpenPage(&'static str),
}

const PAGES: &[(&str, &str)] = &[
    ("cleaner", "Junk Cleaner"),
    ("disk", "Disk Usage"),
    ("startup", "Startup"),
    ("boost", "Game Boost"),
    ("tweaks", "Tweaks"),
    ("maintenance", "Maintenance"),
    ("health", "System Health"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Tag {
    Tweak(&'static str),
    Task(&'static str),
    Page(&'static str),
}

/// Replaces [[kind:id]] tags with readable names and returns the recognised actions.
fn parse_tags(text: &str) -> (String, Vec<Tag>) {
    let mut out = String::new();
    let mut tags = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let inner = after[..end].trim();
        let (kind, id) = inner.split_once(':').unwrap_or(("", inner));
        let id = id.trim();
        let found = match kind.trim() {
            "tweak" => TWEAKS.iter().find(|t| t.id == id).map(|t| (Tag::Tweak(t.id), t.name)),
            "task" => TASKS.iter().find(|t| t.id == id).map(|t| (Tag::Task(t.id), t.name)),
            "page" => PAGES.iter().find(|p| p.0 == id).map(|p| (Tag::Page(p.0), p.1)),
            _ => None,
        };
        match found {
            Some((tag, name)) => {
                out.push_str(&format!("\"{name}\""));
                if !tags.contains(&tag) {
                    tags.push(tag);
                }
            }
            None => out.push_str(id),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    (out, tags)
}

const SYSTEM_PROMPT: &str = "You are Jarvis, the assistant built into SysForge, a Windows 11 app that cleans, \
speeds up and maintains this PC. You run fully offline on the user's own computer.

SysForge sections: Junk Cleaner, Disk Usage, Startup, Game Boost, Tweaks, Maintenance, System Health.

How to suggest actions (the app turns these into buttons):
- A tweak: [[tweak:ID]]   - A maintenance command: [[task:ID]]   - Open a section: [[page:ID]]
Page IDs: cleaner, disk, startup, boost, tweaks, maintenance, health.
Only use IDs from the lists below. Never invent IDs.

Rules:
- Answer in a few short sentences or a short bullet list. Plain language.
- Base advice on the PC STATUS below. If something isn't there, say you don't know.
- Be honest: many popular \"speed tweaks\" do little. Say so when asked.
- Never recommend disabling Microsoft Defender, the firewall, UAC, SmartScreen, Windows Update or memory integrity.
- Suggest a restore point ([[task:restore_point]]) before several tweaks at once.

Example:
User: my pc is slow when it starts up
Jarvis: Startup apps are the usual cause. You have 9 enabled; turning off ones you don't need right away helps most. [[page:startup]] Also worth a look: [[tweak:no_startup_delay]]";

// ---------------- UI ----------------

pub struct JarvisPage {
    shared: Arc<Mutex<Shared>>,
    cancel: Arc<AtomicBool>,
    dl_cancel: Arc<AtomicBool>,
    tx: Option<Sender<Cmd>>,
    use_gpu: bool,
    input: String,
    action_msg: Option<(bool, String)>,
    confirm_delete: bool,
}

impl Default for JarvisPage {
    fn default() -> Self {
        let status = if model_path().exists() { Status::Loading } else { Status::Missing };
        Self {
            shared: Arc::new(Mutex::new(Shared { status, lines: Vec::new(), streaming: None, busy: false, stats: None })),
            cancel: Arc::default(),
            dl_cancel: Arc::default(),
            tx: None,
            use_gpu: cfg!(feature = "gpu"),
            input: String::new(),
            action_msg: None,
            confirm_delete: false,
        }
    }
}

impl JarvisPage {
    fn ensure_worker(&mut self, ctx: &egui::Context) -> Sender<Cmd> {
        if self.tx.is_none() {
            let (tx, rx) = channel();
            let shared = self.shared.clone();
            let cancel = self.cancel.clone();
            let ctx = ctx.clone();
            std::thread::Builder::new()
                .name("jarvis".into())
                .stack_size(16 << 20)
                .spawn(move || worker(rx, shared, cancel, ctx))
                .expect("spawn jarvis worker");
            self.tx = Some(tx);
        }
        self.tx.clone().unwrap()
    }

    fn load(&mut self, ctx: &egui::Context) {
        let tx = self.ensure_worker(ctx);
        self.shared.lock().unwrap().status = Status::Loading;
        let _ = tx.send(Cmd::Load { gpu: self.use_gpu });
    }

    fn start_download(&mut self, ctx: &egui::Context) {
        let shared = self.shared.clone();
        let cancel = self.dl_cancel.clone();
        cancel.store(false, Ordering::Relaxed);
        let ctx2 = ctx.clone();
        let tx = self.ensure_worker(ctx);
        let gpu = self.use_gpu;
        shared.lock().unwrap().status = Status::Downloading { done: 0, speed: 0.0 };
        std::thread::spawn(move || {
            let part = model_path().with_extension("gguf.part");
            let agent = http_agent();
            let started = Instant::now();
            let start_bytes = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
            let mut last_paint = Instant::now();
            let mut report = |done: u64| {
                if last_paint.elapsed() > Duration::from_millis(250) {
                    let secs = started.elapsed().as_secs_f64().max(0.1);
                    let speed = (done.saturating_sub(start_bytes)) as f64 / secs;
                    shared.lock().unwrap().status = Status::Downloading { done, speed };
                    ctx2.request_repaint();
                    last_paint = Instant::now();
                }
            };
            let mut attempt = 0;
            let result = loop {
                attempt += 1;
                match download_once(&agent, &part, &cancel, &mut report) {
                    Ok(()) => break Ok(()),
                    Err(e) if e == "cancelled" => break Err("Download paused. Click Download to resume.".to_string()),
                    Err(e) if attempt < 6 => {
                        std::thread::sleep(Duration::from_secs(2u64.pow(attempt).min(30)));
                        let _ = e;
                    }
                    Err(e) => break Err(format!("Download failed: {e}. Click Download to resume.")),
                }
            };
            let result = result.and_then(|_| {
                shared.lock().unwrap().status = Status::Verifying { done: 0 };
                let mut last = Instant::now();
                let hash = sha256_file(&part, &mut |done| {
                    if last.elapsed() > Duration::from_millis(250) {
                        shared.lock().unwrap().status = Status::Verifying { done };
                        ctx2.request_repaint();
                        last = Instant::now();
                    }
                })?;
                if hash != MODEL.sha256 {
                    let _ = fs::remove_file(&part);
                    return Err("The download was corrupted and has been deleted. Please try again.".into());
                }
                fs::rename(&part, model_path()).map_err(|e| e.to_string())
            });
            match result {
                Ok(()) => {
                    shared.lock().unwrap().status = Status::Loading;
                    let _ = tx.send(Cmd::Load { gpu });
                }
                Err(e) => shared.lock().unwrap().status = Status::Error(e),
            }
            ctx2.request_repaint();
        });
    }

    fn send(&mut self, snapshot: String) {
        let text = self.input.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.input.clear();
        let mut s = self.shared.lock().unwrap();
        s.lines.push(ChatLine { user: true, text });
        // Keep the newest turns that fit comfortably in the context window (~4 chars per token).
        let mut budget = 14_000usize;
        let mut turns: Vec<(String, String)> = Vec::new();
        for l in s.lines.iter().rev() {
            if budget < l.text.len() {
                break;
            }
            budget -= l.text.len();
            turns.push((if l.user { "user" } else { "assistant" }.into(), l.text.clone()));
        }
        turns.reverse();
        let mut msgs = vec![("system".to_string(), format!("{SYSTEM_PROMPT}\n\n{snapshot}"))];
        msgs.extend(turns);
        s.busy = true;
        s.streaming = Some(String::new());
        s.stats = None;
        drop(s);
        if let Some(tx) = &self.tx {
            let _ = tx.send(Cmd::Generate { prompt_msgs: msgs });
        }
    }

    pub fn set_action_result(&mut self, ok: bool, msg: String) {
        self.action_msg = Some((ok, msg));
    }

    /// Draws the page; returns an action when the user clicks a suggestion button.
    pub fn ui(&mut self, ui: &mut egui::Ui, snapshot: impl FnOnce() -> String) -> Option<Action> {
        let mut action = None;
        let status = self.shared.lock().unwrap().status.clone();
        if status == Status::Loading && self.tx.is_none() {
            self.load(ui.ctx());
        }

        ui.horizontal(|ui| {
            ui.heading(RichText::new("Jarvis").strong());
            ui.weak("free, offline AI assistant");
        });

        match &status {
            Status::Missing | Status::Error(_) => {
                if let Status::Error(e) = &status {
                    ui.colored_label(Color32::from_rgb(230, 120, 100), e);
                }
                egui::Frame::group(ui.style()).inner_margin(12.0).show(ui, |ui| {
                    ui.label("Jarvis runs entirely on this PC: no account, no API key, no subscription, and your questions never leave the computer.");
                    ui.label(format!(
                        "It needs a one-time download of its AI model: {} ({}). After that it works offline.",
                        MODEL.label,
                        crate::util::format_bytes(MODEL.size)
                    ));
                    let part = fs::metadata(model_path().with_extension("gguf.part")).map(|m| m.len()).unwrap_or(0);
                    let label = if part > 0 {
                        format!("⬇ Resume download ({:.0}% done)", part as f64 * 100.0 / MODEL.size as f64)
                    } else {
                        format!("⬇ Download Jarvis ({})", crate::util::format_bytes(MODEL.size))
                    };
                    ui.horizontal(|ui| {
                        if ui.button(RichText::new(label).size(16.0)).clicked() {
                            self.start_download(ui.ctx());
                        }
                        if model_path().exists() && ui.button("Retry loading").clicked() {
                            self.load(ui.ctx());
                        }
                    });
                    ui.weak(format!("Source: huggingface.co/{} (verified with SHA-256 after download)", MODEL.repo));
                });
                return None;
            }
            Status::Downloading { done, speed } => {
                let frac = *done as f32 / MODEL.size as f32;
                let eta = if *speed > 0.0 { (MODEL.size - done) as f64 / speed } else { 0.0 };
                ui.add(egui::ProgressBar::new(frac).text(format!(
                    "Downloading {} of {} · {}/s · about {} min left",
                    crate::util::format_bytes(*done),
                    crate::util::format_bytes(MODEL.size),
                    crate::util::format_bytes(*speed as u64),
                    (eta / 60.0).ceil() as u64
                )));
                if ui.button("Pause").clicked() {
                    self.dl_cancel.store(true, Ordering::Relaxed);
                }
                return None;
            }
            Status::Verifying { done } => {
                ui.add(egui::ProgressBar::new(*done as f32 / MODEL.size as f32).text("Verifying download…"));
                return None;
            }
            Status::Loading => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Waking Jarvis up (loading the model)…");
                });
                return None;
            }
            Status::Ready { gpu } => {
                ui.horizontal(|ui| {
                    ui.colored_label(Color32::from_rgb(90, 210, 120), "● Online");
                    ui.weak(if *gpu { "running on GPU (Vulkan)" } else { "running on CPU" });
                    ui.weak(format!("· {}", MODEL.label));
                    let busy = self.shared.lock().unwrap().busy;
                    if cfg!(feature = "gpu") && ui.add_enabled(!busy, egui::Checkbox::new(&mut self.use_gpu, "Use GPU")).changed() {
                        self.load(ui.ctx());
                    }
                    if ui.add_enabled(!busy, egui::Button::new("New chat")).clicked() {
                        let mut s = self.shared.lock().unwrap();
                        s.lines.clear();
                        s.stats = None;
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Delete model")).clicked() {
                        self.confirm_delete = true;
                    }
                });
            }
        }

        if let Some((ok, m)) = &self.action_msg {
            ui.colored_label(if *ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 120, 100) }, m);
        }
        ui.separator();

        let (lines, streaming, busy, stats) = {
            let s = self.shared.lock().unwrap();
            (s.lines.clone(), s.streaming.clone(), s.busy, s.stats.clone())
        };

        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .stick_to_bottom(true)
            .max_height(ui.available_height() - 90.0)
            .show(ui, |ui| {
                if lines.is_empty() && streaming.is_none() {
                    ui.weak("Hi, I'm Jarvis. Ask me why your PC is slow, what's safe to clean, or which tweaks help gaming.");
                }
                for line in &lines {
                    if line.user {
                        ui.label(RichText::new("You").strong().color(Color32::from_rgb(120, 170, 240)));
                        ui.label(&line.text);
                    } else {
                        ui.label(RichText::new("Jarvis").strong().color(Color32::from_rgb(90, 200, 230)));
                        let (text, tags) = parse_tags(&line.text);
                        ui.label(text);
                        if !tags.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                for tag in tags {
                                    match tag {
                                        Tag::Tweak(id) => {
                                            let t = TWEAKS.iter().find(|t| t.id == id).unwrap();
                                            if crate::tweaks::is_applied(t) {
                                                ui.weak(format!("✔ {}", t.name));
                                            } else if ui.button(format!("Apply: {}", t.name)).on_hover_text(t.desc).clicked() {
                                                action = Some(Action::ApplyTweak(id));
                                            }
                                        }
                                        Tag::Task(id) => {
                                            let t = TASKS.iter().find(|t| t.id == id).unwrap();
                                            if ui.button(format!("Run: {}", t.name)).on_hover_text(t.desc).clicked() {
                                                action = Some(Action::RunTask(id));
                                            }
                                        }
                                        Tag::Page(id) => {
                                            let name = PAGES.iter().find(|p| p.0 == id).unwrap().1;
                                            if ui.button(format!("Open {name}")).clicked() {
                                                action = Some(Action::OpenPage(id));
                                            }
                                        }
                                    }
                                }
                            });
                        }
                    }
                    ui.add_space(8.0);
                }
                if let Some(s) = &streaming {
                    ui.label(RichText::new("Jarvis").strong().color(Color32::from_rgb(90, 200, 230)));
                    if s.is_empty() {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.weak("Thinking…");
                        });
                    } else {
                        ui.label(parse_tags(s).0);
                    }
                }
                if let Some(st) = &stats {
                    ui.weak(st);
                }
            });

        ui.separator();
        ui.horizontal(|ui| {
            let edit = ui.add_enabled(
                !busy,
                egui::TextEdit::multiline(&mut self.input)
                    .desired_rows(3)
                    .desired_width(ui.available_width() - 90.0)
                    .hint_text("Ask Jarvis… (Enter to send, Shift+Enter for a new line)"),
            );
            let enter = edit.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
            if busy {
                if ui.button("⏹ Stop").clicked() {
                    self.cancel.store(true, Ordering::Relaxed);
                }
            } else if ui.button("Send").clicked() || enter {
                if enter && self.input.ends_with('\n') {
                    self.input.pop();
                }
                self.send(snapshot());
            }
        });

        if self.confirm_delete {
            let mut open = true;
            egui::Window::new("Delete Jarvis's model?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .open(&mut open)
                .show(ui.ctx(), |ui| {
                    ui.label(format!("Frees {}. You can download it again anytime.", crate::util::format_bytes(MODEL.size)));
                    ui.horizontal(|ui| {
                        if ui.button("Delete").clicked() {
                            if let Some(tx) = &self.tx {
                                let _ = tx.send(Cmd::Unload);
                            }
                            // Give the worker a moment to release the file before deleting.
                            std::thread::sleep(Duration::from_millis(300));
                            let ok = fs::remove_file(model_path()).is_ok();
                            let mut s = self.shared.lock().unwrap();
                            s.status = if ok { Status::Missing } else { Status::Error("Couldn't delete the model file. Restart SysForge and try again.".into()) };
                            s.lines.clear();
                            self.confirm_delete = false;
                        }
                        if ui.button("Cancel").clicked() {
                            self.confirm_delete = false;
                        }
                    });
                });
            if !open {
                self.confirm_delete = false;
            }
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_action_tags() {
        let (text, tags) = parse_tags("Try [[tweak:show_ext]], [[task:sfc]] and [[page:startup]] [[tweak:bogus]]");
        assert_eq!(tags, vec![Tag::Tweak("show_ext"), Tag::Task("sfc"), Tag::Page("startup")]);
        assert!(!text.contains("[["));
    }

    #[test]
    fn utf8_stream_handles_split_chars() {
        let mut s = Utf8Stream(Vec::new());
        let bytes = "é".as_bytes();
        assert_eq!(s.push(&bytes[..1]), "");
        assert_eq!(s.push(&bytes[1..]), "é");
    }

    #[test]
    fn strips_think_blocks() {
        assert_eq!(strip_think("<think>hmm</think>\nHello"), "Hello");
    }
}
