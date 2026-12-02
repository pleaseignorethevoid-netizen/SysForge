//! In-app assistant powered by Claude (Anthropic Messages API, streamed).
//! It sees a snapshot of this PC's state and can recommend SysForge tweaks, which the user
//! applies with a button. It never runs anything on its own.

use crate::tweaks::TWEAKS;
use eframe::egui::{self, Color32, RichText};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::BufRead;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MODEL: &str = "claude-opus-5-5";
const API_URL: &str = "https://api.anthropic.com/v1/messages";
const KEYRING_SERVICE: &str = "SysForge";
const KEYRING_USER: &str = "anthropic_api_key";

const SYSTEM_PROMPT: &str = "You are the assistant built into SysForge, a Windows 11 app for cleaning, \
speeding up and maintaining a PC. SysForge has these sections: Junk Cleaner (temp files, update caches, \
crash dumps, browser caches, Recycle Bin), Disk Usage, Startup Manager, Game Boost (high-performance power \
plan and closing chosen background apps), Tweaks (revertible registry tweaks), and Maintenance (SFC, DISM, \
TRIM, chkdsk, DNS flush, network reset, restore points).

The user may attach a <system_snapshot> describing their PC: hardware, scan results, startup programs and \
which tweaks are applied. Base your advice on it and say so when information you'd need is missing.

To recommend a SysForge tweak, write its id in double brackets, like [[tweak:show_ext]]. SysForge turns \
each one into an Apply button. Only use ids from the snapshot's tweak list. For other actions, tell the user \
which SysForge section to use or which Windows setting to change.

Be honest about impact. Many popular \"optimizations\" are placebo; say so when the user asks about them. \
Never recommend disabling Microsoft Defender, the firewall, UAC, SmartScreen, Windows Update or CPU \
security mitigations; explain the risk instead. Recommend a restore point before larger batches of changes. \
Keep answers short and practical, use plain language, and use short bullet lists where they help.";

#[derive(Clone)]
struct ChatLine {
    user: bool,
    text: String,
}

#[derive(Default)]
struct Shared {
    /// Full API message history, replayed unchanged on every request.
    messages: Vec<Value>,
    lines: Vec<ChatLine>,
    streaming: Option<String>,
    busy: bool,
    error: Option<String>,
}

pub struct AssistantPage {
    shared: Arc<Mutex<Shared>>,
    cancel: Arc<AtomicBool>,
    input: String,
    key_input: String,
    has_key: Option<bool>,
    effort: &'static str,
    include_snapshot: bool,
    status: Option<(bool, String)>,
}

impl Default for AssistantPage {
    fn default() -> Self {
        Self {
            shared: Arc::default(),
            cancel: Arc::default(),
            input: String::new(),
            key_input: String::new(),
            has_key: None,
            effort: "medium",
            include_snapshot: true,
            status: None,
        }
    }
}

fn keyring_entry() -> Option<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).ok()
}

fn load_key() -> Option<String> {
    keyring_entry()
        .and_then(|e| e.get_password().ok())
        .or_else(|| std::env::var("ANTHROPIC_API_KEY").ok())
        .filter(|k| !k.trim().is_empty())
}

fn api_error_text(code: u16, body: &str) -> String {
    let msg = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v["error"]["message"].as_str().map(String::from))
        .unwrap_or_else(|| body.chars().take(300).collect());
    match code {
        401 => "The API key was rejected. Check it in the key section above.".into(),
        429 => format!("Rate limited by the API. Wait a moment and try again. ({msg})"),
        529 => "The API is overloaded right now. Try again in a minute.".into(),
        _ => format!("API error {code}: {msg}"),
    }
}

