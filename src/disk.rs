//! Disk usage tools: folder sizes, largest files, file types, duplicates, empty folders and
//! developer junk. Everything the user removes here goes to the Recycle Bin, so it can be undone.

use crate::util::{self, format_bytes};
use eframe::egui::{self, Color32, RichText};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Folders,
    Largest,
    Types,
    Duplicates,
    Empty,
    DevJunk,
}

const MODES: &[(Mode, &str)] = &[
    (Mode::Folders, "Folders"),
    (Mode::Largest, "Largest files"),
    (Mode::Types, "File types"),
    (Mode::Duplicates, "Duplicates"),
    (Mode::Empty, "Empty folders"),
    (Mode::DevJunk, "Developer junk"),
];

#[derive(Clone)]
struct Entry {
    name: String,
    path: PathBuf,
    size: u64,
    is_dir: bool,
}

#[derive(serde::Deserialize, Clone)]
struct Drive {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Used")]
    used: Option<u64>,
    #[serde(rename = "Free")]
    free: Option<u64>,
}

#[derive(Default)]
struct Shared {
    busy: Option<String>,
    drives: Vec<Drive>,
    entries: Vec<Entry>,
    scanned: Option<PathBuf>,
    largest: Vec<(PathBuf, u64)>,
    types: Vec<(String, u64, u64)>,
    dups: Vec<(u64, Vec<PathBuf>)>,
    empty: Vec<PathBuf>,
    devjunk: Vec<(PathBuf, u64, &'static str)>,
    message: Option<(bool, String)>,
}

pub struct DiskPage {
    path: String,
    mode: Mode,
    shared: Arc<Mutex<Shared>>,
    drives_loaded: bool,
    selected: BTreeSet<PathBuf>,
    confirm: bool,
    dup_min_mb: u32,
}

impl Default for DiskPage {
    fn default() -> Self {
        let home = util::env_path("USERPROFILE").unwrap_or_else(|| PathBuf::from(r"C:\"));
        Self {
            path: home.display().to_string(),
            mode: Mode::Folders,
            shared: Arc::default(),
            drives_loaded: false,
            selected: BTreeSet::new(),
            confirm: false,
            dup_min_mb: 1,
        }
    }
}

fn load_drives() -> Vec<Drive> {
    let (_, out) = util::powershell(
        "Get-PSDrive -PSProvider FileSystem | Where-Object { $_.Used -ne $null } | Select-Object Name,Used,Free | ConvertTo-Json -Compress",
    );
    let out = out.trim();
    if out.starts_with('[') {
        serde_json::from_str(out).unwrap_or_default()
    } else {
        serde_json::from_str::<Drive>(out).map(|d| vec![d]).unwrap_or_default()
    }
}

/// Folders we never offer to delete from (empty-folder finder etc.).
fn is_protected(p: &Path) -> bool {
    let s = p.display().to_string().to_lowercase();
    let windir = util::windir().display().to_string().to_lowercase();
    s.starts_with(&windir)
        || s.contains(r"\program files")
        || s.contains(r"\programdata")
        || s.contains(r"\appdata\local\packages")
        || s.contains(r"\appdata\local\microsoft")
        || s.contains(r"\appdata\roaming\microsoft")
        || s.contains(r"\$recycle.bin")
        || s.contains(r"\system volume information")
}

fn hash_file(p: &Path, limit: Option<u64>) -> Option<String> {
    let f = std::fs::File::open(p).ok()?;
    let mut reader: Box<dyn Read> = match limit {
        Some(n) => Box::new(f.take(n)),
        None => Box::new(f),
    };
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = reader.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Some(hex::encode(h.finalize()))
}

fn find_duplicates(root: &Path, min_size: u64, progress: &dyn Fn(String)) -> Vec<(u64, Vec<PathBuf>)> {
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    util::walk_files(root, true, |p, m| {
        if m.len() >= min_size {
            by_size.entry(m.len()).or_default().push(p);
        }
    });
    let candidates: Vec<(u64, Vec<PathBuf>)> = by_size.into_iter().filter(|(_, v)| v.len() > 1).collect();
    let total = candidates.len();
    let mut groups = Vec::new();
    for (i, (size, files)) in candidates.into_iter().enumerate() {
        if i % 20 == 0 {
            progress(format!("Comparing files… {}/{}", i, total));
        }
        // Stage 1: first 64 KB. Stage 2: full hash, only for files that still match.
        let mut partial: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for f in files {
            if let Some(h) = hash_file(&f, Some(64 * 1024)) {
                partial.entry(h).or_default().push(f);
            }
        }
        for (_, same) in partial.into_iter().filter(|(_, v)| v.len() > 1) {
            let mut full: HashMap<String, Vec<PathBuf>> = HashMap::new();
            for f in same {
                let h = if size <= 64 * 1024 { Some(String::new()) } else { hash_file(&f, None) };
                if let Some(h) = h {
                    full.entry(h).or_default().push(f);
                }
            }
            for (_, dup) in full.into_iter().filter(|(_, v)| v.len() > 1) {
                groups.push((size, dup));
            }
        }
    }
    groups.sort_by(|a, b| (b.0 * (b.1.len() as u64 - 1)).cmp(&(a.0 * (a.1.len() as u64 - 1))));
    groups
}

/// Returns empty directories below root (deepest first), skipping protected locations.
fn find_empty(root: &Path) -> Vec<PathBuf> {
    fn visit(dir: &Path, out: &mut Vec<PathBuf>) -> bool {
        let Ok(rd) = std::fs::read_dir(dir) else { return false };
        let mut empty = true;
        for e in rd.flatten() {
            let Ok(md) = e.metadata() else {
                empty = false;
                continue;
            };
            if md.is_dir() && !util::is_reparse_point(&md) {
                let p = e.path();
                if !visit(&p, out) {
                    empty = false;
                } else if !is_protected(&p) {
                    out.push(p);
                } else {
                    empty = false;
                }
            } else {
                empty = false;
            }
        }
        empty
    }
    let mut out = Vec::new();
    visit(root, &mut out);
    // Only report the top-most empty folder of each empty tree.
    let set: BTreeSet<PathBuf> = out.iter().cloned().collect();
    out.retain(|p| p.parent().map(|par| !set.contains(par)).unwrap_or(true));
    out
}

fn find_devjunk(root: &Path) -> Vec<(PathBuf, u64, &'static str)> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let Ok(md) = e.metadata() else { continue };
            if !md.is_dir() || util::is_reparse_point(&md) {
                continue;
            }
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_lowercase();
            let kind = match name.as_str() {
                "node_modules" => Some("npm packages (reinstall with npm install)"),
                "target" if dir.join("Cargo.toml").exists() => Some("Rust build output (rebuilt by cargo build)"),
                ".venv" | "venv" if p.join("pyvenv.cfg").exists() => Some("Python virtual env (recreate from requirements)"),
                "__pycache__" => Some("Python bytecode cache"),
                ".gradle" if dir.join("build.gradle").exists() || dir.join("build.gradle.kts").exists() => Some("Gradle project cache"),
                "bin" | "obj" if std::fs::read_dir(&dir).map(|r| r.flatten().any(|f| f.file_name().to_string_lossy().ends_with("proj"))).unwrap_or(false) => {
                    Some(".NET build output (rebuilt by dotnet build)")
                }
                _ => None,
            };
            match kind {
                Some(k) => {
                    let mut size = 0;
                    util::walk_files(&p, true, |_, m| size += m.len());
                    found.push((p, size, k));
                }
                None if !name.starts_with('.') || name == ".config" => stack.push(p),
                None => {}
            }
        }
    }
    found.sort_by(|a, b| b.1.cmp(&a.1));
    found
}

impl DiskPage {
    fn run(&mut self, ctx: &egui::Context) {
        let path = PathBuf::from(self.path.trim());
        let mode = self.mode;
        let min = self.dup_min_mb as u64 * 1024 * 1024;
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        self.selected.clear();
        {
            let mut s = shared.lock().unwrap();
            s.busy = Some(format!("Scanning {}…", path.display()));
            s.message = None;
        }
        std::thread::spawn(move || {
            let report = |m: String| {
                shared.lock().unwrap().busy = Some(m);
                ctx.request_repaint();
            };
            match mode {
                Mode::Folders => {
                    let mut entries = Vec::new();
                    if let Ok(rd) = std::fs::read_dir(&path) {
                        for e in rd.flatten() {
                            let Ok(md) = e.metadata() else { continue };
                            if util::is_reparse_point(&md) {
                                continue;
                            }
                            let name = e.file_name().to_string_lossy().into_owned();
                            let p = e.path();
                            let size = if md.is_dir() {
                                report(format!("Scanning {name}…"));
                                let mut total = 0u64;
                                util::walk_files(&p, true, |_, m| total += m.len());
                                total
                            } else {
                                md.len()
                            };
                            entries.push(Entry { name, path: p, size, is_dir: md.is_dir() });
                        }
                    }
                    entries.sort_by(|a, b| b.size.cmp(&a.size));
                    let mut s = shared.lock().unwrap();
                    s.entries = entries;
                    s.scanned = Some(path);
                }
                Mode::Largest | Mode::Types => {
                    let mut all: Vec<(PathBuf, u64)> = Vec::new();
                    let mut types: HashMap<String, (u64, u64)> = HashMap::new();
                    let mut n = 0u64;
                    util::walk_files(&path, true, |p, m| {
                        n += 1;
                        if n % 5000 == 0 {
                            report(format!("Scanned {n} files…"));
                        }
                        let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_else(|| "(none)".into());
                        let t = types.entry(ext).or_default();
                        t.0 += m.len();
                        t.1 += 1;
                        all.push((p, m.len()));
                    });
                    all.sort_by(|a, b| b.1.cmp(&a.1));
                    all.truncate(200);
                    let mut types: Vec<(String, u64, u64)> = types.into_iter().map(|(k, (b, c))| (k, b, c)).collect();
                    types.sort_by(|a, b| b.1.cmp(&a.1));
                    let mut s = shared.lock().unwrap();
                    s.largest = all;
                    s.types = types;
                }
                Mode::Duplicates => {
                    let groups = find_duplicates(&path, min, &report);
                    shared.lock().unwrap().dups = groups;
                }
                Mode::Empty => {
                    let e = find_empty(&path);
                    shared.lock().unwrap().empty = e;
                }
                Mode::DevJunk => {
                    let d = find_devjunk(&path);
                    shared.lock().unwrap().devjunk = d;
                }
            }
            shared.lock().unwrap().busy = None;
            ctx.request_repaint();
        });
    }

