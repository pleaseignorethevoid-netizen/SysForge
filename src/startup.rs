//! Startup manager. Enables/disables entries the same way Task Manager does
//! (StartupApproved flags), so changes are reversible and show up in Task Manager too.

use crate::util;
use eframe::egui::{self, Color32, RichText};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use winreg::enums::*;
use winreg::{RegKey, RegValue, HKEY};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

#[derive(Clone, Copy, PartialEq)]
pub enum Source {
    UserRun,
    MachineRun,
    MachineRun32,
    UserFolder,
    CommonFolder,
}

impl Source {
    fn label(self) -> &'static str {
        match self {
            Source::UserRun => "Registry (you)",
            Source::MachineRun => "Registry (all users)",
            Source::MachineRun32 => "Registry (all users, 32-bit)",
            Source::UserFolder => "Startup folder (you)",
            Source::CommonFolder => "Startup folder (all users)",
        }
    }
    fn needs_admin(self) -> bool {
        matches!(self, Source::MachineRun | Source::MachineRun32 | Source::CommonFolder)
    }
    /// (hive, StartupApproved subkey) that stores this source's enabled flag.
    fn approved(self) -> (HKEY, String) {
        match self {
            Source::UserRun => (HKEY_CURRENT_USER, format!(r"{APPROVED}\Run")),
            Source::MachineRun => (HKEY_LOCAL_MACHINE, format!(r"{APPROVED}\Run")),
            Source::MachineRun32 => (HKEY_LOCAL_MACHINE, format!(r"{APPROVED}\Run32")),
            Source::UserFolder => (HKEY_CURRENT_USER, format!(r"{APPROVED}\StartupFolder")),
            Source::CommonFolder => (HKEY_LOCAL_MACHINE, format!(r"{APPROVED}\StartupFolder")),
        }
    }
}

#[derive(Clone)]
pub struct StartupItem {
    pub name: String,
    pub command: String,
    pub source: Source,
    pub enabled: bool,
    pub file: Option<PathBuf>,
}

fn is_enabled(source: Source, name: &str) -> bool {
    let (hive, path) = source.approved();
    RegKey::predef(hive)
        .open_subkey(&path)
        .and_then(|k| k.get_raw_value(name))
        .map(|v| v.bytes.first().map(|b| b & 1 == 0).unwrap_or(true))
        .unwrap_or(true)
}

pub fn list() -> Vec<StartupItem> {
    let mut items = Vec::new();
    for (hive, path, source) in [
        (HKEY_CURRENT_USER, RUN, Source::UserRun),
        (HKEY_LOCAL_MACHINE, RUN, Source::MachineRun),
        (HKEY_LOCAL_MACHINE, RUN32, Source::MachineRun32),
    ] {
        let Ok(key) = RegKey::predef(hive).open_subkey(path) else { continue };
        for (name, _) in key.enum_values().flatten() {
            if name.is_empty() {
                continue;
            }
            let command: String = key.get_value(&name).unwrap_or_default();
            let enabled = is_enabled(source, &name);
            items.push(StartupItem { name, command, source, enabled, file: None });
        }
    }
    let folders = [
        (util::env_path("APPDATA").map(|p| p.join(r"Microsoft\Windows\Start Menu\Programs\Startup")), Source::UserFolder),
        (util::env_path("ProgramData").map(|p| p.join(r"Microsoft\Windows\Start Menu\Programs\StartUp")), Source::CommonFolder),
    ];
    for (dir, source) in folders {
        let Some(dir) = dir else { continue };
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let enabled = is_enabled(source, &name);
            items.push(StartupItem { command: e.path().display().to_string(), name, source, enabled, file: Some(e.path()) });
        }
    }
    items.sort_by_key(|i| i.name.to_lowercase());
    items
}

pub fn set_enabled(item: &StartupItem, enable: bool) -> Result<(), String> {
    let (hive, path) = item.source.approved();
    let (key, _) = RegKey::predef(hive).create_subkey(&path).map_err(|e| {
        if item.source.needs_admin() {
            "This entry applies to all users. Restart SysForge as admin to change it.".to_string()
        } else {
            e.to_string()
        }
    })?;
    // 12 bytes: status (2 = enabled, 3 = disabled), 3 zero bytes, FILETIME of the change.
    let filetime = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64 / 100 + 116_444_736_000_000_000)
        .unwrap_or(0);
    let mut bytes = vec![if enable { 2 } else { 3 }, 0, 0, 0];
    bytes.extend_from_slice(&filetime.to_le_bytes());
    key.set_raw_value(&item.name, &RegValue { bytes, vtype: REG_BINARY })
        .map_err(|e| e.to_string())
}

