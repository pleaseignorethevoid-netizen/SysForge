//! Registry tweaks (each one backed up and revertible) and maintenance commands
//! (sfc, DISM, network reset, TRIM, ...).
//!
//! Deliberately NOT included: disabling Defender, UAC, SmartScreen, Windows Update, CPU
//! security mitigations, or "RAM optimizers". They trade real security for no measurable speed.

use crate::util;
use eframe::egui::{self, Color32, RichText};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use winreg::enums::*;
use winreg::{RegKey, RegValue};

#[derive(Clone, Copy, PartialEq)]
pub enum Hive {
    User,
    Machine,
}

#[derive(Clone, Copy)]
pub enum Val {
    Dword(u32),
    Sz(&'static str),
}

pub struct RegSet {
    pub hive: Hive,
    pub path: &'static str,
    pub name: &'static str,
    pub val: Val,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Restart {
    None,
    Explorer,
    SignOut,
    Reboot,
}

impl Restart {
    fn label(self) -> &'static str {
        match self {
            Restart::None => "",
            Restart::Explorer => "Restart Explorer",
            Restart::SignOut => "Sign out",
            Restart::Reboot => "Restart PC",
        }
    }
}

pub struct Tweak {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub desc: &'static str,
    pub impact: &'static str,
    pub restart: Restart,
    pub sets: &'static [RegSet],
}

impl Tweak {
    pub fn needs_admin(&self) -> bool {
        self.sets.iter().any(|s| s.hive == Hive::Machine)
    }
}

const fn u(path: &'static str, name: &'static str, v: u32) -> RegSet {
    RegSet { hive: Hive::User, path, name, val: Val::Dword(v) }
}
const fn us(path: &'static str, name: &'static str, v: &'static str) -> RegSet {
    RegSet { hive: Hive::User, path, name, val: Val::Sz(v) }
}
const fn m(path: &'static str, name: &'static str, v: u32) -> RegSet {
    RegSet { hive: Hive::Machine, path, name, val: Val::Dword(v) }
}
const fn ms(path: &'static str, name: &'static str, v: &'static str) -> RegSet {
    RegSet { hive: Hive::Machine, path, name, val: Val::Sz(v) }
}

const ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const CDM: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const MMSP: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";

pub const CATEGORIES: &[&str] = &["Privacy & ads", "AI features", "Explorer & UI", "Gaming", "Windows Update", "Security", "System"];

pub const TWEAKS: &[Tweak] = &[
    // ---- Privacy & ads
    Tweak { id: "no_suggestions", name: "Turn off Start/Settings suggestions and auto-installed apps", category: "Privacy & ads",
        desc: "Stops promoted apps, tips and \"suggested\" content in Start, Settings and the lock screen, and stops Windows silently installing sponsored apps.",
        impact: "Less clutter", restart: Restart::None,
        sets: &[u(CDM, "SubscribedContent-338388Enabled", 0), u(CDM, "SubscribedContent-338389Enabled", 0), u(CDM, "SubscribedContent-353694Enabled", 0),
                u(CDM, "SubscribedContent-353696Enabled", 0), u(CDM, "SystemPaneSuggestionsEnabled", 0), u(CDM, "SilentInstalledAppsEnabled", 0), u(CDM, "SoftLandingEnabled", 0)] },
    Tweak { id: "no_ad_id", name: "Turn off advertising ID", category: "Privacy & ads",
        desc: "Apps can no longer use your advertising ID for personalised ads.", impact: "Privacy", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0)] },
    Tweak { id: "no_tailored", name: "Turn off tailored experiences", category: "Privacy & ads",
        desc: "Microsoft stops using diagnostic data to show you personalised tips and offers.", impact: "Privacy", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0)] },
    Tweak { id: "no_web_search", name: "Remove Bing web results from Start search", category: "Privacy & ads",
        desc: "Start menu search only shows local apps, files and settings. Faster and keeps your searches local.", impact: "Faster search", restart: Restart::Explorer,
        sets: &[u(r"Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 1)] },
    Tweak { id: "min_telemetry", name: "Diagnostic data: required only", category: "Privacy & ads",
        desc: "Sets diagnostic data to the minimum Windows 11 Pro allows (Required). Windows Update keeps working.", impact: "Privacy", restart: Restart::Reboot,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 1)] },
    Tweak { id: "no_activity_history", name: "Turn off activity history", category: "Privacy & ads",
        desc: "Windows stops recording and uploading the apps and files you open.", impact: "Privacy", restart: Restart::None,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", 0), m(r"SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", 0)] },
    Tweak { id: "no_widgets", name: "Turn off Widgets (news feed)", category: "Privacy & ads",
        desc: "Removes the Widgets board and its background news/weather process.", impact: "Less RAM & background activity", restart: Restart::Explorer,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0)] },
    // ---- Explorer & UI
    Tweak { id: "show_ext", name: "Show file extensions", category: "Explorer & UI",
        desc: "Shows .exe, .pdf etc. Also a security win: makes \"invoice.pdf.exe\" tricks obvious.", impact: "Usability & safety", restart: Restart::Explorer,
        sets: &[u(ADV, "HideFileExt", 0)] },
    Tweak { id: "show_hidden", name: "Show hidden files", category: "Explorer & UI",
        desc: "Shows hidden files and folders like AppData.", impact: "Usability", restart: Restart::Explorer,
        sets: &[u(ADV, "Hidden", 1)] },
    Tweak { id: "classic_menu", name: "Classic right-click menu", category: "Explorer & UI",
        desc: "Brings back the full Windows 10 right-click menu, no \"Show more options\" step.", impact: "Usability", restart: Restart::Explorer,
        sets: &[us(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32", "", "")] },
    Tweak { id: "open_this_pc", name: "Open File Explorer to This PC", category: "Explorer & UI",
        desc: "File Explorer opens on your drives instead of Home.", impact: "Usability", restart: Restart::None,
        sets: &[u(ADV, "LaunchTo", 1)] },
    Tweak { id: "taskbar_end_task", name: "Add \"End task\" to taskbar right-click", category: "Explorer & UI",
        desc: "Right-click a frozen app on the taskbar to force-close it without Task Manager.", impact: "Usability", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask", 1)] },
    Tweak { id: "menu_delay", name: "Faster menu animations", category: "Explorer & UI",
        desc: "Cascading menus open after 100 ms instead of 400 ms.", impact: "Feels snappier", restart: Restart::SignOut,
        sets: &[us(r"Control Panel\Desktop", "MenuShowDelay", "100")] },
    Tweak { id: "no_startup_delay", name: "Remove startup app delay", category: "Explorer & UI",
        desc: "Windows normally waits a few seconds after sign-in before launching startup apps. This removes the wait.", impact: "Faster sign-in", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", 0)] },
    // ---- Gaming
    Tweak { id: "game_mode", name: "Turn on Game Mode", category: "Gaming",
        desc: "Windows prioritises the game you're playing and holds back Windows Update installs and notifications.", impact: "Smoother gaming", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", 1)] },
    Tweak { id: "no_game_dvr", name: "Turn off background game recording", category: "Gaming",
        desc: "Stops Xbox Game Bar from constantly recording gameplay in the background. Game Bar itself still works.", impact: "Higher FPS on some systems", restart: Restart::None,
        sets: &[u(r"System\GameConfigStore", "GameDVR_Enabled", 0), u(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0)] },
    Tweak { id: "hags", name: "Hardware-accelerated GPU scheduling", category: "Gaming",
        desc: "Lets the GPU manage its own memory scheduling. Required for DLSS Frame Generation. Turn back off if a game misbehaves.", impact: "Lower latency on supported GPUs", restart: Restart::Reboot,
        sets: &[m(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 2)] },
    Tweak { id: "no_mouse_accel", name: "Turn off mouse acceleration", category: "Gaming",
        desc: "Disables \"Enhance pointer precision\" so mouse movement is 1:1. Preferred for aiming in shooters.", impact: "Consistent aim", restart: Restart::SignOut,
        sets: &[us(r"Control Panel\Mouse", "MouseSpeed", "0"), us(r"Control Panel\Mouse", "MouseThreshold1", "0"), us(r"Control Panel\Mouse", "MouseThreshold2", "0")] },
    Tweak { id: "no_sticky_keys", name: "Turn off the Sticky Keys shortcut", category: "Gaming",
        desc: "Pressing Shift five times no longer pops up the Sticky Keys prompt mid-game.", impact: "Fewer interruptions", restart: Restart::None,
        sets: &[us(r"Control Panel\Accessibility\StickyKeys", "Flags", "506")] },
    Tweak { id: "mm_responsiveness", name: "Multimedia scheduler: favour foreground", category: "Gaming",
        desc: "Reserves less CPU for background multimedia tasks and removes network throttling during playback. Popular gaming tweak, but the measured effect is small on modern CPUs.", impact: "Small / often unmeasurable", restart: Restart::Reboot,
        sets: &[m(MMSP, "SystemResponsiveness", 10), m(MMSP, "NetworkThrottlingIndex", 0xFFFF_FFFF)] },
    // ---- System
    Tweak { id: "storage_sense", name: "Turn on Storage Sense", category: "System",
        desc: "Windows automatically clears temp files and old Recycle Bin items when space runs low.", impact: "Keeps the drive clean", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Windows\CurrentVersion\StorageSense\Parameters\StoragePolicy", "01", 1)] },
    Tweak { id: "long_paths", name: "Allow long file paths", category: "System",
        desc: "Lifts the 260-character path limit for apps that support it (dev tools, games with deep mod folders).", impact: "Fewer path errors", restart: Restart::Reboot,
        sets: &[m(r"SYSTEM\CurrentControlSet\Control\FileSystem", "LongPathsEnabled", 1)] },
    Tweak { id: "no_autoplay", name: "Turn off AutoPlay", category: "System",
        desc: "USB drives and discs no longer open or run anything automatically when inserted.", impact: "Safety", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Windows\CurrentVersion\Explorer\AutoplayHandlers", "DisableAutoplay", 1)] },
    Tweak { id: "fast_shutdown", name: "Faster shutdown", category: "System",
        desc: "Waits 2 seconds instead of 5 for services to stop at shutdown. A service that's slow to save may lose its last state, so leave this off if you see problems.", impact: "Shutdown ~3 s faster", restart: Restart::Reboot,
        sets: &[ms(r"SYSTEM\CurrentControlSet\Control", "WaitToKillServiceTimeout", "2000")] },
    Tweak { id: "verbose_status", name: "Show details during startup and shutdown", category: "System",
        desc: "Windows shows what it's doing (\"Applying settings…\", \"Stopping services…\") instead of just \"Please wait\". Helps spot what makes boot or shutdown slow.", impact: "Troubleshooting", restart: Restart::None,
        sets: &[m(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System", "VerboseStatus", 1)] },
    Tweak { id: "bsod_details", name: "Show technical details on blue screens", category: "System",
        desc: "Blue screens show the error parameters, which makes the cause easier to look up.", impact: "Troubleshooting", restart: Restart::Reboot,
        sets: &[m(r"SYSTEM\CurrentControlSet\Control\CrashControl", "DisplayParameters", 1)] },
    // ---- AI features
    Tweak { id: "no_recall", name: "Turn off Recall snapshots", category: "AI features",
        desc: "Stops Recall saving screenshots of your activity on Copilot+ PCs. Warning: existing snapshots are deleted and that can't be undone. Windows 11 Pro 24H2 or later.", impact: "Privacy", restart: Restart::SignOut,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1)] },
    Tweak { id: "no_click_to_do", name: "Turn off Click to Do", category: "AI features",
        desc: "Removes the Click to Do AI overlay that analyses what's on screen.", impact: "Privacy", restart: Restart::SignOut,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableClickToDo", 1)] },
    Tweak { id: "no_paint_ai", name: "Turn off AI features in Paint", category: "AI features",
        desc: "Disables Cocreator, generative fill and Image Creator in Paint. Generative erase and background removal stay.", impact: "Privacy", restart: Restart::None,
        sets: &[m(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableCocreator", 1),
                m(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableGenerativeFill", 1),
                m(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint", "DisableImageCreator", 1)] },
    // ---- Privacy additions
    Tweak { id: "no_start_recs", name: "Hide recommendations in Start", category: "Privacy & ads",
        desc: "Start stops recommending apps, tips and websites.", impact: "Less clutter", restart: Restart::None,
        sets: &[u(ADV, "Start_IrisRecommendations", 0)] },
    Tweak { id: "no_app_tracking", name: "Don't track which apps you launch", category: "Privacy & ads",
        desc: "Windows stops recording app launches to personalise Start and search.", impact: "Privacy", restart: Restart::None,
        sets: &[u(ADV, "Start_TrackProgs", 0)] },
    Tweak { id: "no_feedback_prompts", name: "Never ask for feedback", category: "Privacy & ads",
        desc: "Stops the \"How likely are you to recommend Windows?\" popups.", impact: "Fewer interruptions", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0)] },
    Tweak { id: "no_inking_collection", name: "Turn off inking & typing personalization", category: "Privacy & ads",
        desc: "Windows stops collecting your typing and handwriting to build a personal dictionary.", impact: "Privacy", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\InputPersonalization", "RestrictImplicitInkCollection", 1),
                u(r"Software\Microsoft\InputPersonalization", "RestrictImplicitTextCollection", 1),
                u(r"Software\Microsoft\InputPersonalization\TrainedDataStore", "HarvestContacts", 0)] },
    Tweak { id: "no_finish_setup", name: "Stop \"Let's finish setting up\" screens", category: "Privacy & ads",
        desc: "Stops the full-screen prompts that push Microsoft 365, OneDrive and Game Pass after updates.", impact: "Fewer interruptions", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement", "ScoobeSystemSettingEnabled", 0)] },
    Tweak { id: "no_online_speech", name: "Turn off online speech recognition", category: "Privacy & ads",
        desc: "Voice isn't sent to Microsoft's cloud. Warning: cloud voice typing (Win+H) stops working.", impact: "Privacy", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Speech_OneCore\Settings\OnlineSpeechPrivacy", "HasAccepted", 0)] },
    Tweak { id: "edge_no_background", name: "Stop Edge running in the background", category: "Privacy & ads",
        desc: "Turns off Edge Startup Boost and background running, freeing RAM when Edge is closed. Edge will show \"Managed by your organization\".", impact: "Less RAM at idle", restart: Restart::None,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Edge", "StartupBoostEnabled", 0), m(r"SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled", 0)] },
    // ---- Explorer & UI additions
    Tweak { id: "taskbar_left", name: "Taskbar icons on the left", category: "Explorer & UI",
        desc: "Moves the Start button and taskbar icons to the left like Windows 10.", impact: "Preference", restart: Restart::None,
        sets: &[u(ADV, "TaskbarAl", 0)] },
    Tweak { id: "no_task_view", name: "Hide Task View button", category: "Explorer & UI",
        desc: "Removes the Task View button from the taskbar (Win+Tab still works).", impact: "Less clutter", restart: Restart::None,
        sets: &[u(ADV, "ShowTaskViewButton", 0)] },
    Tweak { id: "never_combine", name: "Never combine taskbar buttons", category: "Explorer & UI",
        desc: "Each window gets its own labelled taskbar button.", impact: "Usability", restart: Restart::Explorer,
        sets: &[u(ADV, "TaskbarGlomLevel", 2)] },
    Tweak { id: "clock_seconds", name: "Show seconds in the taskbar clock", category: "Explorer & UI",
        desc: "Adds seconds to the clock. Uses a tiny bit more power on laptops.", impact: "Preference", restart: Restart::None,
        sets: &[u(ADV, "ShowSecondsInSystemClock", 1)] },
    Tweak { id: "start_more_pins", name: "More pins in Start", category: "Explorer & UI",
        desc: "Shows more pinned apps in Start. May have no effect on the newest Start menu design.", impact: "Preference", restart: Restart::None,
        sets: &[u(ADV, "Start_Layout", 1)] },
    Tweak { id: "dark_mode", name: "Dark mode for apps and Windows", category: "Explorer & UI",
        desc: "Switches Windows and apps to the dark theme.", impact: "Preference", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme", 0),
                u(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "SystemUsesLightTheme", 0)] },
    Tweak { id: "no_gallery", name: "Remove Gallery from File Explorer", category: "Explorer & UI",
        desc: "Hides the Gallery entry in File Explorer's navigation pane.", impact: "Less clutter", restart: Restart::Explorer,
        sets: &[u(r"Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}", "System.IsPinnedToNameSpaceTree", 0)] },
    Tweak { id: "no_home", name: "Remove Home from File Explorer", category: "Explorer & UI",
        desc: "Hides Home in File Explorer's navigation pane. Pair it with \"Open File Explorer to This PC\".", impact: "Less clutter", restart: Restart::Explorer,
        sets: &[u(r"Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}", "System.IsPinnedToNameSpaceTree", 0)] },
    // ---- Gaming additions
    Tweak { id: "no_xbox_button_gamebar", name: "Controller Xbox button doesn't open Game Bar", category: "Gaming",
        desc: "Stops the Xbox button on a controller popping up Game Bar mid-game.", impact: "Fewer interruptions", restart: Restart::None,
        sets: &[u(r"Software\Microsoft\GameBar", "UseNexusForGameBarEnabled", 0)] },
    // ---- Windows Update
    Tweak { id: "wu_no_auto_restart", name: "No automatic restart while you're signed in", category: "Windows Update",
        desc: "Windows Update won't restart the PC by itself while you're signed in. Updates still install; you restart when it suits you.", impact: "No lost work", restart: Restart::None,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU", "NoAutoRebootWithLoggedOnUsers", 1)] },
    Tweak { id: "wu_no_drivers", name: "Don't install drivers through Windows Update", category: "Windows Update",
        desc: "Stops Windows Update replacing drivers you installed yourself (for example a newer GPU driver). You'll need to update drivers manually.", impact: "Driver control", restart: Restart::None,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate", "ExcludeWUDriversInQualityUpdate", 1)] },
    Tweak { id: "do_lan_only", name: "Share updates only on your local network", category: "Windows Update",
        desc: "Delivery Optimization only shares update pieces with PCs on your home network, never over the internet. Saves upload bandwidth.", impact: "Less upload", restart: Restart::None,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", 1)] },
    // ---- Security
    Tweak { id: "lsa_protection", name: "LSA protection (credential theft protection)", category: "Security",
        desc: "Runs the Windows login process as a protected process so malware can't read passwords from memory. Uses the reversible setting (not the UEFI-locked one). Rarely, old security plug-ins stop loading.", impact: "Security", restart: Restart::Reboot,
        sets: &[m(r"SYSTEM\CurrentControlSet\Control\Lsa", "RunAsPPL", 2)] },
    Tweak { id: "edge_pua", name: "Block potentially unwanted apps in Edge", category: "Security",
        desc: "Edge blocks downloads of adware, bundleware and other unwanted apps.", impact: "Security", restart: Restart::None,
        sets: &[m(r"SOFTWARE\Policies\Microsoft\Edge", "SmartScreenPuaEnabled", 1)] },
    Tweak { id: "no_wpbt", name: "Block firmware-installed software (WPBT)", category: "Security",
        desc: "Stops PC firmware from silently installing vendor software into Windows at every boot.", impact: "Security", restart: Restart::Reboot,
        sets: &[m(r"SYSTEM\CurrentControlSet\Control\Session Manager", "DisableWpbtExecution", 1)] },
];

/// Popular tweaks SysForge deliberately doesn't offer, and why.
pub const MYTHS: &[(&str, &str)] = &[
    ("Turning off Copilot with TurnOffWindowsCopilot", "Deprecated: it doesn't affect the new Copilot app on 24H2 and later. Uninstall the Copilot app instead."),
    ("Disabling Microsoft Defender or the firewall", "No measurable speed gain on modern PCs, and it removes your main protection."),
    ("Disabling UAC", "Lets any program silently get admin rights. No speed benefit."),
    ("Disabling Spectre/Meltdown mitigations", "Small gains at best on modern CPUs, and it reopens real attacks that work from a web page."),
    ("Disabling Windows Update (NoAutoUpdate)", "Leaves known security holes unpatched. Use \"No automatic restart\" instead."),
    ("Disabling memory integrity", "Costs ~5% FPS in some games but protects against kernel malware. Your call in Windows Security; SysForge won't flip it."),
    ("Disabling the paging file", "Apps crash when RAM runs out, and Windows can't save crash dumps. No speed benefit with an SSD."),
    ("Disabling SysMain / Prefetch on SSDs", "Makes app launches slower, not faster."),
    ("Timer resolution tools", "Since Windows 10 2004 the timer is per-app, and Windows 11 ignores requests from minimized apps. Global tools do nothing."),
    ("Nagle / TCPNoDelay network tweaks", "Only affects TCP; almost all games use UDP."),
    ("LargeSystemCache, IoPageLockLimit, SvcHostSplitThreshold", "Outdated or no effect on Windows 11."),
    ("\"RAM cleaners\" / standby list purging", "Windows already frees standby memory instantly when an app needs it. Only anecdotal evidence of benefit."),
    ("LSA protection with RunAsPPL = 1", "Writes a firmware (UEFI) variable that a registry change can't undo. SysForge only uses the reversible value 2."),
    ("Disabling IPv6 completely", "Microsoft doesn't support it and it breaks some Windows features. If needed, prefer IPv4 instead."),
];

// ---------------- Backups ----------------

#[derive(Serialize, Deserialize, Clone)]
struct BackupEntry {
    machine: bool,
    path: String,
    name: String,
    /// Previous value (type, raw bytes); None = value didn't exist.
    prev: Option<(u32, Vec<u8>)>,
    /// Keys this tweak created, deepest first, removed on revert if left empty.
    created: Vec<String>,
}

type Backups = HashMap<String, Vec<BackupEntry>>;
const BACKUP_FILE: &str = "tweak_backups.json";

fn root(machine: bool) -> RegKey {
    RegKey::predef(if machine { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER })
}

fn reg_type(v: u32) -> RegType {
    match v {
        0 => REG_NONE,
        1 => REG_SZ,
        2 => REG_EXPAND_SZ,
        4 => REG_DWORD,
        7 => REG_MULTI_SZ,
        11 => REG_QWORD,
        _ => REG_BINARY,
    }
}

fn missing_keys(r: &RegKey, path: &str) -> Vec<String> {
    let parts: Vec<&str> = path.split('\\').collect();
    let mut missing = Vec::new();
    for i in 1..=parts.len() {
        let p = parts[..i].join("\\");
        if r.open_subkey(&p).is_err() {
            missing.push(p);
        }
    }
    missing.reverse();
    missing
}

pub fn is_applied(t: &Tweak) -> bool {
    t.sets.iter().all(|s| {
        let Ok(k) = root(s.hive == Hive::Machine).open_subkey(s.path) else { return false };
        match s.val {
            Val::Dword(d) => k.get_value::<u32, _>(s.name).map(|v| v == d).unwrap_or(false),
            Val::Sz(x) => k.get_value::<String, _>(s.name).map(|v| v == x).unwrap_or(false),
        }
    })
}

fn apply(t: &Tweak) -> Result<(), String> {
    let mut backups: Backups = util::load_json(BACKUP_FILE);
    if !backups.contains_key(t.id) {
        let entries = t
            .sets
            .iter()
            .map(|s| {
                let machine = s.hive == Hive::Machine;
                let r = root(machine);
                let prev = r
                    .open_subkey(s.path)
                    .ok()
                    .and_then(|k| k.get_raw_value(s.name).ok())
                    .map(|v| (v.vtype as u32, v.bytes));
                BackupEntry { machine, path: s.path.into(), name: s.name.into(), prev, created: missing_keys(&r, s.path) }
            })
            .collect();
        backups.insert(t.id.into(), entries);
        util::save_json(BACKUP_FILE, &backups)?;
    }
    for s in t.sets {
        let (k, _) = root(s.hive == Hive::Machine)
            .create_subkey(s.path)
            .map_err(|e| format!("{}: {e}", s.path))?;
        let res = match s.val {
            Val::Dword(d) => k.set_value(s.name, &d),
            Val::Sz(x) => k.set_value(s.name, &x.to_string()),
        };
        res.map_err(|e| format!("{}\\{}: {e}", s.path, s.name))?;
    }
    Ok(())
}

fn revert(t: &Tweak) -> Result<(), String> {
    let mut backups: Backups = util::load_json(BACKUP_FILE);
    let Some(entries) = backups.get(t.id).cloned() else {
        return Err("No backup found for this tweak (it was set outside SysForge).".into());
    };
    for e in entries.iter().rev() {
        let r = root(e.machine);
        match &e.prev {
            Some((vtype, bytes)) => {
                let (k, _) = r.create_subkey(&e.path).map_err(|x| x.to_string())?;
                k.set_raw_value(&e.name, &RegValue { bytes: bytes.clone(), vtype: reg_type(*vtype) })
                    .map_err(|x| x.to_string())?;
            }
            None => {
                if let Ok(k) = r.open_subkey_with_flags(&e.path, KEY_ALL_ACCESS) {
                    match k.delete_value(&e.name) {
                        Ok(()) => {}
                        Err(x) if x.kind() == std::io::ErrorKind::NotFound => {}
                        Err(x) => return Err(x.to_string()),
                    }
                }
            }
        }
        for key in &e.created {
            let empty = r
                .open_subkey(key)
                .map(|k| k.enum_keys().next().is_none() && k.enum_values().next().is_none())
                .unwrap_or(false);
            if !empty || r.delete_subkey(key).is_err() {
                break;
            }
        }
    }
    backups.remove(t.id);
    util::save_json(BACKUP_FILE, &backups)
}

pub fn catalog_for_ai() -> String {
    let mut lines = vec!["Tweaks available in SysForge (id | name | currently applied | needs admin | impact | description):".to_string()];
    for t in TWEAKS {
        lines.push(format!(
            "- {} | {} | {} | {} | {} | {}",
            t.id,
            t.name,
            if is_applied(t) { "applied" } else { "not applied" },
            if t.needs_admin() { "admin" } else { "no admin" },
            t.impact,
            t.desc
        ));
    }
    lines.join("\n")
}

// ---------------- Tweaks page ----------------

pub struct TweaksPage {
    status: HashMap<&'static str, bool>,
    message: Option<(bool, String)>,
    pending: BTreeSet<Restart>,
    loaded: bool,
}

impl Default for TweaksPage {
    fn default() -> Self {
        Self { status: HashMap::new(), message: None, pending: BTreeSet::new(), loaded: false }
    }
}

impl TweaksPage {
    pub fn refresh(&mut self) {
        self.status = TWEAKS.iter().map(|t| (t.id, is_applied(t))).collect();
    }

    /// Applies a tweak by id (used by the assistant's "Apply" buttons).
    pub fn apply_by_id(&mut self, id: &str, elevated: bool) -> Result<String, String> {
        let t = TWEAKS.iter().find(|t| t.id == id).ok_or_else(|| format!("Unknown tweak {id}"))?;
        if t.needs_admin() && !elevated {
            return Err(format!("\"{}\" needs admin. Restart SysForge as admin first.", t.name));
        }
        apply(t)?;
        if t.restart != Restart::None {
            self.pending.insert(t.restart);
        }
        self.refresh();
        Ok(format!("Applied: {}", t.name))
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, elevated: bool, maint: &mut MaintenancePage) {
        if !self.loaded {
            self.loaded = true;
            self.refresh();
        }
        ui.heading("Tweaks");
        ui.label("Every tweak saves the original value first, so Revert puts things back exactly as they were. Create a restore point before applying a batch.");
        ui.horizontal(|ui| {
            if ui.add_enabled(elevated && !maint.is_busy(), egui::Button::new("🛟 Create restore point")).clicked() {
                maint.run_task(ui.ctx(), &TASKS[0], elevated);
            }
            if !elevated {
                ui.colored_label(Color32::from_rgb(230, 180, 80), "Tweaks marked (admin) and restore points need admin.");
            }
        });
        if !self.pending.is_empty() {
            ui.horizontal(|ui| {
                let names: Vec<&str> = self.pending.iter().map(|r| r.label()).collect();
                ui.colored_label(Color32::from_rgb(120, 180, 240), format!("To finish applying: {}", names.join(" / ")));
                if self.pending.contains(&Restart::Explorer) && ui.small_button("Restart Explorer now").clicked() {
                    maint.restart_explorer(ui.ctx(), elevated);
                    self.pending.remove(&Restart::Explorer);
                }
            });
        }
        if let Some((ok, m)) = &self.message {
            let c = if *ok { Color32::from_rgb(120, 200, 120) } else { Color32::from_rgb(230, 120, 100) };
            ui.colored_label(c, m);
        }
        ui.separator();

        let mut action: Option<(&'static Tweak, bool)> = None;
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            for cat in CATEGORIES {
                ui.label(RichText::new(*cat).strong().size(16.0));
                egui::Grid::new(format!("tw_{cat}")).num_columns(4).striped(true).spacing([12.0, 6.0]).show(ui, |ui| {
                    for t in TWEAKS.iter().filter(|t| t.category == *cat) {
                        let applied = self.status.get(t.id).copied().unwrap_or(false);
                        let locked = t.needs_admin() && !elevated;
                        let (txt, col) = if applied { ("● On", Color32::from_rgb(90, 210, 120)) } else { ("○ Off", Color32::GRAY) };
                        ui.colored_label(col, txt);
                        let name = if t.needs_admin() { format!("{} (admin)", t.name) } else { t.name.to_string() };
                        ui.label(name).on_hover_text(t.desc);
                        ui.weak(t.impact);
                        ui.horizontal(|ui| {
                            if ui.add_enabled(!applied && !locked, egui::Button::new("Apply")).clicked() {
                                action = Some((t, true));
                            }
                            if ui.add_enabled(applied && !locked, egui::Button::new("Revert")).clicked() {
                                action = Some((t, false));
                            }
                        });
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
            }
            ui.weak("Hover over a tweak's name for details.");
            ui.add_space(6.0);
            ui.collapsing("Popular tweaks SysForge leaves out, and why", |ui| {
                for (what, why) in MYTHS {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(*what).strong());
                        ui.label(*why);
                    });
                }
            });
        });

        if let Some((t, on)) = action {
            let res = if on { apply(t) } else { revert(t) };
            self.message = Some(match res {
                Ok(()) => {
                    if t.restart != Restart::None {
                        self.pending.insert(t.restart);
                    }
                    (true, format!("{}: {}", if on { "Applied" } else { "Reverted" }, t.name))
                }
                Err(e) => (false, e),
            });
            self.refresh();
        }
    }
}

// ---------------- Maintenance commands ----------------

pub struct Task {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub admin: bool,
    pub cmd: &'static str,
}

pub const TASKS: &[Task] = &[
    Task { id: "restore_point", name: "Create a restore point", admin: true,
        desc: "Snapshot of system settings you can roll back to from Windows Recovery. Windows allows one every 24 hours; System Protection must be on for drive C:.",
        cmd: "powershell -NoProfile -Command \"Checkpoint-Computer -Description 'SysForge' -RestorePointType 'MODIFY_SETTINGS'; if ($?) { 'Restore point created.' }\"" },
    Task { id: "sfc", name: "Repair system files (SFC)", admin: true,
        desc: "Checks every protected Windows file and replaces corrupted ones. Takes 5-15 minutes.", cmd: "sfc /scannow" },
    Task { id: "dism_restore", name: "Repair Windows image (DISM)", admin: true,
        desc: "Repairs the component store SFC uses, downloading clean copies from Windows Update. Run this first if SFC can't fix something. Takes 10-30 minutes.",
        cmd: "DISM /Online /Cleanup-Image /RestoreHealth" },
    Task { id: "dism_cleanup", name: "Clean up old Windows components", admin: true,
        desc: "Removes superseded update files from WinSxS. Often frees several GB.", cmd: "DISM /Online /Cleanup-Image /StartComponentCleanup" },
    Task { id: "optimize_c", name: "Optimize drive C: (TRIM / defrag)", admin: true,
        desc: "Sends TRIM on SSDs or defragments hard drives, whichever fits the drive.", cmd: "defrag C: /O /U" },
    Task { id: "chkdsk", name: "Scan drive C: for errors", admin: true,
        desc: "Online, read-only file system check. Doesn't need a restart unless it finds problems.", cmd: "chkdsk C: /scan" },
    Task { id: "flush_dns", name: "Flush DNS cache", admin: false,
        desc: "Fixes websites not loading after DNS or network changes.", cmd: "ipconfig /flushdns" },
    Task { id: "net_reset", name: "Reset network stack", admin: true,
        desc: "Resets Winsock and TCP/IP settings. Fixes stubborn connection problems. Requires a restart, and custom IP/DNS settings will need re-entering.",
        cmd: "netsh winsock reset && netsh int ip reset" },
    Task { id: "icon_cache", name: "Refresh icon cache", admin: false,
        desc: "Fixes blank or wrong icons.", cmd: "ie4uinit.exe -show && echo Icon cache refreshed." },
];

#[derive(Default)]
struct MaintShared {
    running: Option<String>,
    log: String,
}

#[derive(Default)]
pub struct MaintenancePage {
    shared: Arc<Mutex<MaintShared>>,
    confirm: Option<usize>,
}

impl MaintenancePage {
    pub fn is_busy(&self) -> bool {
        self.shared.lock().unwrap().running.is_some()
    }

    fn run_cmd(&self, ctx: &egui::Context, title: String, cmd: String) {
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        {
            let mut s = shared.lock().unwrap();
            s.running = Some(title.clone());
            s.log.push_str(&format!("\n▶ {title}\n"));
        }
        std::thread::spawn(move || {
            let mut pending = String::new();
            let ok = util::run_streaming(&cmd, |text| {
                pending.push_str(text);
                // Keep progress lines tidy: only flush completed lines.
                if let Some(pos) = pending.rfind('\n') {
                    let done: String = pending.drain(..=pos).collect();
                    let tidy = util::tidy_console_text(&done);
                    let mut s = shared.lock().unwrap();
                    for line in tidy.lines().filter(|l| !l.trim().is_empty()) {
                        s.log.push_str(line.trim_end());
                        s.log.push('\n');
                    }
                    ctx.request_repaint();
                }
            });
            let mut s = shared.lock().unwrap();
            let rest = util::tidy_console_text(&pending);
            if !rest.trim().is_empty() {
                s.log.push_str(rest.trim());
                s.log.push('\n');
            }
            s.log.push_str(if ok { "✔ Done\n" } else { "✖ Finished with errors\n" });
            s.running = None;
            ctx.request_repaint();
        });
    }

    pub fn run_task(&self, ctx: &egui::Context, task: &Task, elevated: bool) {
        if task.admin && !elevated {
            self.shared.lock().unwrap().log.push_str(&format!("\n{} needs admin. Restart SysForge as admin.\n", task.name));
            return;
        }
        self.run_cmd(ctx, task.name.to_string(), task.cmd.to_string());
    }

    pub fn restart_explorer(&self, ctx: &egui::Context, elevated: bool) {
        // When elevated, relaunch Explorer with normal rights so the desktop never runs as admin.
        let start = if elevated { "runas /trustlevel:0x20000 explorer.exe" } else { "start \"\" explorer.exe" };
        self.run_cmd(ctx, "Restart Explorer".into(), format!("taskkill /f /im explorer.exe && timeout /t 1 /nobreak >nul && {start}"));
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, elevated: bool) {
        ui.heading("Maintenance");
        ui.label("Built-in Windows repair and optimization commands, with their output shown below.");
        if !elevated {
            ui.colored_label(Color32::from_rgb(230, 180, 80), "Most of these need admin. Use \"Restart as admin\" at the top.");
        }
        ui.separator();
        let busy = self.is_busy();
        egui::Grid::new("maint").num_columns(3).striped(true).spacing([12.0, 6.0]).show(ui, |ui| {
            for (i, t) in TASKS.iter().enumerate() {
                let enabled = !busy && (!t.admin || elevated);
                if ui.add_enabled(enabled, egui::Button::new("Run")).clicked() {
                    if t.id == "net_reset" {
                        self.confirm = Some(i);
                    } else {
                        self.run_task(ui.ctx(), t, elevated);
                    }
                }
                let name = if t.admin { format!("{} (admin)", t.name) } else { t.name.to_string() };
                ui.label(RichText::new(name).strong());
                ui.weak(t.desc);
                ui.end_row();
            }
            if ui.add_enabled(!busy, egui::Button::new("Run")).clicked() {
                self.restart_explorer(ui.ctx(), elevated);
            }
            ui.label(RichText::new("Restart Explorer").strong());
            ui.weak("Restarts the taskbar and desktop so Explorer tweaks take effect.");
            ui.end_row();
        });
        ui.separator();
        let (running, mut log) = {
            let s = self.shared.lock().unwrap();
            (s.running.clone(), s.log.clone())
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new("Output").strong());
            if let Some(r) = &running {
                ui.spinner();
                ui.label(format!("Running: {r}"));
            }
            if running.is_none() && ui.small_button("Clear").clicked() {
                self.shared.lock().unwrap().log.clear();
            }
        });
        egui::ScrollArea::vertical().auto_shrink([false; 2]).stick_to_bottom(true).show(ui, |ui| {
            ui.add(egui::TextEdit::multiline(&mut log).font(egui::TextStyle::Monospace).desired_width(f32::INFINITY).interactive(false));
        });

        if let Some(i) = self.confirm {
            let mut open = true;
            egui::Window::new("Reset network stack?")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .open(&mut open)
                .show(ui.ctx(), |ui| {
                    ui.label("This resets Winsock and TCP/IP. You'll need to restart, and any custom IP or DNS settings must be entered again.");
                    ui.horizontal(|ui| {
                        if ui.button("Reset").clicked() {
                            self.run_task(ui.ctx(), &TASKS[i], elevated);
                            self.confirm = None;
                        }
                        if ui.button("Cancel").clicked() {
                            self.confirm = None;
                        }
                    });
                });
            if !open {
                self.confirm = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_SETS: &[RegSet] = &[
        u(r"Software\SysForgeTest\Deep\Key", "Num", 7),
        us(r"Software\SysForgeTest\Deep\Key", "Text", "hello"),
    ];
    const TEST_TWEAK: Tweak = Tweak { id: "__test", name: "test", category: "System", desc: "", impact: "", restart: Restart::None, sets: TEST_SETS };

    #[test]
    fn apply_and_revert_round_trip() {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(r"Software\SysForgeTest");
        assert!(!is_applied(&TEST_TWEAK));
        apply(&TEST_TWEAK).unwrap();
        assert!(is_applied(&TEST_TWEAK));
        revert(&TEST_TWEAK).unwrap();
        assert!(!is_applied(&TEST_TWEAK));
        // Keys the tweak created are removed again.
        assert!(hkcu.open_subkey(r"Software\SysForgeTest").is_err());

        // Existing values are restored exactly.
        let (k, _) = hkcu.create_subkey(r"Software\SysForgeTest\Deep\Key").unwrap();
        k.set_value("Num", &3u32).unwrap();
        apply(&TEST_TWEAK).unwrap();
        revert(&TEST_TWEAK).unwrap();
        assert_eq!(k.get_value::<u32, _>("Num").unwrap(), 3);
        assert!(k.get_value::<String, _>("Text").is_err());
        hkcu.delete_subkey_all(r"Software\SysForgeTest").unwrap();
    }

    #[test]
    fn tweak_ids_unique() {
        let mut ids: Vec<_> = TWEAKS.iter().map(|t| t.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), TWEAKS.len());
    }
}
