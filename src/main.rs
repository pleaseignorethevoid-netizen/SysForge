#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod assistant;
mod boost;
mod cleaner;
mod disk;
mod jarvis;
mod startup;
mod tweaks;
mod util;
mod win;

use eframe::egui::{self, Color32, RichText};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Jarvis,
    Cleaner,
    Disk,
    Startup,
    Boost,
    Tweaks,
    Maintenance,
    Assistant,
}

const PAGES: &[(Page, &str)] = &[
    (Page::Jarvis, "🤖  Jarvis"),
    (Page::Cleaner, "🧹  Junk Cleaner"),
    (Page::Disk, "💽  Disk Usage"),
    (Page::Startup, "⏻  Startup"),
    (Page::Boost, "🚀  Game Boost"),
    (Page::Tweaks, "🛠  Tweaks"),
    (Page::Maintenance, "🩺  Maintenance"),
    (Page::Assistant, "☁  Claude (optional)"),
];

/// Compact PC state for Jarvis (small models need short, focused context).
fn jarvis_snapshot(app: &App) -> String {
    let (total, avail, load) = win::memory();
    let up = win::uptime_secs();
    let enabled: Vec<String> = startup::list().into_iter().filter(|i| i.enabled).map(|i| i.name).collect();
    let not_applied: Vec<String> = tweaks::TWEAKS
        .iter()
        .filter(|t| !tweaks::is_applied(t))
        .map(|t| format!("{}: {}", t.id, t.name))
        .collect();
    let tasks: Vec<String> = tweaks::TASKS.iter().map(|t| format!("{}: {}", t.id, t.name)).collect();
    format!(
        "PC STATUS\n{}\nRAM: {} of {} in use ({load}%). Uptime: {}h {}m. Admin: {}. Game Boost on: {}.\n{}\nStartup apps enabled ({}): {}\n\nTWEAK IDS (not yet applied)\n{}\n\nTASK IDS\n{}",
        system_info(),
        util::format_bytes(total - avail),
        util::format_bytes(total),
        up / 3600,
        (up % 3600) / 60,
        app.elevated,
        app.boost.is_active(),
        cleaner::summary_for_ai(&app.cleaner),
        enabled.len(),
        enabled.join(", "),
        not_applied.join("\n"),
        tasks.join("\n"),
    )
}

struct App {
    page: Page,
    elevated: bool,
    elevate_error: Option<String>,
    cleaner: cleaner::CleanerPage,
    disk: disk::DiskPage,
    startup: startup::StartupPage,
    boost: boost::BoostPage,
    tweaks: tweaks::TweaksPage,
    maint: tweaks::MaintenancePage,
    assistant: assistant::AssistantPage,
    jarvis: jarvis::JarvisPage,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        cc.egui_ctx.style_mut(|s| {
            s.spacing.item_spacing = egui::vec2(8.0, 6.0);
            s.spacing.button_padding = egui::vec2(10.0, 4.0);
        });
        Self {
            page: Page::Jarvis,
            elevated: util::is_elevated(),
            elevate_error: None,
            cleaner: Default::default(),
            disk: Default::default(),
            startup: Default::default(),
            boost: Default::default(),
            tweaks: Default::default(),
            maint: Default::default(),
            assistant: Default::default(),
            jarvis: Default::default(),
        }
    }
}