    fn recycle_selected(&mut self, ctx: &egui::Context) {
        let items: Vec<PathBuf> = std::mem::take(&mut self.selected).into_iter().collect();
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        shared.lock().unwrap().busy = Some("Moving to Recycle Bin…".into());
        std::thread::spawn(move || {
            let n = items.len();
            let res = trash::delete_all(&items);
            let mut s = shared.lock().unwrap();
            s.busy = None;
            s.message = Some(match res {
                Ok(()) => {
                    let gone: BTreeSet<&PathBuf> = items.iter().collect();
                    s.largest.retain(|(p, _)| !gone.contains(p));
                    s.empty.retain(|p| !gone.contains(p));
                    s.devjunk.retain(|(p, _, _)| !gone.contains(p));
                    for g in s.dups.iter_mut() {
                        g.1.retain(|p| !gone.contains(p));
                    }
                    s.dups.retain(|g| g.1.len() > 1);
                    (true, format!("Moved {n} item(s) to the Recycle Bin. Restore them from there if needed."))
                }
                Err(e) => (false, format!("Couldn't move everything to the Recycle Bin: {e}")),
            });
            ctx.request_repaint();
        });
    }

    fn select_box(&mut self, ui: &mut egui::Ui, p: &Path, enabled: bool) {
        let mut on = self.selected.contains(p);
        if ui.add_enabled(enabled, egui::Checkbox::without_text(&mut on)).changed() {
            if on {
                self.selected.insert(p.to_path_buf());
            } else {
                self.selected.remove(p);
            }
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Disk Usage");
        if !self.drives_loaded {
            self.drives_loaded = true;
            let shared = self.shared.clone();
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                shared.lock().unwrap().drives = load_drives();
                ctx.request_repaint();
            });
        }
        let (busy, drives, message) = {
            let s = self.shared.lock().unwrap();
            (s.busy.clone(), s.drives.clone(), s.message.clone())
        };
        for d in &drives {
            let used = d.used.unwrap_or(0);
            let total = used + d.free.unwrap_or(0);
            if total == 0 {
                continue;
            }
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{}:", d.name)).strong());
                ui.add(egui::ProgressBar::new(used as f32 / total as f32).desired_width(320.0).text(format!(
                    "{} used of {} ({} free)",
                    format_bytes(used),
                    format_bytes(total),
                    format_bytes(total - used)
                )));
            });
        }
        ui.separator();

        ui.horizontal(|ui| {
            for (m, label) in MODES {
                if ui.add_enabled(busy.is_none(), egui::SelectableLabel::new(self.mode == *m, *label)).clicked() {
                    self.mode = *m;
                    self.selected.clear();
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label("Folder:");
            ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(380.0));
            if ui.add_enabled(busy.is_none(), egui::Button::new("📁")).on_hover_text("Choose a folder").clicked() {
                if let Some(p) = rfd::FileDialog::new().set_directory(self.path.trim()).pick_folder() {
                    self.path = p.display().to_string();
                }
            }
            if self.mode == Mode::Duplicates {
                ui.label("min size (MB):");
                ui.add(egui::DragValue::new(&mut self.dup_min_mb).range(0..=10_000));
            }
            if ui.add_enabled(busy.is_none(), egui::Button::new("Scan")).clicked() {
                self.run(ui.ctx());
            }
            if !self.selected.is_empty() && ui.add_enabled(busy.is_none(), egui::Button::new(format!("🗑 Recycle {} selected", self.selected.len()))).clicked() {
                self.confirm = true;
            }
        });
        if let Some(b) = &busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(b);
            });
        }
        if let Some((ok, m)) = &message {
            ui.colored_label(if *ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 120, 100) }, m);
        }
        let enabled = busy.is_none();
        let mut drill: Option<PathBuf> = None;

        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| match self.mode {
            Mode::Folders => {
                let (entries, scanned) = {
                    let s = self.shared.lock().unwrap();
                    (s.entries.clone(), s.scanned.clone())
                };
                let total: u64 = entries.iter().map(|e| e.size).sum();
                if let Some(sc) = &scanned {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}  ·  total {}", sc.display(), format_bytes(total)));
                        if let Some(parent) = sc.parent() {
                            if ui.add_enabled(enabled, egui::Button::new("⬆ Up")).clicked() {
                                drill = Some(parent.to_path_buf());
                            }
                        }
                        if ui.button("Open in Explorer").clicked() {
                            util::open_in_explorer(sc, false);
                        }
                    });
                }
                egui::Grid::new("disk_grid").num_columns(3).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
                    for e in entries.iter().take(300) {
                        let frac = if total > 0 { e.size as f32 / total as f32 } else { 0.0 };
                        ui.add(egui::ProgressBar::new(frac).desired_width(140.0).text(format_bytes(e.size)));
                        if e.is_dir {
                            if ui.add_enabled(enabled, egui::Link::new(format!("📁 {}", e.name))).clicked() {
                                drill = Some(e.path.clone());
                            }
                        } else {
                            ui.label(format!("📄 {}", e.name));
                        }
                        if ui.small_button("Show").clicked() {
                            util::open_in_explorer(&e.path, true);
                        }
                        ui.end_row();
                    }
                });
            }
            Mode::Largest => {
                let list = self.shared.lock().unwrap().largest.clone();
                ui.weak("The 200 biggest files under the folder. Tick files to move them to the Recycle Bin.");
                egui::Grid::new("largest").num_columns(4).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                    for (p, size) in &list {
                        let protected = is_protected(p);
                        self.select_box(ui, p, enabled && !protected);
                        ui.label(format_bytes(*size));
                        ui.label(p.display().to_string());
                        if ui.small_button("Show").clicked() {
                            util::open_in_explorer(p, true);
                        }
                        ui.end_row();
                    }
                });
            }
            Mode::Types => {
                let types = self.shared.lock().unwrap().types.clone();
                let total: u64 = types.iter().map(|t| t.1).sum();
                egui::Grid::new("types").num_columns(3).striped(true).spacing([12.0, 4.0]).show(ui, |ui| {
                    for (ext, bytes, count) in types.iter().take(60) {
                        let frac = if total > 0 { *bytes as f32 / total as f32 } else { 0.0 };
                        ui.add(egui::ProgressBar::new(frac).desired_width(160.0).text(format_bytes(*bytes)));
                        ui.label(RichText::new(format!(".{ext}")).monospace());
                        ui.weak(format!("{count} files"));
                        ui.end_row();
                    }
                });
            }
            Mode::Duplicates => {
                let dups = self.shared.lock().unwrap().dups.clone();
                let wasted: u64 = dups.iter().map(|(s, v)| s * (v.len() as u64 - 1)).sum();
                if !dups.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} groups of identical files · {} could be freed", dups.len(), format_bytes(wasted)));
                        if ui.add_enabled(enabled, egui::Button::new("Select all but the first in each group")).clicked() {
                            for (_, files) in &dups {
                                for f in files.iter().skip(1) {
                                    if !is_protected(f) {
                                        self.selected.insert(f.clone());
                                    }
                                }
                            }
                        }
                    });
                }
                for (size, files) in dups.iter().take(300) {
                    ui.label(RichText::new(format!("{} × {}", files.len(), format_bytes(*size))).strong());
                    for f in files {
                        ui.horizontal(|ui| {
                            self.select_box(ui, f, enabled && !is_protected(f));
                            ui.label(f.display().to_string());
                            if ui.small_button("Show").clicked() {
                                util::open_in_explorer(f, true);
                            }
                        });
                    }
                    ui.add_space(4.0);
                }
            }
            Mode::Empty => {
                let empty = self.shared.lock().unwrap().empty.clone();
                ui.weak("Folders that contain no files (system folders are excluded).");
                for p in &empty {
                    ui.horizontal(|ui| {
                        self.select_box(ui, p, enabled);
                        ui.label(p.display().to_string());
                    });
                }
            }
            Mode::DevJunk => {
                let junk = self.shared.lock().unwrap().devjunk.clone();
                let total: u64 = junk.iter().map(|j| j.1).sum();
                ui.weak(format!("Rebuildable developer folders: {} total. Each one is regenerated by its build tool.", format_bytes(total)));
                egui::Grid::new("devjunk").num_columns(4).striped(true).spacing([10.0, 4.0]).show(ui, |ui| {
                    for (p, size, kind) in &junk {
                        self.select_box(ui, p, enabled);
                        ui.label(format_bytes(*size));
                        ui.label(p.display().to_string());
                        ui.weak(*kind);
                        ui.end_row();
                    }
                });
            }
        });
        if let Some(p) = drill {
            self.path = p.display().to_string();
            self.run(ui.ctx());
        }

        if self.confirm {
            let mut open = true;
            egui::Window::new("Move to Recycle Bin?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .open(&mut open)
                .show(ui.ctx(), |ui| {
                    ui.label(format!("Move {} item(s) to the Recycle Bin? You can restore them from there.", self.selected.len()));
                    ui.horizontal(|ui| {
                        if ui.button("Move to Recycle Bin").clicked() {
                            self.confirm = false;
                            self.recycle_selected(ui.ctx());
                        }
                        if ui.button("Cancel").clicked() {
                            self.confirm = false;
                        }
                    });
                });
            if !open {
                self.confirm = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_duplicates_and_empty_folders() {
        let root = std::env::temp_dir().join(format!("sysforge_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(r"a\deep\empty")).unwrap();
        std::fs::create_dir_all(root.join("b")).unwrap();
        let data = vec![7u8; 200_000];
        std::fs::write(root.join(r"b\one.bin"), &data).unwrap();
        std::fs::write(root.join("two.bin"), &data).unwrap();
        let mut other = data.clone();
        other[150_000] = 1; // same size and same first 64 KB, different content
        std::fs::write(root.join("three.bin"), &other).unwrap();

        let dups = find_duplicates(&root, 1, &|_| {});
        assert_eq!(dups.len(), 1);
        assert_eq!(dups[0].1.len(), 2);

        let empty = find_empty(&root);
        assert_eq!(empty, vec![root.join("a")]);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
