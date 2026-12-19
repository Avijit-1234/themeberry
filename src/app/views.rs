use super::style::{Palette, apply_theme};
use super::widgets;
use super::{SyncState, ThemeberryApp};
use crate::theme;
use eframe::egui::{self, CornerRadius, Pos2, Sense, Stroke, StrokeKind, Vec2};

impl ThemeberryApp {
    pub(super) fn ui_sync(&mut self, ui: &mut egui::Ui, p: &Palette) {
        // TOP HALF: EXPORT
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("EXPORT")
                    .size(12.0)
                    .strong()
                    .color(p.accent_text),
            );
            ui.label(
                egui::RichText::new(
                    "Save your current PowerShell colors, font, and shortcuts to a single .tberry file.",
                )
                .color(p.text_muted),
            );
            ui.add_space(6.0);

            if widgets::action_button(
                ui,
                "Export Current Theme",
                ui.available_width(),
                38.0,
                true,
                true,
                p,
            )
            .clicked()
            {
                if let Some(dest) = rfd::FileDialog::new()
                    .add_filter("Themeberry File", &[theme::THEME_EXT])
                    .set_file_name(format!("powershell-theme.{}", theme::THEME_EXT))
                    .save_file()
                {
                    match theme::export_theme_file(&dest) {
                        Ok(report) => {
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
        });

        ui.add_space(10.0);

        // BOTTOM HALF: IMPORT
        let is_hovering_file = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        let file_ready = self.selected_file.as_ref().is_some_and(|path| path.is_file());

        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("IMPORT")
                    .size(12.0)
                    .strong()
                    .color(p.accent_text),
            );
            ui.add_space(4.0);

            let drop_size = Vec2::new(ui.available_width(), 72.0);
            let (drop_rect, drop_resp) = ui.allocate_exact_size(drop_size, Sense::click());
            let drop_resp = drop_resp.on_hover_cursor(egui::CursorIcon::PointingHand);

            if ui.is_rect_visible(drop_rect) {
                let painter = ui.painter();
                let (bg, border) = if is_hovering_file {
                    (p.accent_soft, Stroke::new(1.5_f32, p.blue))
                } else if drop_resp.hovered() {
                    (p.surface_hover, Stroke::new(1.2_f32, p.blue))
                } else {
                    (p.surface_subtle, Stroke::new(1.0_f32, p.card_border))
                };

                painter.rect_filled(drop_rect, CornerRadius::same(8), bg);
                painter.rect_stroke(drop_rect, CornerRadius::same(8), border, StrokeKind::Inside);

                let (title, sub, sub_mono, title_color) = if is_hovering_file {
                    (
                        "Release to load .tberry file".to_string(),
                        String::new(),
                        false,
                        p.accent_text,
                    )
                } else if let Some(path) = &self.selected_file {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("theme.tberry")
                        .to_string();
                    (name, path.display().to_string(), true, p.success)
                } else {
                    (
                        "Drop a .tberry file here, or click to browse".to_string(),
                        "Applies console colors, font, and Start Menu shortcuts".to_string(),
                        false,
                        p.text,
                    )
                };

                let title_galley = painter.layout_no_wrap(
                    title,
                    egui::FontId::new(14.5, egui::FontFamily::Proportional),
                    title_color,
                );
                if sub.is_empty() {
                    let pos = Pos2::new(
                        drop_rect.center().x - title_galley.size().x * 0.5,
                        drop_rect.center().y - title_galley.size().y * 0.5,
                    );
                    painter.galley(pos, title_galley, title_color);
                } else {
                    let sub_font = if sub_mono {
                        egui::FontId::new(12.0, egui::FontFamily::Monospace)
                    } else {
                        egui::FontId::new(13.0, egui::FontFamily::Proportional)
                    };
                    let sub_galley =
                        painter.layout(sub, sub_font, p.text_muted, drop_rect.width() - 28.0);
                    let total_h = title_galley.size().y + 5.0 + sub_galley.size().y;
                    let top_y = drop_rect.center().y - total_h * 0.5;
                    painter.galley(
                        Pos2::new(drop_rect.center().x - title_galley.size().x * 0.5, top_y),
                        title_galley,
                        title_color,
                    );
                    painter.galley(
                        Pos2::new(
                            drop_rect.center().x - sub_galley.size().x * 0.5,
                            top_y + 22.0,
                        ),
                        sub_galley,
                        p.text_muted,
                    );
                }
            }

            if drop_resp.clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Themeberry File", &[theme::THEME_EXT])
                    .pick_file()
                {
                    self.set_theme_file(path);
                }
            }

            ui.add_space(7.0);

            let backup_label = format!(
                "Create backup file of current theme ({})",
                theme::UNDO_FILENAME
            );
            if widgets::custom_checkbox(ui, &mut self.create_backup_on_import, &backup_label, p) {
                self.save_config();
            }

            ui.add_space(7.0);

