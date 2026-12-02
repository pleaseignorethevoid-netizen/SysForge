//! Junk cleaner: temp files, update caches, crash dumps, browser caches, Recycle Bin.
//! Scans first, shows sizes, deletes only after the user confirms.

use crate::util::{self, env_path, format_bytes, windir};
use eframe::egui::{self, Color32, RichText};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

pub struct Category {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub desc: &'static str,
    pub admin: bool,
    pub default_on: bool,
    /// Files modified more recently than this are left alone (installers still using them).
    pub min_age_hours: u64,
    /// Process names (without .exe) that must be closed for this category to clean properly.
    pub procs: &'static [&'static str],
}

macro_rules! cat {
    ($id:expr, $name:expr, $group:expr, $admin:expr, $on:expr, $age:expr, $procs:expr, $desc:expr) => {
        Category { id: $id, name: $name, group: $group, desc: $desc, admin: $admin, default_on: $on, min_age_hours: $age, procs: $procs }
    };
}

pub const GROUPS: &[&str] = &["Windows", "Browsers", "Apps & games", "Developer"];

pub const CATEGORIES: &[Category] = &[
    // ---- Windows
    cat!("user_temp", "User temp files", "Windows", false, true, 24, &[], "Your %TEMP% folder. Files newer than 24 hours are kept in case an installer is using them."),
    cat!("win_temp", "Windows temp files", "Windows", true, true, 24, &[], "C:\\Windows\\Temp. Files newer than 24 hours are kept."),
    cat!("wu_cache", "Windows Update downloads", "Windows", true, true, 72, &[], "Already-installed update packages in SoftwareDistribution\\Download. Files newer than 3 days are kept so pending updates aren't disturbed. For the much bigger component store, use Maintenance > Clean up old Windows components."),
    cat!("delivery_opt", "Delivery Optimization cache", "Windows", true, true, 0, &[], "Update pieces Windows keeps to share with other PCs. Can be several GB."),
    cat!("win_logs", "Windows log files", "Windows", true, true, 168, &[], "Old servicing (CBS) archives and Windows Update logs older than 7 days. Current logs are kept for troubleshooting."),
    cat!("live_kernel", "Live kernel reports", "Windows", true, true, 0, &[], "Diagnostic dumps Windows writes after driver or GPU hangs (C:\\Windows\\LiveKernelReports). Often hundreds of MB."),
    cat!("wer", "Error reports", "Windows", false, true, 0, &[], "Windows Error Reporting archives and queues."),
    cat!("crash_dumps", "Crash dumps", "Windows", false, true, 0, &[], "App crash dumps, minidumps and MEMORY.DMP. Keep these if you're troubleshooting blue screens."),
    cat!("inet_cache", "Internet & WebView cache", "Windows", false, true, 0, &[], "The shared Windows internet cache (INetCache) and the web caches of Store apps. Rebuilt automatically."),
    cat!("thumbcache", "Thumbnail & icon cache", "Windows", false, false, 0, &[], "Explorer rebuilds it automatically; folders with pictures load slower once afterwards. Files Explorer has open are skipped."),
    cat!("shader", "GPU shader caches", "Windows", false, false, 0, &[], "DirectX, NVIDIA, AMD and Intel shader caches. Games recompile shaders afterwards, which can cause stutter for a while. Only clean if a driver update caused problems."),
    cat!("driver_leftovers", "Driver installer leftovers", "Windows", true, false, 0, &[], "Extracted NVIDIA and AMD driver installers in C:\\NVIDIA and C:\\AMD. Safe to remove once the driver is installed; you'd re-download to reinstall."),
    cat!("recycle", "Recycle Bin", "Windows", false, true, 0, &[], "Permanently empties the Recycle Bin on all drives."),
    // ---- Browsers
    cat!("chrome", "Google Chrome cache", "Browsers", false, true, 0, &["chrome"], "Cached web files only. Passwords, cookies, history and logins are not touched."),
    cat!("edge", "Microsoft Edge cache", "Browsers", false, true, 0, &["msedge"], "Cached web files only. Passwords, cookies, history and logins are not touched."),
    cat!("brave", "Brave cache", "Browsers", false, true, 0, &["brave"], "Cached web files only. Passwords, cookies, history and logins are not touched."),
    cat!("opera", "Opera / Opera GX cache", "Browsers", false, true, 0, &["opera"], "Cached web files only. Passwords, cookies, history and logins are not touched."),
    cat!("vivaldi", "Vivaldi cache", "Browsers", false, true, 0, &["vivaldi"], "Cached web files only. Passwords, cookies, history and logins are not touched."),
    cat!("firefox", "Firefox cache", "Browsers", false, true, 0, &["firefox"], "cache2 folders only. Passwords, cookies, history and logins are not touched."),
    // ---- Apps & games
    cat!("discord", "Discord cache", "Apps & games", false, true, 0, &["Discord", "DiscordPTB", "DiscordCanary"], "Cached images and code. Your messages and login stay. Favourited GIFs may need re-adding."),
    cat!("teams", "Microsoft Teams cache", "Apps & games", false, false, 0, &["ms-teams", "Teams"], "Microsoft's documented Teams cache reset. Fixes Teams glitches; you stay signed in, but Teams' local logs are removed."),
    cat!("vscode", "VS Code / Cursor / Windsurf cache", "Apps & games", false, true, 0, &["Code", "Cursor", "Windsurf", "VSCodium"], "Cache, GPU cache, cached extension downloads, logs and crash reports. Settings, extensions and local file history are kept."),
    cat!("slack", "Slack cache", "Apps & games", false, true, 0, &["slack"], "Cached images and code. Messages and login stay."),
    cat!("spotify", "Spotify cache", "Apps & games", false, false, 0, &["Spotify"], "Spotify's streaming cache. Downloaded songs for offline listening may need re-downloading."),
    cat!("steam_web", "Steam web cache & logs", "Apps & games", false, true, 0, &["steam", "steamwebhelper"], "Steam's store/web browser cache, logs and crash dumps. Games and saves are not touched."),
    cat!("steam_shader", "Steam shader caches", "Apps & games", false, false, 0, &["steam"], "Pre-compiled shaders for your Steam games. Games will stutter while they rebuild; only clean to fix graphics glitches or reclaim space from uninstalled games."),
    cat!("epic", "Epic Games Launcher cache & logs", "Apps & games", false, true, 0, &["EpicGamesLauncher"], "Launcher web cache and logs. Games are not touched."),
    // ---- Developer
    cat!("npm", "npm cache", "Developer", false, false, 0, &["node"], "Downloaded npm packages. npm re-downloads what it needs."),
    cat!("pip", "pip cache", "Developer", false, false, 0, &[], "Downloaded Python packages. pip re-downloads what it needs."),
    cat!("nuget", "NuGet cache", "Developer", false, false, 0, &[], "NuGet HTTP and v3 caches (not the global packages folder)."),
    cat!("cargo", "Cargo registry cache", "Developer", false, false, 0, &["cargo"], "Downloaded crate archives. Cargo re-downloads what it needs."),
    cat!("yarn", "Yarn cache", "Developer", false, false, 0, &["node"], "Downloaded Yarn packages."),
    cat!("gradle", "Gradle caches", "Developer", false, false, 0, &["java"], "Gradle dependency and build caches. The next build re-downloads them, which can be slow."),
];

