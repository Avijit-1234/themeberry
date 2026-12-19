use crate::config::AppConfig;
use crate::theme::{self, ConsoleSnapshot, SyncReport};
use eframe::egui;
use std::path::PathBuf;

#[derive(PartialEq, Default)]
enum Tab {
    #[default]
    Sync,
    Inspector,
    Settings,
}

enum SyncState {
    Idle,
    Exported { report: SyncReport, copied: bool },
    Imported { report: SyncReport },
    Error(String),
}

pub struct ThemeberryApp {
    active_tab: Tab,
    dark_mode: bool,
    auto_backup_before_import: bool,
    selected_file: Option<PathBuf>,
    sync_state: SyncState,
    snapshot: ConsoleSnapshot,
}

impl ThemeberryApp {
    pub fn from_config(cfg: AppConfig) -> Self {
        Self {
            active_tab: Tab::Sync,
            dark_mode: cfg.dark_mode,
            auto_backup_before_import: cfg.auto_backup_before_import,
            selected_file: cfg.last_theme_file,
            sync_state: SyncState::Idle,
            snapshot: theme::inspect_console_theme(),
        }
    }

    fn save_config(&self) {
        AppConfig {
            dark_mode: self.dark_mode,
            auto_backup_before_import: self.auto_backup_before_import,
            last_theme_file: self.selected_file.clone(),
        }
        .save();
    }

    fn refresh_snapshot(&mut self) {
        self.snapshot = theme::inspect_console_theme();
    }

    fn set_theme_file(&mut self, path: PathBuf) {
        let is_tberry = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case(theme::THEME_EXT));

        if is_tberry && path.is_file() {
            self.selected_file = Some(path);
            self.sync_state = SyncState::Idle;
            self.save_config();
        } else {
            self.sync_state = SyncState::Error(format!(
                "Please select or drop a valid .{} file.",
                theme::THEME_EXT
            ));
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(path) = dropped.first().and_then(|f| f.path.clone()) {
            self.set_theme_file(path);
        }
    }