fn system_info() -> String {
    use winreg::{enums::*, RegKey};
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let cpu: String = hklm
        .open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0")
        .and_then(|k| k.get_value("ProcessorNameString"))
        .unwrap_or_default();
    let nt = hklm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
    let (edition, version, build) = match nt {
        Ok(k) => (
            k.get_value::<String, _>("EditionID").unwrap_or_default(),
            k.get_value::<String, _>("DisplayVersion").unwrap_or_default(),
            k.get_value::<String, _>("CurrentBuild").unwrap_or_default(),
        ),
        Err(_) => Default::default(),
    };
    let os = if build.parse::<u32>().unwrap_or(0) >= 22000 { "Windows 11" } else { "Windows 10" };
    format!("OS: {os} {edition} {version} (build {build})\nCPU: {}", cpu.trim())
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("SysForge").size(20.0).strong());
                ui.weak(concat!("v", env!("CARGO_PKG_VERSION")));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.elevated {
                        ui.colored_label(Color32::from_rgb(90, 210, 120), "🛡 Running as admin");
                    } else {
                        if ui.button("🛡 Restart as admin").clicked() {
                            if let Err(e) = util::relaunch_as_admin() {
                                self.elevate_error = Some(e);
                            }
                        }
                        ui.colored_label(Color32::from_rgb(230, 180, 80), "Standard mode");
                    }
                    if self.boost.is_active() {
                        ui.colored_label(Color32::from_rgb(90, 210, 120), "🚀 Boost on");
                    }
                    if let Some(e) = &self.elevate_error {
                        ui.colored_label(Color32::from_rgb(230, 120, 100), e);
                    }
                });
            });
            ui.add_space(4.0);
        });

        egui::SidePanel::left("nav").resizable(false).exact_width(190.0).show(ctx, |ui| {
            ui.add_space(8.0);
            for (page, label) in PAGES {
                let selected = self.page == *page;
                let btn = egui::Button::new(RichText::new(*label).size(15.0))
                    .selected(selected)
                    .min_size(egui::vec2(ui.available_width(), 34.0));
                if ui.add(btn).clicked() {
                    self.page = *page;
                }
            }
        });

        if self.page == Page::Jarvis {
            let snap = jarvis_snapshot(self);
            let mut action = None;
            egui::CentralPanel::default().show(ctx, |ui| {
                action = self.jarvis.ui(ui, move || snap);
            });
            match action {
                Some(jarvis::Action::ApplyTweak(id)) => {
                    let r = self.tweaks.apply_by_id(id, self.elevated);
                    match r {
                        Ok(m) => self.jarvis.set_action_result(true, m),
                        Err(e) => self.jarvis.set_action_result(false, e),
                    }
                }
                Some(jarvis::Action::RunTask(id)) => {
                    if let Some(t) = tweaks::TASKS.iter().find(|t| t.id == id) {
                        self.maint.run_task(ctx, t, self.elevated);
                        self.page = Page::Maintenance;
                    }
                }
                Some(jarvis::Action::OpenPage(id)) => {
                    self.page = match id {
                        "cleaner" => Page::Cleaner,
                        "disk" => Page::Disk,
                        "startup" => Page::Startup,
                        "boost" => Page::Boost,
                        "tweaks" => Page::Tweaks,
                        _ => Page::Maintenance,
                    };
                }
                None => {}
            }
            return;
        }
        egui::CentralPanel::default().show(ctx, |ui| match self.page {
            Page::Jarvis => {}
            Page::Cleaner => self.cleaner.ui(ui, self.elevated),
            Page::Disk => self.disk.ui(ui),
            Page::Startup => self.startup.ui(ui, self.elevated),
            Page::Boost => self.boost.ui(ui),
            Page::Tweaks => self.tweaks.ui(ui, self.elevated, &mut self.maint),
            Page::Maintenance => self.maint.ui(ui, self.elevated),
            Page::Assistant => {
                let elevated = self.elevated;
                let boost_on = self.boost.is_active();
                let cleaner = &self.cleaner;
                let snapshot = || {
                    [
                        system_info(),
                        format!("SysForge running as admin: {elevated}. Game Boost active: {boost_on}."),
                        cleaner::summary_for_ai(cleaner),
                        startup::summary_for_ai(),
                        tweaks::catalog_for_ai(),
                    ]
                    .join("\n\n")
                };
                if let Some(id) = self.assistant.ui(ui, snapshot) {
                    match self.tweaks.apply_by_id(id, self.elevated) {
                        Ok(m) => self.assistant.set_status(true, m),
                        Err(e) => self.assistant.set_status(false, e),
                    }
                }
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("SysForge")
            .with_inner_size([1150.0, 740.0])
            .with_min_inner_size([860.0, 520.0]),
        ..Default::default()
    };
    eframe::run_native("SysForge", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