            ui.horizontal(|ui| {
                let clear_w = if file_ready { 78.0 } else { 0.0 };
                let spacing = if file_ready {
                    ui.spacing().item_spacing.x
                } else {
                    0.0
                };
                let import_w = (ui.available_width() - clear_w - spacing).max(120.0);

                if widgets::action_button(
                    ui,
                    "Import Theme",
                    import_w,
                    38.0,
                    file_ready,
                    false,
                    p,
                )
                .clicked()
                {
                    if let Some(src) = self.selected_file.clone() {
                        match theme::import_theme_file(&src, self.create_backup_on_import) {
                            Ok(report) => {
                                self.sync_state = SyncState::Imported { report };
                                self.refresh_snapshot();
                            }
                            Err(err) => self.sync_state = SyncState::Error(err),
                        }
                    }
                }

                if file_ready {
                    let clear_btn = egui::Button::new("Clear").min_size(Vec2::new(clear_w, 38.0));
                    if ui
                        .add(clear_btn)
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.selected_file = None;
                        self.sync_state = SyncState::Idle;
                    }
                }
            });
        });

        match &mut self.sync_state {
            SyncState::Idle => {}
            SyncState::Exported { report, copied } => {
                ui.add_space(10.0);
                widgets::card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new(format!(
                            "Exported ({} shortcut(s) packed)",
                            report.shortcuts_count
                        ))
                        .color(p.success)
                        .strong(),
                    );
                    ui.label(
                        egui::RichText::new(report.file_path.display().to_string())
                            .small()
                            .monospace()
                            .color(p.text_muted),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let copy_label = if *copied { "Copied" } else { "Copy Path" };
                        if ui
                            .button(copy_label)
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            ui.ctx()
                                .copy_text(report.file_path.display().to_string());
                            *copied = true;
                        }
                        if ui
                            .button("Open Folder")
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            if let Some(parent) = report.file_path.parent() {
                                theme::open_folder(parent);
                            }
                        }
                    });
                });
            }
            SyncState::Imported { report } => {
                ui.add_space(10.0);
                widgets::card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new("Theme imported. Restart PowerShell to see changes.")
                            .color(p.success)
                            .strong(),
                    );
                    if let Some(undo) = &report.undo_path {
                        ui.label(
                            egui::RichText::new(format!("Backup saved: {}", undo.display()))
                                .small()
                                .monospace()
                                .color(p.text_muted),
                        );
                    }
                });
            }
            SyncState::Error(err) => {
                ui.add_space(10.0);
                widgets::card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new("Operation Failed")
                            .color(p.danger)
                            .strong(),
                    );
                    egui::ScrollArea::vertical()
                        .max_height(75.0)
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(err.as_str()).small().monospace());
                        });
                });
            }
        }
    }

    pub(super) fn ui_inspector(&mut self, ui: &mut egui::Ui, p: &Palette) {
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("ACTIVE CONSOLE SNAPSHOT")
                    .size(12.0)
                    .strong()
                    .color(p.accent_text),
            );
            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("HKCU\\Console:").strong());
                if self.snapshot.key_present {
                    ui.label(egui::RichText::new("Present").color(p.success).strong());
                } else {
                    ui.label(egui::RichText::new("Not Found").color(p.warning).strong());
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

            ui.add_space(10.0);
            if ui
                .button("Refresh Snapshot")
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.refresh_snapshot();
            }
        });
    }

    pub(super) fn ui_settings(&mut self, ui: &mut egui::Ui, p: &Palette) {
        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("APPEARANCE")
                    .size(12.0)
                    .strong()
                    .color(p.accent_text),
            );
            ui.add_space(6.0);

            if widgets::custom_checkbox(ui, &mut self.dark_mode, "Dark Mode", p) {
                apply_theme(ui.ctx(), self.dark_mode);
                self.save_config();
            }
        });

        ui.add_space(10.0);

        widgets::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("HELP")
                    .size(12.0)
                    .strong()
                    .color(p.accent_text),
            );
            ui.add_space(6.0);

            ui.label(egui::RichText::new("Export").strong());
            ui.label(
                egui::RichText::new(
                    "Packs your classic Windows PowerShell console registry settings (HKCU\\Console) and Start Menu shortcuts into a single portable .tberry file.",
                )
                .color(p.text_muted),
            );
            ui.add_space(6.0);

            ui.label(egui::RichText::new("Import").strong());
            ui.label(
                egui::RichText::new(
                    "Drag and drop a .tberry file into the Import area (or click it to browse) and press Import Theme. Close and reopen Windows PowerShell to apply the changes.",
                )
                .color(p.text_muted),
            );
            ui.add_space(6.0);

            ui.label(egui::RichText::new("Undo Backup").strong());
            ui.label(
                egui::RichText::new(
                    "When 'Create backup file of current theme' is checked, importing saves your previous theme as undo-to-last.tberry in the same folder as the imported file. Drop that file back into Import anytime to revert.",
                )
                .color(p.text_muted),
            );

            ui.add_space(12.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new("Developer: Avijit Mishra")
                        .size(12.5)
                        .color(p.text_muted),
                );
            });
        });
    }
}