/// Things SysForge deliberately never deletes, shown so users know why.
pub const NEVER_CLEAN: &[(&str, &str)] = &[
    ("Prefetch", "Windows uses it to start apps faster and caps it at 1,024 files itself. Deleting it makes apps launch slower."),
    ("WinSxS (component store)", "Deleting files by hand can stop Windows booting. Use Maintenance > Clean up old Windows components instead."),
    ("C:\\Windows\\Installer", "Deleting installed patches breaks updates and uninstalls of Office and other MSI apps."),
    ("Defender quarantine", "You'd lose the ability to restore a file Defender wrongly flagged."),
    ("Event logs", "They're size-capped (little space) and are what you and support need to troubleshoot problems."),
    ("Browser passwords, cookies, history", "Cleaning them signs you out everywhere. Use your browser's own settings if you want to clear them."),
];

/// A folder to clean. `prefixes` limits deletion to files whose names start with one of them.
struct Root {
    path: PathBuf,
    recursive: bool,
    prefixes: &'static [&'static str],
}

impl Root {
    fn all(path: PathBuf) -> Self {
        Self { path, recursive: true, prefixes: &[] }
    }
}

fn chromium_roots(vendor: &str) -> Vec<Root> {
    let mut roots = Vec::new();
    let Some(local) = env_path("LOCALAPPDATA") else { return roots };
    let user_data = local.join(vendor).join("User Data");
    roots.push(Root::all(user_data.join("GrShaderCache")));
    roots.push(Root::all(user_data.join("ShaderCache")));
    if let Ok(rd) = std::fs::read_dir(&user_data) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name == "Default" || name.starts_with("Profile ") || name == "Guest Profile" {
                let p = e.path();
                for sub in ["Cache", "Code Cache", "GPUCache", "DawnGraphiteCache", "DawnWebGPUCache"] {
                    roots.push(Root::all(p.join(sub)));
                }
                roots.push(Root::all(p.join("Service Worker").join("CacheStorage")));
            }
        }
    }
    roots
}