pub struct StartupPage {
    items: Vec<StartupItem>,
    loaded: bool,
    message: Option<(bool, String)>,
    tab: Tab,
    show_microsoft_tasks: bool,
    extra: Arc<Mutex<Extra>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Programs,
    Tasks,
    Services,
    Security,
}

#[derive(Default)]
struct Extra {
    busy: Option<String>,
    tasks: Option<Vec<TaskInfo>>,
    services: Option<Vec<ServiceInfo>>,
    publishers: HashMap<String, String>,
    publishers_requested: bool,
    message: Option<(bool, String)>,
}

#[derive(Deserialize, Clone)]
struct TaskInfo {
    #[serde(rename = "TaskName")]
    name: String,
    #[serde(rename = "TaskPath")]
    path: String,
    #[serde(rename = "State")]
    state: String,
    #[serde(rename = "Exec", default)]
    exec: Option<String>,
    #[serde(rename = "Trigger", default)]
    trigger: String,
}

#[derive(Deserialize, Clone)]
struct ServiceInfo {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "DisplayName")]
    display: Option<String>,
    #[serde(rename = "StartMode")]
    start_mode: Option<String>,
    #[serde(rename = "State")]
    state: Option<String>,
    #[serde(rename = "PathName")]
    path: Option<String>,
    #[serde(rename = "DelayedAutoStart", default)]
    delayed: Option<bool>,
}

impl ServiceInfo {
    fn mode_label(&self) -> &'static str {
        match (self.start_mode.as_deref(), self.delayed) {
            (Some("Auto"), Some(true)) => "Automatic (delayed)",
            (Some("Auto"), _) => "Automatic",
            (Some("Manual"), _) => "Manual",
            (Some("Disabled"), _) => "Disabled",
            _ => "Unknown",
        }
    }
}

const SERVICE_BACKUP: &str = "service_backups.json";

fn ps_json<T: serde::de::DeserializeOwned>(script: &str) -> Result<Vec<T>, String> {
    let (ok, out) = util::powershell(script);
    let out = out.trim();
    if out.is_empty() {
        return if ok { Ok(Vec::new()) } else { Err("PowerShell query failed".into()) };
    }
    if out.starts_with('[') {
        serde_json::from_str(out).map_err(|e| e.to_string())
    } else {
        serde_json::from_str::<T>(out).map(|v| vec![v]).map_err(|e| e.to_string())
    }
}

fn load_tasks() -> Result<Vec<TaskInfo>, String> {
    ps_json(
        "Get-ScheduledTask | ForEach-Object { $t = $_; $tr = $t.Triggers | Where-Object { $_.CimClass.CimClassName -in 'MSFT_TaskLogonTrigger','MSFT_TaskBootTrigger' } | Select-Object -First 1; \
         if ($tr) { [pscustomobject]@{ TaskName = $t.TaskName; TaskPath = $t.TaskPath; State = \"$($t.State)\"; \
         Exec = ($t.Actions | Select-Object -First 1).Execute; Trigger = $(if ($tr.CimClass.CimClassName -eq 'MSFT_TaskLogonTrigger') {'At sign-in'} else {'At boot'}) } } } | ConvertTo-Json -Compress",
    )
}

fn load_services() -> Result<Vec<ServiceInfo>, String> {
    let mut v: Vec<ServiceInfo> = ps_json(
        "Get-CimInstance Win32_Service | Where-Object { $_.PathName -and $_.PathName -notmatch '\\\\Windows\\\\(system32|SysWOW64|servicing|Microsoft.NET)' } | \
         Select-Object Name,DisplayName,StartMode,State,PathName,DelayedAutoStart | ConvertTo-Json -Compress",
    )?;
    v.sort_by_key(|s| s.display.clone().unwrap_or_default().to_lowercase());
    Ok(v)
}

/// Extracts the executable path from a command line and expands %VARS%.
pub fn exe_from_command(cmd: &str) -> Option<String> {
    let cmd = cmd.trim();
    let raw = if let Some(rest) = cmd.strip_prefix('"') {
        rest.split('"').next()?.to_string()
    } else {
        let lower = cmd.to_lowercase();
        let end = lower.find(".exe").map(|i| i + 4).unwrap_or_else(|| cmd.find(' ').unwrap_or(cmd.len()));
        cmd[..end].to_string()
    };
    let mut out = String::new();
    let mut parts = raw.split('%');
    out.push_str(parts.next().unwrap_or(""));
    let mut in_var = true;
    for p in parts {
        if in_var {
            match std::env::var(p) {
                Ok(v) => out.push_str(&v),
                Err(_) => {
                    out.push('%');
                    out.push_str(p);
                    out.push('%');
                }
            }
        } else {
            out.push_str(p);
        }
        in_var = !in_var;
    }
    Some(out)
}