/// Streams one assistant turn. Returns the assistant content blocks and stop_reason.
fn stream_turn(
    key: &str,
    effort: &str,
    messages: &[Value],
    cancel: &AtomicBool,
    mut on_text: impl FnMut(&str),
) -> Result<(Vec<Value>, String), String> {
    let body = json!({
        "model": MODEL,
        "max_tokens": 32000,
        "stream": true,
        "system": [{ "type": "text", "text": SYSTEM_PROMPT, "cache_control": { "type": "ephemeral" } }],
        "output_config": { "effort": effort },
        "fallbacks": "default",
        "messages": messages,
    });
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(20))
        .timeout_read(Duration::from_secs(300))
        .build();
    let resp = agent
        .post(API_URL)
        .set("content-type", "application/json")
        .set("x-api-key", key)
        .set("anthropic-version", "2026-10-21")
        .set("anthropic-beta", "server-side-fallback-2026-07-01")
        .send_string(&body.to_string());
    let resp = match resp {
        Ok(r) => r,
        Err(ureq::Error::Status(code, r)) => {
            let text = r.into_string().unwrap_or_default();
            return Err(api_error_text(code, &text));
        }
        Err(e) => return Err(format!("Couldn't reach the API: {e}")),
    };

    let mut blocks: BTreeMap<u64, Value> = BTreeMap::new();
    let mut partial_json: BTreeMap<u64, String> = BTreeMap::new();
    let mut stop_reason = String::new();
    let reader = std::io::BufReader::new(resp.into_reader());
    for line in reader.lines() {
        if cancel.load(Ordering::Relaxed) {
            return Err("Stopped.".into());
        }
        let line = line.map_err(|e| format!("Connection lost: {e}"))?;
        let Some(data) = line.strip_prefix("data:") else { continue };
        let Ok(ev) = serde_json::from_str::<Value>(data.trim()) else { continue };
        let idx = ev["index"].as_u64().unwrap_or(0);
        match ev["type"].as_str().unwrap_or("") {
            "content_block_start" => {
                blocks.insert(idx, ev["content_block"].clone());
            }
            "content_block_delta" => {
                let d = &ev["delta"];
                let Some(b) = blocks.get_mut(&idx) else { continue };
                match d["type"].as_str().unwrap_or("") {
                    "text_delta" => {
                        let t = d["text"].as_str().unwrap_or("");
                        let cur = b["text"].as_str().unwrap_or("").to_string();
                        b["text"] = Value::String(cur + t);
                        on_text(t);
                    }
                    "thinking_delta" => {
                        let cur = b["thinking"].as_str().unwrap_or("").to_string();
                        b["thinking"] = Value::String(cur + d["thinking"].as_str().unwrap_or(""));
                    }
                    "signature_delta" => {
                        b["signature"] = d["signature"].clone();
                    }
                    "input_json_delta" => {
                        partial_json.entry(idx).or_default().push_str(d["partial_json"].as_str().unwrap_or(""));
                    }
                    _ => {}
                }
            }
            "content_block_stop" => {
                if let (Some(js), Some(b)) = (partial_json.remove(&idx), blocks.get_mut(&idx)) {
                    b["input"] = serde_json::from_str(&js).unwrap_or(json!({}));
                }
            }
            "message_delta" => {
                if let Some(s) = ev["delta"]["stop_reason"].as_str() {
                    stop_reason = s.to_string();
                }
            }
            "error" => {
                let msg = ev["error"]["message"].as_str().unwrap_or("unknown error");
                return Err(format!("API error: {msg}"));
            }
            _ => {}
        }
    }
    Ok((blocks.into_values().collect(), stop_reason))
}

fn text_of(blocks: &[Value]) -> String {
    blocks
        .iter()
        .filter(|b| b["type"] == "text")
        .filter_map(|b| b["text"].as_str())
        .collect::<Vec<_>>()
        .join("")
}