/// Cache folders that are always safe in Electron/Chromium apps (never Local Storage, IndexedDB or Cookies).
fn electron_roots(base: &std::path::Path) -> Vec<Root> {
    ["Cache", "Code Cache", "GPUCache", "DawnCache", "DawnGraphiteCache", "DawnWebGPUCache", "Crashpad", "logs"]
        .iter()
        .map(|s| Root::all(base.join(s)))
        .collect()
}

fn steam_path() -> Option<PathBuf> {
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};
    let p: String = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam").ok()?.get_value("SteamPath").ok()?;
    Some(PathBuf::from(p.replace('/', "\\")))
}

/// Lower-cased names of running processes (without .exe).
fn running_processes() -> std::collections::HashSet<String> {
    let (_, out) = util::run_capture("tasklist", &["/fo", "csv", "/nh"]);
    out.lines()
        .filter_map(|l| l.split("\",\"").next())
        .map(|n| n.trim_matches('"').trim_end_matches(".exe").to_lowercase())
        .collect()
}

/// Size of a folder that exists, for the Windows.old banner.
fn folder_size(p: &std::path::Path) -> Option<u64> {
    if !p.exists() {
        return None;
    }
    let mut total = 0;
    util::walk_files(p, true, |_, m| total += m.len());
    Some(total)
}

