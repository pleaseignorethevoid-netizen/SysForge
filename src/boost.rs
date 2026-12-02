//! Game Boost. Only levers with documented effects:
//! 1. Power mode "Best performance" (opts every app out of power throttling; no admin).
//!    Falls back to the High performance plan on PCs without the power-mode slider.
//! 2. Game gets high priority and is exempt from power throttling (HighQoS).
//! 3. Chosen background apps are slowed down (EcoQoS: efficiency cores, lower clocks) or closed.
//! Everything is journaled to disk *before* it's changed, so it can be restored even after a crash.

use crate::util;
use crate::win::{self, Guid, Qos};
use eframe::egui::{self, Color32, RichText};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};
use winreg::enums::*;
use winreg::RegKey;

const HIGH_PERF: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
const CONFIG_FILE: &str = "boost_config.json";
const SESSION_FILE: &str = "boost_session.json";
const GPU_PREFS: &str = r"Software\Microsoft\DirectX\UserGpuPreferences";

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Default)]
enum AppMode {
    #[default]
    Leave,
    SlowDown,
    Close,
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct BoostConfig {
    #[serde(default)]
    close_list: Vec<String>,
    #[serde(default)]
    modes: HashMap<String, AppMode>,
    #[serde(default)]
    reopen: bool,
    #[serde(default)]
    game: Option<String>,
}

impl BoostConfig {
    fn mode(&self, name: &str) -> AppMode {
        self.modes.get(name).copied().unwrap_or_else(|| if self.close_list.iter().any(|n| n == name) { AppMode::Close } else { AppMode::Leave })
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct BoostSession {
    active: bool,
    #[serde(default)]
    original_overlay: Option<String>,
    original_scheme: Option<String>,
    created_scheme: Option<String>,
    /// (process name, exe path) of apps that were closed.
    closed: Vec<(String, String)>,
    #[serde(default)]
    throttled: Vec<u32>,
    #[serde(default)]
    game_pids: Vec<u32>,
}

#[derive(Deserialize)]
struct Proc {
    #[serde(rename = "Id")]
    id: u32,
    #[serde(rename = "ProcessName")]
    name: String,
    #[serde(rename = "Path")]
    path: Option<String>,
    #[serde(rename = "WorkingSet64")]
    mem: Option<u64>,
}

#[derive(Clone)]
struct AppInfo {
    path: String,
    mem: u64,
    pids: Vec<u32>,
}

fn running_apps() -> BTreeMap<String, AppInfo> {
    let (_, out) = util::powershell(
        "Get-Process | Where-Object { $_.Path -and $_.Path -notlike \"$env:windir\\*\" } | Select-Object Id,ProcessName,Path,WorkingSet64 | ConvertTo-Json -Compress",
    );
    let procs: Vec<Proc> = serde_json::from_str(out.trim()).unwrap_or_default();
    let me = std::env::current_exe()
        .ok()
        .and_then(|p| p.file_stem().map(|s| s.to_string_lossy().to_lowercase()))
        .unwrap_or_default();
    let mut map: BTreeMap<String, AppInfo> = BTreeMap::new();
    for p in procs {
        let lname = p.name.to_lowercase();
        if lname == me || lname == "explorer" {
            continue;
        }
        let e = map.entry(p.name.clone()).or_insert(AppInfo { path: p.path.clone().unwrap_or_default(), mem: 0, pids: Vec::new() });
        e.mem += p.mem.unwrap_or(0);
        e.pids.push(p.id);
    }
    map
}

fn parse_guid(s: &str) -> Option<String> {
    let i = s.find("GUID:")?;
    let g = s[i + 5..].trim_start().get(..36)?;
    Some(g.to_lowercase())
}

fn active_scheme() -> Option<String> {
    parse_guid(&util::run_capture("powercfg", &["/getactivescheme"]).1)
}

fn schemes() -> Vec<(String, String)> {
    let (_, out) = util::run_capture("powercfg", &["/list"]);
    out.lines()
        .filter_map(|l| {
            let g = parse_guid(l)?;
            let name = l.split('(').nth(1).and_then(|s| s.split(')').next()).unwrap_or("").to_string();
            Some((g, name))
        })
        .collect()
}

/// Switch to a high-performance power plan (desktops without the power-mode slider).
fn plan_boost(session: &mut BoostSession, log: &mut Vec<String>) {
    let all = schemes();
    let target = all
        .iter()
        .find(|(g, _)| g == HIGH_PERF)
        .or_else(|| all.iter().find(|(_, n)| n.to_lowercase().contains("ultimate") || n.to_lowercase().contains("high performance")))
        .map(|(g, _)| g.clone())
        .or_else(|| {
            let (ok, out) = util::run_capture("powercfg", &["/duplicatescheme", HIGH_PERF]);
            let g = if ok { parse_guid(&out) } else { None };
            session.created_scheme = g.clone();
            g
        });
    match target {
        Some(g) => {
            let (ok, out) = util::run_capture("powercfg", &["/setactive", &g]);
            log.push(if ok { "Power plan switched to High performance.".into() } else { format!("Couldn't switch power plan: {}", out.trim()) });
        }
        None => log.push("Couldn't change power settings on this PC.".into()),
    }
}

fn boost_on(cfg: &BoostConfig, log: &mut Vec<String>) -> BoostSession {
    let mut session = BoostSession { active: true, original_scheme: active_scheme(), ..Default::default() };
    let apps = running_apps();

    // Journal first: record what we're about to change.
    session.original_overlay = win::get_power_overlay().map(|g| g.to_string());
    session.throttled = cfg
        .modes
        .iter()
        .filter(|(_, m)| **m == AppMode::SlowDown)
        .filter_map(|(n, _)| apps.get(n))
        .flat_map(|a| a.pids.clone())
        .collect();
    session.game_pids = cfg.game.as_ref().and_then(|g| apps.get(g)).map(|a| a.pids.clone()).unwrap_or_default();
    let _ = util::save_json(SESSION_FILE, &session);

    // 1. Power mode.
    let overlay_ok = session.original_overlay.is_some()
        && Guid::parse(win::OVERLAY_BEST_PERFORMANCE).map(win::set_power_overlay).unwrap_or(false);
    if overlay_ok {
        log.push("Power mode set to Best performance.".into());
    } else {
        session.original_overlay = None;
        plan_boost(&mut session, log);
    }

    // 2. The game.
    if let Some(game) = &cfg.game {
        if session.game_pids.is_empty() {
            log.push(format!("{game} isn't running yet. Start it, then end and restart the boost to prioritise it."));
        } else {
            let ok = session.game_pids.iter().filter(|p| win::set_priority(**p, win::PRIORITY_HIGH) & win::set_process_qos(**p, Qos::High)).count();
            log.push(format!("{game}: high priority and full CPU speed ({ok}/{} processes).", session.game_pids.len()));
        }
    }

    // 3. Background apps.
    let slowed = session.throttled.iter().filter(|p| win::set_process_qos(**p, Qos::Eco)).count();
    if slowed > 0 {
        log.push(format!("Slowed down {slowed} background processes (efficiency mode)."));
    }
    for (name, info) in &apps {
        if cfg.mode(name) != AppMode::Close {
            continue;
        }
        let (ok, _) = util::run_capture("taskkill", &["/F", "/IM", &format!("{name}.exe")]);
        if ok {
            log.push(format!("Closed {name}."));
            session.closed.push((name.clone(), info.path.clone()));
        } else {
            log.push(format!("Couldn't close {name} (it may need admin)."));
        }
    }
    session
}

fn boost_off(session: &BoostSession, reopen: bool, log: &mut Vec<String>) {
    if let Some(g) = session.original_overlay.as_deref().and_then(Guid::parse) {
        log.push(if win::set_power_overlay(g) { "Power mode restored.".into() } else { "Couldn't restore the power mode; set it in Settings > System > Power.".into() });
    } else if let Some(orig) = &session.original_scheme {
        let (ok, _) = util::run_capture("powercfg", &["/setactive", orig]);
        log.push(if ok { "Power plan restored.".into() } else { "Couldn't restore the power plan.".into() });
        if let Some(created) = &session.created_scheme {
            let _ = util::run_capture("powercfg", &["/delete", created]);
        }
    }
    for pid in &session.game_pids {
        win::set_priority(*pid, win::PRIORITY_NORMAL);
        win::set_process_qos(*pid, Qos::Default);
    }
    for pid in &session.throttled {
        win::set_process_qos(*pid, Qos::Default);
    }
    if !session.throttled.is_empty() {
        log.push("Background apps back to normal speed.".into());
    }
    if reopen {
        for (name, path) in &session.closed {
            if path.is_empty() {
                continue;
            }
            // Launch through Explorer so apps never inherit SysForge's admin rights.
            let ok = std::process::Command::new("explorer.exe").arg(path).spawn().is_ok();
            log.push(if ok { format!("Reopened {name}.") } else { format!("Couldn't reopen {name}.") });
        }
    }
}

// ---- Per-game GPU preference (HKCU, no admin). The value is a ';' list, so tokens are merged.

fn gpu_prefs() -> Vec<(String, String)> {
    let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(GPU_PREFS) else { return Vec::new() };
    k.enum_values()
        .flatten()
        .filter(|(n, _)| n != "DirectXUserGlobalSettings")
        .map(|(n, _)| {
            let v: String = k.get_value(&n).unwrap_or_default();
            (n, v)
        })
        .collect()
}

fn set_gpu_pref(exe: &str, pref: Option<u32>) -> Result<(), String> {
    let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(GPU_PREFS).map_err(|e| e.to_string())?;
    let current: String = k.get_value(exe).unwrap_or_default();
    let mut tokens: Vec<String> = current
        .split(';')
        .filter(|t| !t.trim().is_empty() && !t.starts_with("GpuPreference="))
        .map(String::from)
        .collect();
    if let Some(p) = pref {
        tokens.push(format!("GpuPreference={p}"));
    }
    if tokens.is_empty() {
        k.delete_value(exe).map_err(|e| e.to_string())
    } else {
        k.set_value(exe, &format!("{};", tokens.join(";"))).map_err(|e| e.to_string())
    }
}

fn status_rows() -> Vec<(bool, String)> {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut out = Vec::new();
    let hvci: u32 = hklm
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity")
        .and_then(|k| k.get_value("Enabled"))
        .unwrap_or(0);
    out.push((
        true,
        if hvci == 1 {
            "Memory integrity is ON. It protects against kernel malware and costs about 0–10% FPS in some games. SysForge won't turn it off; that's your call in Windows Security > Device security.".into()
        } else {
            "Memory integrity is off.".into()
        },
    ));
    let game_mode: u32 = hkcu.open_subkey(r"Software\Microsoft\GameBar").and_then(|k| k.get_value("AutoGameModeEnabled")).unwrap_or(1);
    out.push((game_mode == 1, format!("Game Mode is {}.", if game_mode == 1 { "on" } else { "off (turn it on in Tweaks)" })));
    let windowed: String = hkcu.open_subkey(GPU_PREFS).and_then(|k| k.get_value("DirectXUserGlobalSettings")).unwrap_or_default();
    let on = windowed.contains("SwapEffectUpgradeEnable=1");
    out.push((
        on,
        format!(
            "Optimizations for windowed games: {}. It lowers latency in windowed/borderless games (Settings > Display > Graphics).",
            if on { "on" } else { "off or default" }
        ),
    ));
    out
}

#[derive(Default)]
struct Shared {
    busy: bool,
    log: Vec<String>,
    apps: BTreeMap<String, AppInfo>,
    session: BoostSession,
}

pub struct BoostPage {
    cfg: BoostConfig,
    shared: Arc<Mutex<Shared>>,
    loaded: bool,
    gpu_msg: Option<(bool, String)>,
}

impl Default for BoostPage {
    fn default() -> Self {
        let cfg: BoostConfig = util::load_json(CONFIG_FILE);
        let session: BoostSession = util::load_json(SESSION_FILE);
        Self { cfg, shared: Arc::new(Mutex::new(Shared { session, ..Default::default() })), loaded: false, gpu_msg: None }
    }
}

impl BoostPage {
    pub fn is_active(&self) -> bool {
        self.shared.lock().unwrap().session.active
    }

    fn refresh_apps(&self, ctx: &egui::Context) {
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let apps = running_apps();
            shared.lock().unwrap().apps = apps;
            ctx.request_repaint();
        });
    }