/// Signer names for executables (handles catalog-signed Windows files too).
fn load_publishers(paths: Vec<String>) -> HashMap<String, String> {
    let list = util::app_data_dir().join("sig_paths.txt");
    if std::fs::write(&list, paths.join("\n")).is_err() {
        return HashMap::new();
    }
    #[derive(Deserialize)]
    struct Sig {
        #[serde(rename = "Path")]
        path: String,
        #[serde(rename = "Signer")]
        signer: Option<String>,
        #[serde(rename = "Status")]
        status: String,
    }
    let script = format!(
        "Get-Content -LiteralPath '{}' | Where-Object {{ $_ -and (Test-Path -LiteralPath $_) }} | ForEach-Object {{ $s = Get-AuthenticodeSignature -LiteralPath $_; \
         [pscustomobject]@{{ Path = $_; Status = \"$($s.Status)\"; Signer = $s.SignerCertificate.Subject }} }} | ConvertTo-Json -Compress",
        list.display()
    );
    let sigs: Vec<Sig> = ps_json(&script).unwrap_or_default();
    let _ = std::fs::remove_file(&list);
    sigs.into_iter()
        .map(|s| {
            let name = s
                .signer
                .as_deref()
                .and_then(|subj| subj.split(", ").find_map(|p| p.strip_prefix("CN=")))
                .map(|cn| cn.trim_matches('"').to_string());
            let label = match (s.status.as_str(), name) {
                ("Valid", Some(n)) => n,
                ("NotSigned", _) => "⚠ Not signed".to_string(),
                (st, Some(n)) => format!("{n} ({st})"),
                (st, None) => format!("⚠ {st}"),
            };
            (s.path.to_lowercase(), label)
        })
        .collect()
}

/// Read-only checks for common autostart hijacks.
fn security_findings() -> Vec<(bool, String)> {
    let mut out = Vec::new();
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(k) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon") {
        let shell: String = k.get_value("Shell").unwrap_or_default();
        let ok = shell.trim().eq_ignore_ascii_case("explorer.exe");
        out.push((ok, format!("Winlogon Shell = \"{shell}\" {}", if ok { "(normal)" } else { "— expected explorer.exe; malware often changes this" })));
        let userinit: String = k.get_value("Userinit").unwrap_or_default();
        let ok = userinit.trim().trim_end_matches(',').to_lowercase().ends_with(r"system32\userinit.exe")
            && !userinit.trim().trim_end_matches(',').contains(',');
        out.push((ok, format!("Winlogon Userinit = \"{userinit}\" {}", if ok { "(normal)" } else { "— extra programs are listed here" })));
    }
    for (path, label) in [
        (r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Windows", "AppInit_DLLs (64-bit)"),
        (r"SOFTWARE\WOW6432Node\Microsoft\Windows NT\CurrentVersion\Windows", "AppInit_DLLs (32-bit)"),
    ] {
        if let Ok(k) = hklm.open_subkey(path) {
            let dlls: String = k.get_value("AppInit_DLLs").unwrap_or_default();
            let load: u32 = k.get_value("LoadAppInit_DLLs").unwrap_or(0);
            let ok = dlls.trim().is_empty() || load == 0;
            out.push((ok, format!("{label}: {}", if ok { "not in use (normal)".to_string() } else { format!("loads \"{dlls}\" into every app — check what this is") })));
        }
    }
    if let Ok(k) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options") {
        let mut hijacks = Vec::new();
        for name in k.enum_keys().flatten() {
            if let Ok(sub) = k.open_subkey(&name) {
                if let Ok(dbg) = sub.get_value::<String, _>("Debugger") {
                    hijacks.push(format!("{name} → {dbg}"));
                }
            }
        }
        if hijacks.is_empty() {
            out.push((true, "Image File Execution Options: no programs redirected (normal)".into()));
        } else {
            out.push((false, format!("These programs are redirected to another program when launched: {}. Debuggers do this legitimately; malware does too.", hijacks.join("; "))));
        }
    }
    if let Ok(k) = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\ShellIconOverlayIdentifiers") {
        let n = k.enum_keys().flatten().count();
        out.push((
            n <= 11,
            format!("Shell icon overlays: {n} registered. Windows shows only 11 (plus 4 of its own), so sync apps like OneDrive or Dropbox can lose their icons when there are more."),
        ));
    }
    out
}