fn roots_for(id: &str) -> Vec<Root> {
    let local = env_path("LOCALAPPDATA").unwrap_or_default();
    let program_data = env_path("ProgramData").unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let win = windir();
    match id {
        "user_temp" => env_path("TEMP").map(Root::all).into_iter().collect(),
        "win_temp" => vec![Root::all(win.join("Temp"))],
        "wu_cache" => vec![Root::all(win.join(r"SoftwareDistribution\Download"))],
        "delivery_opt" => vec![Root::all(win.join(
            r"ServiceProfiles\NetworkService\AppData\Local\Microsoft\Windows\DeliveryOptimization\Cache",
        ))],
        "wer" => vec![
            Root::all(program_data.join(r"Microsoft\Windows\WER\ReportArchive")),
            Root::all(program_data.join(r"Microsoft\Windows\WER\ReportQueue")),
            Root::all(local.join(r"Microsoft\Windows\WER\ReportArchive")),
            Root::all(local.join(r"Microsoft\Windows\WER\ReportQueue")),
        ],
        "crash_dumps" => vec![
            Root::all(local.join("CrashDumps")),
            Root::all(win.join("Minidump")),
            Root { path: win.clone(), recursive: false, prefixes: &["MEMORY.DMP"] },
        ],
        "thumbcache" => vec![Root {
            path: local.join(r"Microsoft\Windows\Explorer"),
            recursive: false,
            prefixes: &["thumbcache_", "iconcache_"],
        }],
        "shader" => {
            let local_low = local.parent().map(|p| p.join("LocalLow")).unwrap_or_default();
            vec![
                Root::all(local.join("D3DSCache")),
                Root::all(local.join(r"NVIDIA\DXCache")),
                Root::all(local.join(r"NVIDIA\GLCache")),
                Root::all(local.join(r"AMD\DxCache")),
                Root::all(local.join(r"AMD\DxcCache")),
                Root::all(local.join(r"AMD\VkCache")),
                Root::all(local_low.join(r"Intel\ShaderCache")),
            ]
        }
        "win_logs" => vec![
            Root { path: win.join(r"Logs\CBS"), recursive: false, prefixes: &["CbsPersist_"] },
            Root::all(win.join(r"Logs\WindowsUpdate")),
        ],
        "live_kernel" => vec![Root::all(win.join("LiveKernelReports"))],
        "inet_cache" => {
            let mut v = vec![Root::all(local.join(r"Microsoft\Windows\INetCache"))];
            if let Ok(rd) = std::fs::read_dir(local.join("Packages")) {
                for e in rd.flatten() {
                    v.push(Root::all(e.path().join(r"AC\INetCache")));
                }
            }
            v
        }
        "driver_leftovers" => vec![Root::all(PathBuf::from(r"C:\NVIDIA")), Root::all(PathBuf::from(r"C:\AMD"))],
        "chrome" => chromium_roots(r"Google\Chrome"),
        "edge" => chromium_roots(r"Microsoft\Edge"),
        "brave" => chromium_roots(r"BraveSoftware\Brave-Browser"),
        "vivaldi" => chromium_roots("Vivaldi"),
        "opera" => {
            let roaming = env_path("APPDATA").unwrap_or_default();
            let mut v = Vec::new();
            for base in [local.join(r"Opera Software"), roaming.join(r"Opera Software")] {
                if let Ok(rd) = std::fs::read_dir(&base) {
                    for e in rd.flatten() {
                        v.extend(electron_roots(&e.path()));
                    }
                }
            }
            v
        }
        "discord" => {
            let roaming = env_path("APPDATA").unwrap_or_default();
            ["discord", "discordptb", "discordcanary"].iter().flat_map(|d| electron_roots(&roaming.join(d))).collect()
        }
        "teams" => {
            let mut v = vec![Root::all(local.join(r"Packages\MSTeams_8wekyb3d8bbwe\LocalCache\Microsoft\MSTeams"))];
            v.extend(electron_roots(&env_path("APPDATA").unwrap_or_default().join(r"Microsoft\Teams")));
            v
        }
        "vscode" => {
            let roaming = env_path("APPDATA").unwrap_or_default();
            let mut v = Vec::new();
            for app in ["Code", "Cursor", "Windsurf", "VSCodium"] {
                let base = roaming.join(app);
                v.extend(electron_roots(&base));
                for sub in ["CachedData", "CachedExtensionVSIXs", "CachedProfilesData"] {
                    v.push(Root::all(base.join(sub)));
                }
            }
            v
        }
        "slack" => electron_roots(&env_path("APPDATA").unwrap_or_default().join("Slack")),
        "spotify" => vec![Root::all(local.join(r"Spotify\Data")), Root::all(local.join(r"Spotify\Browser\Cache"))],
        "steam_web" => {
            let mut v = vec![Root::all(local.join(r"Steam\htmlcache"))];
            if let Some(steam) = steam_path() {
                for sub in [r"appcache\httpcache", "logs", "dumps"] {
                    v.push(Root::all(steam.join(sub)));
                }
            }
            v
        }
        "steam_shader" => steam_path().map(|s| vec![Root::all(s.join(r"steamapps\shadercache"))]).unwrap_or_default(),
        "epic" => {
            let saved = local.join(r"EpicGamesLauncher\Saved");
            let mut v = vec![Root::all(saved.join("Logs"))];
            if let Ok(rd) = std::fs::read_dir(&saved) {
                for e in rd.flatten() {
                    if e.file_name().to_string_lossy().to_lowercase().starts_with("webcache") {
                        v.push(Root::all(e.path()));
                    }
                }
            }
            v.push(Root::all(local.join(r"EpicGamesLauncher\Saved\EBWebView\Default\Cache")));
            v
        }
        "npm" => vec![Root::all(local.join("npm-cache"))],
        "pip" => vec![Root::all(local.join(r"pip\cache"))],
        "nuget" => vec![Root::all(local.join(r"NuGet\v3-cache")), Root::all(local.join(r"NuGet\http-cache"))],
        "cargo" => {
            let home = env_path("CARGO_HOME").or_else(|| env_path("USERPROFILE").map(|p| p.join(".cargo"))).unwrap_or_default();
            vec![Root::all(home.join(r"registry\cache"))]
        }
        "yarn" => vec![Root::all(local.join(r"Yarn\Cache"))],
        "gradle" => vec![Root::all(env_path("USERPROFILE").unwrap_or_default().join(r".gradle\caches"))],
        "firefox" => {
            let mut v = Vec::new();
            if let Ok(rd) = std::fs::read_dir(local.join(r"Mozilla\Firefox\Profiles")) {
                for e in rd.flatten() {
                    v.push(Root::all(e.path().join("cache2")));
                }
            }
            v
        }
        _ => Vec::new(),
    }
}