/// Splits `[[tweak:id]]` markers out of assistant text: returns (display text, tweak ids).
fn extract_tweaks(text: &str) -> (String, Vec<&'static str>) {
    let mut out = String::new();
    let mut ids = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[tweak:") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 8..];
        let Some(end) = after.find("]]") else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let id = after[..end].trim();
        match TWEAKS.iter().find(|t| t.id == id) {
            Some(t) => {
                out.push_str(&format!("\"{}\"", t.name));
                if !ids.contains(&t.id) {
                    ids.push(t.id);
                }
            }
            None => out.push_str(id),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    (out, ids)
}

impl AssistantPage {
    fn send(&mut self, ctx: &egui::Context, snapshot: Option<String>) {
        let Some(key) = load_key() else { return };
        let text = self.input.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.input.clear();
        let mut content = Vec::new();
        if let Some(s) = snapshot {
            content.push(json!({ "type": "text", "text": format!("<system_snapshot>\n{s}\n</system_snapshot>") }));
            self.include_snapshot = false;
        }
        content.push(json!({ "type": "text", "text": text }));

        let shared = self.shared.clone();
        let cancel = self.cancel.clone();
        cancel.store(false, Ordering::Relaxed);
        let effort = self.effort;
        let ctx = ctx.clone();
        let messages = {
            let mut s = shared.lock().unwrap();
            s.messages.push(json!({ "role": "user", "content": content }));
            s.lines.push(ChatLine { user: true, text });
            s.busy = true;
            s.error = None;
            s.streaming = Some(String::new());
            s.messages.clone()
        };
        std::thread::spawn(move || {
            let result = stream_turn(&key, effort, &messages, &cancel, |t| {
                if let Some(buf) = shared.lock().unwrap().streaming.as_mut() {
                    buf.push_str(t);
                }
                ctx.request_repaint();
            });
            let mut s = shared.lock().unwrap();
            s.streaming = None;
            s.busy = false;
            match result {
                Ok((blocks, stop)) if stop == "refusal" => {
                    // Drop the declined turn so the conversation can continue cleanly.
                    s.messages.pop();
                    s.lines.pop();
                    s.error = Some("Claude declined to answer that request. Try rephrasing it.".into());
                    let _ = blocks;
                }
                Ok((blocks, stop)) => {
                    let mut text = text_of(&blocks);
                    if stop == "max_tokens" {
                        text.push_str("\n\n[Answer cut off at the length limit.]");
                    }
                    s.messages.push(json!({ "role": "assistant", "content": blocks }));
                    s.lines.push(ChatLine { user: false, text });
                }
                Err(e) => {
                    s.messages.pop();
                    s.lines.pop();
                    s.error = Some(e);
                }
            }
            ctx.request_repaint();
        });
    }

    /// Draws the page. Returns a tweak id when the user clicks an Apply button.
    pub fn ui(&mut self, ui: &mut egui::Ui, snapshot: impl FnOnce() -> String) -> Option<&'static str> {
        let mut apply: Option<&'static str> = None;
        if self.has_key.is_none() {
            self.has_key = Some(load_key().is_some());
        }
        ui.heading("AI Assistant");
        ui.label(format!("Ask about your PC's performance, what a tweak does, or what to clean. Powered by Claude ({MODEL})."));

        let has_key = self.has_key == Some(true);
        egui::CollapsingHeader::new(if has_key { "API key ✔" } else { "API key (required)" })
            .default_open(!has_key)
            .show(ui, |ui| {
                ui.label("Create a key at console.anthropic.com. It's stored in Windows Credential Manager, not in a file. API usage is billed to your Anthropic account.");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.key_input).password(true).hint_text("sk-ant-...").desired_width(320.0));
                    if ui.add_enabled(!self.key_input.trim().is_empty(), egui::Button::new("Save")).clicked() {
                        let ok = keyring_entry().map(|e| e.set_password(self.key_input.trim()).is_ok()).unwrap_or(false);
                        self.key_input.clear();
                        self.status = Some((ok, if ok { "Key saved.".into() } else { "Couldn't save the key to Credential Manager.".into() }));
                        self.has_key = None;
                    }
                    if has_key && ui.button("Remove key").clicked() {
                        if let Some(e) = keyring_entry() {
                            let _ = e.delete_credential();
                        }
                        self.status = Some((true, "Key removed.".into()));
                        self.has_key = None;
                    }
                });
            });

        ui.horizontal(|ui| {
            ui.label("Effort:");
            for e in ["low", "medium", "high"] {
                ui.selectable_value(&mut self.effort, e, e);
            }
            ui.separator();
            ui.checkbox(&mut self.include_snapshot, "Attach system snapshot to next message")
                .on_hover_text("Hardware, scan results, startup programs and applied tweaks. No personal files.");
            let busy = self.shared.lock().unwrap().busy;
            if ui.add_enabled(!busy, egui::Button::new("New chat")).clicked() {
                let mut s = self.shared.lock().unwrap();
                s.messages.clear();
                s.lines.clear();
                s.error = None;
                self.include_snapshot = true;
            }
        });
        if let Some((ok, m)) = &self.status {
            ui.colored_label(if *ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 120, 100) }, m);
        }
        ui.separator();

        let (lines, streaming, busy, error) = {
            let s = self.shared.lock().unwrap();
            (s.lines.clone(), s.streaming.clone(), s.busy, s.error.clone())
        };

        let input_height = 90.0;
        egui::ScrollArea::vertical()
            .auto_shrink([false; 2])
            .stick_to_bottom(true)
            .max_height(ui.available_height() - input_height)
            .show(ui, |ui| {
                if lines.is_empty() && streaming.is_none() {
                    ui.weak("Try: \"Why does my PC feel slow after startup?\" or \"Which tweaks are worth it for gaming?\"");
                }
                for line in &lines {
                    if line.user {
                        ui.label(RichText::new("You").strong().color(Color32::from_rgb(120, 170, 240)));
                        ui.label(&line.text);
                    } else {
                        ui.label(RichText::new("Assistant").strong().color(Color32::from_rgb(210, 150, 240)));
                        let (text, ids) = extract_tweaks(&line.text);
                        ui.label(text);
                        if !ids.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                for id in ids {
                                    let t = TWEAKS.iter().find(|t| t.id == id).unwrap();
                                    if crate::tweaks::is_applied(t) {
                                        ui.weak(format!("✔ {}", t.name));
                                    } else if ui.button(format!("Apply: {}", t.name)).on_hover_text(t.desc).clicked() {
                                        apply = Some(id);
                                    }
                                }
                            });
                        }
                    }
                    ui.add_space(8.0);
                }
                if let Some(s) = &streaming {
                    ui.label(RichText::new("Assistant").strong().color(Color32::from_rgb(210, 150, 240)));
                    if s.is_empty() {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.weak("Thinking…");
                        });
                    } else {
                        ui.label(extract_tweaks(s).0);
                    }
                }
                if let Some(e) = &error {
                    ui.colored_label(Color32::from_rgb(230, 120, 100), e);
                }
            });

        ui.separator();
        ui.horizontal(|ui| {
            let edit = ui.add_enabled(
                has_key && !busy,
                egui::TextEdit::multiline(&mut self.input)
                    .desired_rows(3)
                    .desired_width(ui.available_width() - 90.0)
                    .hint_text(if has_key { "Ask something… (Enter to send, Shift+Enter for a new line)" } else { "Add an API key above to start." }),
            );
            let enter = edit.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
            if busy {
                if ui.button("⏹ Stop").clicked() {
                    self.cancel.store(true, Ordering::Relaxed);
                }
            } else if (ui.add_enabled(has_key, egui::Button::new("Send")).clicked() || enter) && has_key {
                // Enter inserts a newline before we see it; drop it.
                if enter && self.input.ends_with('\n') {
                    self.input.pop();
                }
                let snap = if self.include_snapshot { Some(snapshot()) } else { None };
                self.send(ui.ctx(), snap);
            }
        });
        apply
    }

    pub fn set_status(&mut self, ok: bool, msg: String) {
        self.status = Some((ok, msg));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_tweak_markers() {
        let (text, ids) = extract_tweaks("Try [[tweak:show_ext]] and [[tweak:nope]] then [[tweak:show_ext]].");
        assert_eq!(ids, vec!["show_ext"]);
        assert!(text.contains("\"Show file extensions\""));
        assert!(text.contains("nope"));
        assert!(!text.contains("[["));
    }
}