impl Default for StartupPage {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            loaded: false,
            message: None,
            tab: Tab::Programs,
            show_microsoft_tasks: false,
            extra: Arc::default(),
        }
    }
}

pub fn summary_for_ai() -> String {
    let items = list();
    let mut lines = vec![format!("Startup programs ({} total):", items.len())];
    for i in &items {
        lines.push(format!("- {} [{}] {}", i.name, if i.enabled { "enabled" } else { "disabled" }, i.command));
    }
    lines.join("\n")
}

impl StartupPage {
    pub fn ui(&mut self, ui: &mut egui::Ui, elevated: bool) {
        if !self.loaded {
            self.items = list();
            self.loaded = true;
        }
        ui.heading("Startup Manager");
        ui.horizontal(|ui| {
            for (t, label) in [
                (Tab::Programs, "Programs"),
                (Tab::Tasks, "Scheduled tasks"),
                (Tab::Services, "Services"),
                (Tab::Security, "Security check"),
            ] {
                if ui.selectable_label(self.tab == t, label).clicked() {
                    self.tab = t;
                }
            }
        });
        ui.separator();
        match self.tab {
            Tab::Programs => self.programs_ui(ui, elevated),
            Tab::Tasks => self.tasks_ui(ui, elevated),
            Tab::Services => self.services_ui(ui, elevated),
            Tab::Security => {
                ui.label("Read-only checks of places malware uses to start itself. Nothing is changed.");
                for (ok, text) in security_findings() {
                    let (icon, color) = if ok { ("✔", Color32::from_rgb(120, 200, 120)) } else { ("⚠", Color32::from_rgb(230, 180, 80)) };
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(color, icon);
                        ui.label(text);
                    });
                }
                ui.weak("If something here looks wrong, run a full scan in Windows Security before changing anything.");
            }
        }
    }

    fn spawn<F: FnOnce(&Arc<Mutex<Extra>>) + Send + 'static>(&self, ctx: &egui::Context, label: &str, f: F) {
        let extra = self.extra.clone();
        let ctx = ctx.clone();
        extra.lock().unwrap().busy = Some(label.to_string());
        std::thread::spawn(move || {
            f(&extra);
            extra.lock().unwrap().busy = None;
            ctx.request_repaint();
        });
    }

    fn tasks_ui(&mut self, ui: &mut egui::Ui, elevated: bool) {
        let (busy, tasks, msg) = {
            let e = self.extra.lock().unwrap();
            (e.busy.clone(), e.tasks.clone(), e.message.clone())
        };
        if tasks.is_none() && busy.is_none() {
            self.spawn(ui.ctx(), "Loading scheduled tasks…", |e| {
                let r = load_tasks();
                let mut g = e.lock().unwrap();
                match r {
                    Ok(t) => g.tasks = Some(t),
                    Err(err) => {
                        g.tasks = Some(Vec::new());
                        g.message = Some((false, err));
                    }
                }
            });
        }
        ui.label("Tasks that run when you sign in or when Windows starts. Disabling one stops it running; enable it again anytime.");
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.show_microsoft_tasks, "Show Windows' own tasks");
            if ui.add_enabled(busy.is_none(), egui::Button::new("⟳ Refresh")).clicked() {
                self.extra.lock().unwrap().tasks = None;
            }
            if let Some(b) = &busy {
                ui.spinner();
                ui.label(b);
            }
        });
        if let Some((ok, m)) = &msg {
            ui.colored_label(if *ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 120, 100) }, m);
        }
        let Some(tasks) = tasks else { return };
        let mut action: Option<(TaskInfo, bool)> = None;
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            egui::Grid::new("tasks").num_columns(4).striped(true).spacing([12.0, 5.0]).show(ui, |ui| {
                for t in tasks.iter().filter(|t| self.show_microsoft_tasks || !t.path.starts_with(r"\Microsoft\")) {
                    let enabled = t.state != "Disabled";
                    let mut on = enabled;
                    if ui.add_enabled(busy.is_none(), egui::Checkbox::without_text(&mut on)).changed() {
                        action = Some((t.clone(), on));
                    }
                    ui.label(&t.name).on_hover_text(format!("{}{}", t.path, t.name));
                    ui.weak(&t.trigger);
                    ui.label(RichText::new(t.exec.clone().unwrap_or_default()).monospace().small());
                    ui.end_row();
                }
            });
        });
        if let Some((t, on)) = action {
            let verb = if on { "Enable" } else { "Disable" };
            let script = format!(
                "{verb}-ScheduledTask -TaskName '{}' -TaskPath '{}' -ErrorAction Stop | Out-Null",
                t.name.replace('\'', "''"),
                t.path.replace('\'', "''")
            );
            self.spawn(ui.ctx(), "Updating task…", move |e| {
                let (ok, out) = util::powershell(&script);
                let mut g = e.lock().unwrap();
                g.message = Some(if ok {
                    (true, format!("{} {}.", t.name, if on { "enabled" } else { "disabled" }))
                } else if !elevated {
                    (false, format!("Couldn't change {}: it needs admin. Use \"Restart as admin\".", t.name))
                } else {
                    (false, format!("Couldn't change {}: {}", t.name, out.trim()))
                });
                g.tasks = load_tasks().ok();
            });
        }
    }

    fn services_ui(&mut self, ui: &mut egui::Ui, elevated: bool) {
        let (busy, services, msg) = {
            let e = self.extra.lock().unwrap();
            (e.busy.clone(), e.services.clone(), e.message.clone())
        };
        if services.is_none() && busy.is_none() {
            self.spawn(ui.ctx(), "Loading services…", |e| {
                let r = load_services();
                let mut g = e.lock().unwrap();
                match r {
                    Ok(s) => g.services = Some(s),
                    Err(err) => {
                        g.services = Some(Vec::new());
                        g.message = Some((false, err));
                    }
                }
            });
        }
        ui.label("Background services installed by apps (Windows' own services are hidden so they can't be broken by accident). \"Manual\" means the service only starts when something needs it.");
        if !elevated {
            ui.colored_label(Color32::from_rgb(230, 180, 80), "Changing services needs admin.");
        }
        let backups: HashMap<String, String> = util::load_json(SERVICE_BACKUP);
        ui.horizontal(|ui| {
            if ui.add_enabled(busy.is_none(), egui::Button::new("⟳ Refresh")).clicked() {
                self.extra.lock().unwrap().services = None;
            }
            if !backups.is_empty() && ui.add_enabled(busy.is_none() && elevated, egui::Button::new(format!("↩ Restore {} changed service(s)", backups.len()))).clicked() {
                let b = backups.clone();
                self.spawn(ui.ctx(), "Restoring services…", move |e| {
                    let mut failed = Vec::new();
                    for (name, mode) in &b {
                        let (ok, _) = util::run_capture("sc.exe", &["config", name, "start=", mode]);
                        if !ok {
                            failed.push(name.clone());
                        }
                    }
                    let _ = util::save_json(SERVICE_BACKUP, &HashMap::<String, String>::new());
                    let mut g = e.lock().unwrap();
                    g.message = Some(if failed.is_empty() { (true, "All services restored.".into()) } else { (false, format!("Couldn't restore: {}", failed.join(", "))) });
                    g.services = load_services().ok();
                });
            }
            if let Some(b) = &busy {
                ui.spinner();
                ui.label(b);
            }
        });
        if let Some((ok, m)) = &msg {
            ui.colored_label(if *ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 120, 100) }, m);
        }
        let Some(services) = services else { return };
        let mut change: Option<(ServiceInfo, &'static str)> = None;
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            egui::Grid::new("services").num_columns(4).striped(true).spacing([12.0, 5.0]).show(ui, |ui| {
                ui.label(RichText::new("Service").strong());
                ui.label(RichText::new("Status").strong());
                ui.label(RichText::new("Starts").strong());
                ui.label(RichText::new("Change to").strong());
                ui.end_row();
                for s in &services {
                    ui.label(s.display.clone().unwrap_or_else(|| s.name.clone())).on_hover_text(format!("{}\n{}", s.name, s.path.clone().unwrap_or_default()));
                    ui.weak(s.state.clone().unwrap_or_default());
                    ui.label(s.mode_label());
                    ui.horizontal(|ui| {
                        for (label, sc) in [("Auto", "auto"), ("Delayed", "delayed-auto"), ("Manual", "demand"), ("Disabled", "disabled")] {
                            let current = matches!(
                                (sc, s.mode_label()),
                                ("auto", "Automatic") | ("delayed-auto", "Automatic (delayed)") | ("demand", "Manual") | ("disabled", "Disabled")
                            );
                            if ui.add_enabled(elevated && busy.is_none() && !current, egui::Button::new(label).small()).clicked() {
                                change = Some((s.clone(), sc));
                            }
                        }
                    });
                    ui.end_row();
                }
            });
        });
        if let Some((s, mode)) = change {
            let original = match s.mode_label() {
                "Automatic (delayed)" => "delayed-auto",
                "Automatic" => "auto",
                "Manual" => "demand",
                "Disabled" => "disabled",
                _ => "demand",
            };
            self.spawn(ui.ctx(), "Changing service…", move |e| {
                let mut backups: HashMap<String, String> = util::load_json(SERVICE_BACKUP);
                backups.entry(s.name.clone()).or_insert_with(|| original.to_string());
                let _ = util::save_json(SERVICE_BACKUP, &backups);
                let (ok, out) = util::run_capture("sc.exe", &["config", &s.name, "start=", mode]);
                let mut g = e.lock().unwrap();
                g.message = Some(if ok {
                    (true, format!("{} will now start: {mode}. Use Restore to undo.", s.display.clone().unwrap_or(s.name.clone())))
                } else {
                    (false, out.trim().to_string())
                });
                g.services = load_services().ok();
            });
        }
    }

    fn programs_ui(&mut self, ui: &mut egui::Ui, elevated: bool) {
        // Publisher lookup runs once in the background.
        let need_pubs = !self.extra.lock().unwrap().publishers_requested;
        if need_pubs {
            self.extra.lock().unwrap().publishers_requested = true;
            let paths: Vec<String> = self.items.iter().filter_map(|i| exe_from_command(&i.command)).collect();
            let extra = self.extra.clone();
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let p = load_publishers(paths);
                extra.lock().unwrap().publishers = p;
                ctx.request_repaint();
            });
        }
        let publishers = self.extra.lock().unwrap().publishers.clone();
        ui.label("Programs that launch when you sign in. Disabling is the same switch Task Manager uses and can be turned back on anytime.");
        ui.horizontal(|ui| {
            if ui.button("⟳ Refresh").clicked() {
                self.items = list();
                self.message = None;
            }
            let on = self.items.iter().filter(|i| i.enabled).count();
            ui.label(format!("{on} of {} enabled", self.items.len()));
        });
        if let Some((ok, m)) = &self.message {
            let color = if *ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 120, 100) };
            ui.colored_label(color, m);
        }
        ui.separator();

        let mut toggle: Option<(usize, bool)> = None;
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            egui::Grid::new("startup_grid").num_columns(5).striped(true).spacing([14.0, 6.0]).show(ui, |ui| {
                ui.label(RichText::new("Enabled").strong());
                ui.label(RichText::new("Name").strong());
                ui.label(RichText::new("Publisher").strong());
                ui.label(RichText::new("Where").strong());
                ui.label(RichText::new("Command").strong());
                ui.end_row();
                for (idx, item) in self.items.iter().enumerate() {
                    let mut on = item.enabled;
                    let locked = item.source.needs_admin() && !elevated;
                    let resp = ui.add_enabled(!locked, egui::Checkbox::without_text(&mut on));
                    if locked {
                        resp.on_disabled_hover_text("Applies to all users; restart as admin to change.");
                    }
                    if on != item.enabled {
                        toggle = Some((idx, on));
                    }
                    ui.label(&item.name);
                    let publisher = exe_from_command(&item.command)
                        .and_then(|p| publishers.get(&p.to_lowercase()).cloned())
                        .unwrap_or_else(|| "…".into());
                    ui.weak(publisher);
                    ui.weak(item.source.label());
                    let cmd: String = item.command.chars().take(90).collect();
                    let resp = ui.label(RichText::new(cmd).monospace().small()).on_hover_text(&item.command);
                    if let Some(f) = &item.file {
                        resp.context_menu(|ui| {
                            if ui.button("Show file").clicked() {
                                util::open_in_explorer(f, true);
                                ui.close_menu();
                            }
                        });
                    }
                    ui.end_row();
                }
            });
        });

        if let Some((idx, on)) = toggle {
            let item = self.items[idx].clone();
            match set_enabled(&item, on) {
                Ok(()) => {
                    self.items[idx].enabled = on;
                    self.message = Some((true, format!("{} {}.", item.name, if on { "enabled" } else { "disabled" })));
                }
                Err(e) => self.message = Some((false, e)),
            }
        }
    }
}