#[derive(Default, Clone)]
pub struct CatResult {
    pub files: Vec<PathBuf>,
    pub bytes: u64,
    pub count: u64,
}

#[derive(Default)]
struct Shared {
    busy: Option<String>,
    results: HashMap<&'static str, CatResult>,
    summary: Option<String>,
    running: std::collections::HashSet<String>,
    /// Size of Windows.old plus upgrade staging folders, if any exist.
    old_windows: Option<u64>,
}

fn blocking_proc(cat: &Category, running: &std::collections::HashSet<String>) -> Option<&'static str> {
    cat.procs.iter().copied().find(|p| running.contains(&p.to_lowercase()))
}

pub struct CleanerPage {
    selected: HashMap<&'static str, bool>,
    shared: Arc<Mutex<Shared>>,
    confirm: bool,
}

impl Default for CleanerPage {
    fn default() -> Self {
        Self {
            selected: CATEGORIES.iter().map(|c| (c.id, c.default_on)).collect(),
            shared: Arc::default(),
            confirm: false,
        }
    }
}

fn recycle_bin_info() -> (u64, u64) {
    let (_, out) = util::powershell(
        "$s=0;$n=0;(New-Object -ComObject Shell.Application).NameSpace(10).Items()|%{$n++;$s+=[int64]$_.ExtendedProperty('Size')};\"$n $s\"",
    );
    let mut it = out.split_whitespace();
    let n = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let s = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    (n, s)
}

fn scan_category(cat: &Category) -> CatResult {
    let mut r = CatResult::default();
    if cat.id == "recycle" {
        let (n, s) = recycle_bin_info();
        r.count = n;
        r.bytes = s;
        return r;
    }
    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(cat.min_age_hours * 3600))
        .unwrap_or(SystemTime::UNIX_EPOCH);
    for root in roots_for(cat.id) {
        util::walk_files(&root.path, root.recursive, |path, md| {
            if !root.prefixes.is_empty() {
                let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
                if !root.prefixes.iter().any(|p| name.starts_with(&p.to_lowercase())) {
                    return;
                }
            }
            if cat.min_age_hours > 0 {
                if let Ok(m) = md.modified() {
                    if m > cutoff {
                        return;
                    }
                }
            }
            r.bytes += md.len();
            r.count += 1;
            r.files.push(path);
        });
    }
    r
}

/// Short text summary of the last scan, for the assistant's context.
pub fn summary_for_ai(page: &CleanerPage) -> String {
    let s = page.shared.lock().unwrap();
    if s.results.is_empty() {
        return "Junk cleaner: not scanned yet.".into();
    }
    let mut lines = vec!["Junk cleaner scan results:".to_string()];
    for c in CATEGORIES {
        if let Some(r) = s.results.get(c.id) {
            lines.push(format!("- {}: {} files, {}", c.name, r.count, format_bytes(r.bytes)));
        }
    }
    lines.join("\n")
}