    fn ui_sync(&mut self, ui: &mut egui::Ui) {
        ui.heading("PowerShell Theme Sync");
        ui.label("Export your PowerShell theme to a single .tberry file, or drop one below to apply it.");
        ui.add_space(8.0);

        let is_hovering = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        let file_ready = self.selected_file.as_ref().is_some_and(|p| p.is_file());

        ui.group(|ui| {
            let width = ui.available_width();
            ui.allocate_ui_with_layout(
                egui::vec2(width, 64.0),
                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                |ui| {
                    let msg = if is_hovering {
                        egui::RichText::new("Release to load .tberry file")
                            .strong()
                            .color(egui::Color32::from_rgb(0, 150, 70))
                    } else if let Some(path) = &self.selected_file {
                        let name = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("theme.tberry");
                        egui::RichText::new(format!("Loaded: {name}"))
                            .strong()
                            .color(egui::Color32::from_rgb(0, 150, 70))
                    } else {
                        egui::RichText::new("Drag & Drop a .tberry file here (or click Export Theme)")
                    };
                    ui.label(msg);
                },
            );
        });

        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("File:").strong());
            let file_text = self
                .selected_file
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "None selected".to_string());
            ui.label(egui::RichText::new(file_text).monospace());
        });

        ui.horizontal(|ui| {
            if ui.button("Browse .tberry").clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Themeberry File", &[theme::THEME_EXT])
                    .pick_file()
                {
                    self.set_theme_file(path);
                }
            }
            if ui
                .add_enabled(file_ready, egui::Button::new("Clear"))
                .clicked()
            {
                self.selected_file = None;
                self.sync_state = SyncState::Idle;
                self.save_config();
            }
        });

        ui.add_space(12.0);

        ui.horizontal(|ui| {
            let spacing = ui.spacing().item_spacing.x;
            let btn_w = ((ui.available_width() - spacing) / 2.0).max(120.0);

            let export_btn =
                egui::Button::new(egui::RichText::new("EXPORT THEME").strong().size(14.0))
                    .min_size(egui::vec2(btn_w, 36.0));
            if ui.add(export_btn).clicked() {
                if let Some(dest) = rfd::FileDialog::new()
                    .add_filter("Themeberry File", &[theme::THEME_EXT])
                    .set_file_name(format!("powershell-theme.{}", theme::THEME_EXT))
                    .save_file()
                {
                    match theme::export_theme_file(&dest) {
                        Ok(report) => {
                            self.selected_file = Some(report.file_path.clone());
                            self.save_config();
                            self.sync_state = SyncState::Exported {
                                report,
                                copied: false,
                            };
                            self.refresh_snapshot();
                        }
                        Err(err) => self.sync_state = SyncState::Error(err),
                    }
                }
            }

            let import_btn =
                egui::Button::new(egui::RichText::new("IMPORT THEME").strong().size(14.0))
                    .min_size(egui::vec2(btn_w, 36.0));
            if ui.add_enabled(file_ready, import_btn).clicked() {
                if let Some(src) = self.selected_file.clone() {
                    match theme::import_theme_file(&src, self.auto_backup_before_import) {
                        Ok(report) => {
                            self.sync_state = SyncState::Imported { report };
                            self.refresh_snapshot();
                        }
                        Err(err) => self.sync_state = SyncState::Error(err),
                    }
                }
            }
        });

        ui.add_space(10.0);

        match &mut self.sync_state {
            SyncState::Idle => {}
            SyncState::Exported { report, copied } => {
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(format!(
                            "Theme exported to single file ({} shortcut(s) packed)",
                            report.shortcuts_count
                        ))
                        .color(egui::Color32::from_rgb(0, 150, 70))
                        .strong(),
                    );
                    ui.label(
                        egui::RichText::new(report.file_path.display().to_string()).monospace(),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let copy_label = if *copied { "Copied!" } else { "Copy File Path" };
                        if ui.button(copy_label).clicked() {
                            ui.ctx()
                                .copy_text(report.file_path.display().to_string());
                            *copied = true;
                        }
                        if ui.button("Open Folder").clicked() {
                            if let Some(parent) = report.file_path.parent() {
                                theme::open_folder(parent);
                            }
                        }
                    });
                });
            }
            SyncState::Imported { report } => {
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(
                            "Theme imported — restart PowerShell to see changes.",
                        )
                        .color(egui::Color32::from_rgb(0, 150, 70))
                        .strong(),
                    );
                    if let Some(undo) = &report.undo_path {
                        ui.label(
                            egui::RichText::new(format!(
                                "Previous theme saved to: {}",
                                undo.display()
                            ))
                            .small()
                            .monospace(),
                        );
                    }
                });
            }
            SyncState::Error(err) => {
                ui.group(|ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new("Operation Failed")
                            .color(egui::Color32::from_rgb(200, 40, 40))
                            .strong(),
                    );
                    egui::ScrollArea::vertical()
                        .max_height(80.0)
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(err.as_str()).monospace());
                        });
                });
            }
        }
    }

    fn ui_inspector(&mut self, ui: &mut egui::Ui) {
        ui.heading("Active Console Inspector");
        ui.label("Live snapshot of HKCU\\Console and Start Menu PowerShell shortcuts.");
        ui.add_space(8.0);

        ui.group(|ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("HKCU\\Console:").strong());
                if self.snapshot.key_present {
                    ui.label(
                        egui::RichText::new("Present")
                            .color(egui::Color32::from_rgb(0, 150, 70))
                            .strong(),
                    );
                } else {
                    ui.label(
                        egui::RichText::new("Not Found")
                            .color(egui::Color32::from_rgb(200, 110, 0))
                            .strong(),
                    );
                }
            });

            let font_line = if self.snapshot.font_height > 0 {
                format!("{} ({}px)", self.snapshot.face_name, self.snapshot.font_height)
            } else {
                self.snapshot.face_name.clone()
            };
            ui.label(egui::RichText::new(format!("Font: {font_line}")).monospace());

            if let Some(colors) = self.snapshot.screen_colors {
                ui.label(
                    egui::RichText::new(format!("ScreenColors: 0x{colors:02X}")).monospace(),
                );
            }
            if let Some(alpha) = self.snapshot.window_alpha {
                let pct = ((alpha as f32 / 255.0) * 100.0).round() as u32;
                ui.label(
                    egui::RichText::new(format!("Window Opacity: {pct}% ({alpha}/255)"))
                        .monospace(),
                );
            }

            ui.label(
                egui::RichText::new(format!(
                    "PowerShell Subkeys: {}",
                    self.snapshot.powershell_subkeys
                ))
                .monospace(),
            );
            ui.label(
                egui::RichText::new(format!(
                    "Start Menu .lnk Shortcuts: {}",
                    self.snapshot.start_menu_shortcuts
                ))
                .monospace(),
            );
        });

        ui.add_space(10.0);

        if ui.button("Refresh Snapshot").clicked() {
            self.refresh_snapshot();
        }
    }

    fn ui_settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.add_space(12.0);

        if ui.checkbox(&mut self.dark_mode, "Dark Mode").changed() {
            if self.dark_mode {
                ui.ctx().set_visuals(egui::Visuals::dark());
            } else {
                ui.ctx().set_visuals(egui::Visuals::light());
            }
            self.save_config();
        }

        ui.add_space(6.0);
        if ui
            .checkbox(
                &mut self.auto_backup_before_import,
                "Auto-save undo snapshot (last_undo.tberry) before importing",
            )
            .changed()
        {
            self.save_config();
        }

        ui.add_space(12.0);
        ui.label(
            egui::RichText::new(format!(
                "Config file: {}",
                AppConfig::config_path().display()
            ))
            .small()
            .monospace(),
        );
        ui.label(
            egui::RichText::new(format!(
                "Undo snapshot: {}",
                theme::undo_file_path().display()
            ))
            .small()
            .monospace(),
        );
    }
}

impl eframe::App for ThemeberryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_dropped_files(ctx);

        egui::TopBottomPanel::top("top_nav").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("Themeberry");
                ui.separator();
                ui.selectable_value(&mut self.active_tab, Tab::Sync, "Sync");
                ui.selectable_value(&mut self.active_tab, Tab::Inspector, "Inspector");
                ui.selectable_value(&mut self.active_tab, Tab::Settings, "Settings");
            });
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let file_ready = self.selected_file.as_ref().is_some_and(|p| p.is_file());
                let (text, color) = if !self.snapshot.key_present {
                    (
                        "HKCU\\Console not found",
                        egui::Color32::from_rgb(200, 110, 0),
                    )
                } else if file_ready {
                    (
                        "Ready • Theme file loaded",
                        egui::Color32::from_rgb(0, 150, 70),
                    )
                } else {
                    (
                        "Ready • Export or drop a .tberry file",
                        egui::Color32::from_rgb(0, 150, 70),
                    )
                };
                ui.label(egui::RichText::new(text).color(color).strong());
            });
            ui.add_space(2.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(6.0);
            match self.active_tab {
                Tab::Sync => self.ui_sync(ui),
                Tab::Inspector => self.ui_inspector(ui),
                Tab::Settings => self.ui_settings(ui),
            }
        });
    }
}
