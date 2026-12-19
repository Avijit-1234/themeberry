mod chrome;
mod style;
mod views;
mod widgets;

pub use style::apply_theme;

use crate::config::AppConfig;
use crate::theme::{self, ConsoleSnapshot, SyncReport};
use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Margin, Pos2, Rect, Stroke, StrokeKind};
use std::path::PathBuf;

#[derive(PartialEq, Clone, Copy, Default)]
pub(super) enum Tab {
    #[default]
    Sync,
    Inspector,
    Settings,
}

pub(super) enum SyncState {
    Idle,
    Exported { report: SyncReport, copied: bool },
    Imported { report: SyncReport },
    Error(String),
}

pub struct ThemeberryApp {
    pub(super) active_tab: Tab,
    pub(super) dark_mode: bool,
    pub(super) create_backup_on_import: bool,
    pub(super) selected_file: Option<PathBuf>,
    pub(super) sync_state: SyncState,
    pub(super) snapshot: ConsoleSnapshot,
}

impl ThemeberryApp {
    pub fn from_config(cfg: AppConfig) -> Self {
        Self {
            active_tab: Tab::Sync,
            dark_mode: cfg.dark_mode,
            create_backup_on_import: cfg.create_backup_on_import,
            selected_file: None,
            sync_state: SyncState::Idle,
            snapshot: theme::inspect_console_theme(),
        }
    }

    pub(super) fn save_config(&self) {
        AppConfig {
            dark_mode: self.dark_mode,
            create_backup_on_import: self.create_backup_on_import,
        }
        .save();
    }

    pub(super) fn refresh_snapshot(&mut self) {
        self.snapshot = theme::inspect_console_theme();
    }

    pub(super) fn set_theme_file(&mut self, path: PathBuf) {
        let is_tberry = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case(theme::THEME_EXT));

        if is_tberry && path.is_file() {
            self.selected_file = Some(path);
            self.sync_state = SyncState::Idle;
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
}

impl eframe::App for ThemeberryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let p = style::palette(self.dark_mode);
        self.handle_dropped_files(ctx);
        Self::handle_edge_resize(ctx);

        self.ui_titlebar(ctx, &p);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                let body_rect = ui.max_rect();
                style::paint_workspace_backdrop(ui.painter(), body_rect, &p);

                // Fixed bottom footer keeps the Ready pill pinned on every tab
                let footer_h = 44.0;
                let split_y = (body_rect.bottom() - footer_h).max(body_rect.top() + 80.0);
                let content_rect = Rect::from_min_max(
                    body_rect.left_top(),
                    Pos2::new(body_rect.right(), split_y),
                );
                let footer_rect = Rect::from_min_max(
                    Pos2::new(body_rect.left(), split_y),
                    body_rect.right_bottom(),
                );

                ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin {
                            left: 16,
                            right: 16,
                            top: 14,
                            bottom: 6,
                        })
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                                Tab::Sync => self.ui_sync(ui, &p),
                                Tab::Inspector => self.ui_inspector(ui, &p),
                                Tab::Settings => self.ui_settings(ui, &p),
                            });
                        });
                });

                ui.scope_builder(egui::UiBuilder::new().max_rect(footer_rect), |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin {
                            left: 16,
                            right: 16,
                            top: 4,
                            bottom: 10,
                        })
                        .show(ui, |ui| {
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                self.ui_status_pill(ui, &p);
                            });
                        });
                });
            });

        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("window_border"),
        ))
        .rect_stroke(
            ctx.screen_rect(),
            CornerRadius::ZERO,
            Stroke::new(1.0_f32, p.window_border),
            StrokeKind::Inside,
        );
    }
}