    fn toggle(&self, ctx: &egui::Context) {
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        let cfg = self.cfg.clone();
        let (active, session) = {
            let mut s = shared.lock().unwrap();
            s.busy = true;
            (s.session.active, s.session.clone())
        };
        std::thread::spawn(move || {
            let mut log = Vec::new();
            let new_session = if active {
                boost_off(&session, cfg.reopen, &mut log);
                log.push("Boost ended.".into());
                BoostSession::default()
            } else {
                let s = boost_on(&cfg, &mut log);
                log.push("Boost is on. Have a good game!".into());
                s
            };
            let _ = util::save_json(SESSION_FILE, &new_session);
            let apps = running_apps();
            let mut s = shared.lock().unwrap();
            s.session = new_session;
            s.log = log;
            s.apps = apps;
            s.busy = false;
            ctx.request_repaint();
        });
    }

    fn save(&self) {
        let _ = util::save_json(CONFIG_FILE, &self.cfg);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
        if !self.loaded {
            self.loaded = true;
            self.refresh_apps(ui.ctx());
        }
        ui.heading("Game Boost");
        ui.label("Before you play: maximum power mode, your game gets priority, and the background apps you choose are slowed down or closed. Click again afterwards to put everything back.");
        ui.weak("Honest note: boosters can't add FPS a well-configured PC doesn't have. This removes background interference and power-saving limits, which helps most on laptops.");
        ui.add_space(6.0);

        let (busy, active, log, apps) = {
            let s = self.shared.lock().unwrap();
            (s.busy, s.session.active, s.log.clone(), s.apps.clone())
        };

        egui::Frame::group(ui.style()).inner_margin(12.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (text, color) = if active { ("BOOST ON", Color32::from_rgb(90, 210, 120)) } else { ("Boost off", Color32::GRAY) };
                ui.label(RichText::new(text).size(22.0).strong().color(color));
                ui.add_space(20.0);
                let label = if active { "⏹ End boost" } else { "🚀 Start boost" };
                if ui.add_enabled(!busy, egui::Button::new(RichText::new(label).size(18.0)).min_size([180.0, 40.0].into())).clicked() {
                    self.toggle(ui.ctx());
                }
                if busy {
                    ui.spinner();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Your game:");
                let current = self.cfg.game.clone().unwrap_or_else(|| "(none)".into());
                egui::ComboBox::from_id_salt("game_pick").selected_text(current).show_ui(ui, |ui| {
                    if ui.selectable_label(self.cfg.game.is_none(), "(none)").clicked() {
                        self.cfg.game = None;
                        self.save();
                    }
                    for name in apps.keys() {
                        if ui.selectable_label(self.cfg.game.as_deref() == Some(name), name).clicked() {
                            self.cfg.game = Some(name.clone());
                            self.save();
                        }
                    }
                });
                ui.weak("Start the game first so it shows up here.");
            });
            if ui.checkbox(&mut self.cfg.reopen, "Reopen closed apps when boost ends").changed() {
                self.save();
            }
        });
        for l in &log {
            ui.label(format!("• {l}"));
        }

        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(RichText::new("Background apps during boost").strong());
                if ui.small_button("⟳ Refresh").clicked() {
                    self.refresh_apps(ui.ctx());
                }
            });
            ui.weak("\"Slow down\" keeps the app running on efficiency cores (safe for voice chat and music). \"Close\" ends it.");
            egui::Grid::new("boost_apps").num_columns(3).striped(true).spacing([14.0, 4.0]).show(ui, |ui| {
                let mut sorted: Vec<_> = apps.iter().collect();
                sorted.sort_by(|a, b| b.1.mem.cmp(&a.1.mem));
                for (name, info) in sorted {
                    if self.cfg.game.as_deref() == Some(name.as_str()) {
                        continue;
                    }
                    ui.label(name).on_hover_text(&info.path);
                    ui.label(util::format_bytes(info.mem));
                    let mut mode = self.cfg.mode(name);
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut mode, AppMode::Leave, "Leave");
                        ui.selectable_value(&mut mode, AppMode::SlowDown, "Slow down");
                        ui.selectable_value(&mut mode, AppMode::Close, "Close");
                    });
                    if mode != self.cfg.mode(name) {
                        self.cfg.close_list.retain(|n| n != name);
                        self.cfg.modes.insert(name.clone(), mode);
                        self.save();
                    }
                    ui.end_row();
                }
            });

            ui.separator();
            ui.label(RichText::new("Graphics card per game").strong());
            ui.weak("On laptops with two GPUs, make sure games use the fast one. Takes effect the next time the game starts.");
            if ui.button("➕ Choose a game (.exe) to run on the high-performance GPU").clicked() {
                if let Some(p) = rfd::FileDialog::new().add_filter("Programs", &["exe"]).pick_file() {
                    let exe = p.display().to_string();
                    self.gpu_msg = Some(match set_gpu_pref(&exe, Some(2)) {
                        Ok(()) => (true, format!("{} will use the high-performance GPU.", p.file_name().unwrap_or_default().to_string_lossy())),
                        Err(e) => (false, e),
                    });
                }
            }
            if let Some((ok, m)) = &self.gpu_msg {
                ui.colored_label(if *ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 120, 100) }, m);
            }
            for (exe, val) in gpu_prefs() {
                ui.horizontal(|ui| {
                    let pref = if val.contains("GpuPreference=2") {
                        "High performance"
                    } else if val.contains("GpuPreference=1") {
                        "Power saving"
                    } else {
                        "Let Windows decide"
                    };
                    ui.label(RichText::new(pref).strong());
                    ui.label(&exe);
                    if val.contains("GpuPreference=") && ui.small_button("Reset").clicked() {
                        self.gpu_msg = Some(match set_gpu_pref(&exe, None) {
                            Ok(()) => (true, "Reset to \"Let Windows decide\".".into()),
                            Err(e) => (false, e),
                        });
                    }
                });
            }

            ui.separator();
            ui.label(RichText::new("Gaming status").strong());
            for (ok, text) in status_rows() {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(if ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 180, 80) }, if ok { "●" } else { "○" });
                    ui.label(text);
                });
            }
            if ui.button("Open Windows graphics settings").clicked() {
                let _ = std::process::Command::new("explorer.exe").arg("ms-settings:display-advancedgraphics").spawn();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_pref_merges_tokens() {
        let exe = r"C:\SysForgeTest\fake_game.exe";
        let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(GPU_PREFS).unwrap();
        k.set_value(exe, &"AutoHDREnable=1;".to_string()).unwrap();
        set_gpu_pref(exe, Some(2)).unwrap();
        let v: String = k.get_value(exe).unwrap();
        assert!(v.contains("AutoHDREnable=1") && v.contains("GpuPreference=2"));
        set_gpu_pref(exe, None).unwrap();
        let v: String = k.get_value(exe).unwrap();
        assert_eq!(v, "AutoHDREnable=1;");
        k.delete_value(exe).unwrap();
    }
}