impl CleanerPage {
    fn start_scan(&mut self, ctx: &egui::Context) {
        let ids: Vec<&'static str> = CATEGORIES.iter().filter(|c| self.selected[c.id]).map(|c| c.id).collect();
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        {
            let mut s = shared.lock().unwrap();
            s.results.clear();
            s.summary = None;
            s.busy = Some("Scanning…".into());
        }
        std::thread::spawn(move || {
            shared.lock().unwrap().running = running_processes();
            for cat in CATEGORIES.iter().filter(|c| ids.contains(&c.id)) {
                shared.lock().unwrap().busy = Some(format!("Scanning {}…", cat.name));
                ctx.request_repaint();
                let r = scan_category(cat);
                shared.lock().unwrap().results.insert(cat.id, r);
            }
            shared.lock().unwrap().busy = Some("Checking for an old Windows installation…".into());
            ctx.request_repaint();
            let old: u64 = [r"C:\Windows.old", r"C:\$WINDOWS.~BT", r"C:\$WINDOWS.~WS"]
                .iter()
                .filter_map(|p| folder_size(std::path::Path::new(p)))
                .sum();
            shared.lock().unwrap().old_windows = (old > 0).then_some(old);
            shared.lock().unwrap().busy = None;
            ctx.request_repaint();
        });
    }

    fn start_clean(&mut self, ctx: &egui::Context) {
        let ids: Vec<&'static str> = CATEGORIES.iter().filter(|c| self.selected[c.id]).map(|c| c.id).collect();
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        shared.lock().unwrap().busy = Some("Cleaning…".into());
        std::thread::spawn(move || {
            let (mut freed, mut deleted, mut skipped) = (0u64, 0u64, 0u64);
            let running = running_processes();
            let mut skipped_apps = Vec::new();
            for cat in CATEGORIES.iter().filter(|c| ids.contains(&c.id)) {
                if let Some(p) = blocking_proc(cat, &running) {
                    skipped_apps.push(format!("{} ({p} is running)", cat.name));
                    continue;
                }
                shared.lock().unwrap().busy = Some(format!("Cleaning {}…", cat.name));
                ctx.request_repaint();
                let result = shared.lock().unwrap().results.get(cat.id).cloned();
                let Some(result) = result else { continue };
                if cat.id == "recycle" {
                    if result.count > 0 {
                        let (ok, _) = util::powershell("Clear-RecycleBin -Force -ErrorAction SilentlyContinue");
                        let (left, _) = recycle_bin_info();
                        if ok || left == 0 {
                            freed += result.bytes;
                            deleted += result.count;
                        }
                    }
                    continue;
                }
                for f in &result.files {
                    let len = std::fs::metadata(f).map(|m| m.len()).unwrap_or(0);
                    if std::fs::remove_file(f).is_ok() {
                        freed += len;
                        deleted += 1;
                    } else {
                        skipped += 1;
                    }
                }
                for root in roots_for(cat.id) {
                    if root.recursive && root.prefixes.is_empty() {
                        util::remove_empty_dirs(&root.path);
                    }
                }
            }
            let mut s = shared.lock().unwrap();
            s.results.clear();
            s.busy = None;
            let mut summary = format!(
                "Freed {} ({} files deleted, {} skipped because they were in use or protected).",
                format_bytes(freed),
                deleted,
                skipped
            );
            if !skipped_apps.is_empty() {
                summary.push_str(&format!(" Not cleaned, close these apps first: {}.", skipped_apps.join(", ")));
            }
            s.summary = Some(summary);
            s.running = running;
            ctx.request_repaint();
        });
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, elevated: bool) {
        ui.heading("Junk Cleaner");
        ui.label("Analyze first to see what can be removed. Nothing is deleted until you confirm.");
        ui.add_space(6.0);

        let (busy, summary, has_results, total_bytes, total_files) = {
            let s = self.shared.lock().unwrap();
            let bytes: u64 = s.results.iter().filter(|(k, _)| self.selected[*k]).map(|(_, r)| r.bytes).sum();
            let files: u64 = s.results.iter().filter(|(k, _)| self.selected[*k]).map(|(_, r)| r.count).sum();
            (s.busy.clone(), s.summary.clone(), !s.results.is_empty(), bytes, files)
        };

        ui.horizontal(|ui| {
            if ui.add_enabled(busy.is_none(), egui::Button::new("🔍 Analyze")).clicked() {
                self.start_scan(ui.ctx());
            }
            let can_clean = busy.is_none() && has_results && total_files > 0;
            if ui.add_enabled(can_clean, egui::Button::new("🧹 Clean selected")).clicked() {
                self.confirm = true;
            }
            if let Some(b) = &busy {
                ui.spinner();
                ui.label(b);
            } else if has_results {
                ui.label(RichText::new(format!("{} in {} files can be removed", format_bytes(total_bytes), total_files)).strong());
            }
        });
        if let Some(s) = &summary {
            ui.colored_label(Color32::from_rgb(120, 200, 120), s);
        }
        if !elevated {
            ui.colored_label(
                Color32::from_rgb(230, 180, 80),
                "Not running as admin: system folders marked (admin) will be mostly skipped.",
            );
        }
        let old_windows = self.shared.lock().unwrap().old_windows;
        if let Some(size) = old_windows {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    Color32::from_rgb(120, 180, 240),
                    format!("A previous Windows installation is using {}+. Removing it frees the space but ends the option to roll back the last Windows upgrade.", format_bytes(size)),
                );
                if ui.button("Remove with Windows Storage settings").clicked() {
                    let _ = std::process::Command::new("explorer.exe").arg("ms-settings:storagerecommendations").spawn();
                }
            });
        }
        ui.separator();

        let running = self.shared.lock().unwrap().running.clone();
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for group in GROUPS {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(*group).strong().size(16.0));
                    if busy.is_none() {
                        if ui.small_button("All").clicked() {
                            CATEGORIES.iter().filter(|c| c.group == *group).for_each(|c| {
                                self.selected.insert(c.id, true);
                            });
                        }
                        if ui.small_button("None").clicked() {
                            CATEGORIES.iter().filter(|c| c.group == *group).for_each(|c| {
                                self.selected.insert(c.id, false);
                            });
                        }
                    }
                });
                egui::Grid::new(format!("clean_{group}")).num_columns(4).striped(true).spacing([16.0, 6.0]).show(ui, |ui| {
                    for c in CATEGORIES.iter().filter(|c| c.group == *group) {
                        let label = if c.admin { format!("{} (admin)", c.name) } else { c.name.to_string() };
                        let sel = self.selected.get_mut(c.id).unwrap();
                        ui.add_enabled(busy.is_none(), egui::Checkbox::new(sel, label)).on_hover_text(c.desc);
                        let s = self.shared.lock().unwrap();
                        match s.results.get(c.id) {
                            Some(r) => {
                                ui.label(format_bytes(r.bytes));
                                ui.weak(format!("{} files", r.count));
                            }
                            None => {
                                ui.weak("—");
                                ui.label("");
                            }
                        }
                        match blocking_proc(c, &running) {
                            Some(p) => ui.colored_label(Color32::from_rgb(230, 180, 80), format!("close {p} first")),
                            None => ui.label(""),
                        };
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
            }
            ui.weak("Hover over an item to see exactly what it removes.");
            ui.add_space(6.0);
            ui.collapsing("What SysForge never cleans, and why", |ui| {
                for (what, why) in NEVER_CLEAN {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(*what).strong());
                        ui.label(*why);
                    });
                }
            });
        });

        if self.confirm {
            let mut open = true;
            egui::Window::new("Confirm cleanup")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .open(&mut open)
                .show(ui.ctx(), |ui| {
                    ui.label(format!(
                        "Permanently delete {} files ({})? This can't be undone.",
                        total_files,
                        format_bytes(total_bytes)
                    ));
                    ui.horizontal(|ui| {
                        if ui.button("Delete").clicked() {
                            self.confirm = false;
                            self.start_clean(ui.ctx());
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
