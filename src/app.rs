use crate::config::AppConfig;
use crate::theme::{self, ConsoleSnapshot, SyncReport};
use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::path::PathBuf;

#[derive(PartialEq, Clone, Copy, Default)]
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

struct Palette {
    canvas: Color32,
    surface: Color32,
    surface_subtle: Color32,
    border: Color32,
    text: Color32,
    text_muted: Color32,
    accent: Color32,
    accent_hover: Color32,
    accent_soft: Color32,
    hover_fill: Color32,
    success: Color32,
    danger: Color32,
    warning: Color32,
}

fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            canvas: Color32::from_rgb(17, 19, 24),
            surface: Color32::from_rgb(24, 27, 34),
            surface_subtle: Color32::from_rgb(31, 35, 44),
            border: Color32::from_rgb(44, 49, 61),
            text: Color32::from_rgb(236, 239, 244),
            text_muted: Color32::from_rgb(148, 156, 172),
            accent: Color32::from_rgb(99, 102, 241),
            accent_hover: Color32::from_rgb(120, 123, 246),
            accent_soft: Color32::from_rgba_unmultiplied(99, 102, 241, 28),
            hover_fill: Color32::from_rgb(38, 43, 54),
            success: Color32::from_rgb(34, 197, 94),
            danger: Color32::from_rgb(239, 68, 68),
            warning: Color32::from_rgb(245, 158, 11),
        }
    } else {
        Palette {
            canvas: Color32::from_rgb(246, 247, 249),
            surface: Color32::from_rgb(255, 255, 255),
            surface_subtle: Color32::from_rgb(241, 243, 247),
            border: Color32::from_rgb(224, 228, 235),
            text: Color32::from_rgb(20, 24, 31),
            text_muted: Color32::from_rgb(100, 109, 124),
            accent: Color32::from_rgb(79, 70, 229),
            accent_hover: Color32::from_rgb(67, 56, 202),
            accent_soft: Color32::from_rgba_unmultiplied(79, 70, 229, 20),
            hover_fill: Color32::from_rgb(235, 238, 244),
            success: Color32::from_rgb(22, 163, 74),
            danger: Color32::from_rgb(220, 38, 38),
            warning: Color32::from_rgb(217, 119, 6),
        }
    }
}

pub fn apply_theme(ctx: &egui::Context, dark: bool) {
    let p = palette(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.canvas;
    visuals.window_fill = p.surface;
    visuals.faint_bg_color = p.surface_subtle;
    visuals.extreme_bg_color = p.surface_subtle;
    visuals.override_text_color = Some(p.text);

    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = p.surface_subtle;
    visuals.widgets.inactive.weak_bg_fill = p.surface_subtle;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = p.hover_fill;
    visuals.widgets.hovered.weak_bg_fill = p.hover_fill;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);
    visuals.widgets.active.expansion = 0.0;

    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.interaction.selectable_labels = false;
    });
}

pub struct ThemeberryApp {
    active_tab: Tab,
    dark_mode: bool,
    create_backup_on_import: bool,
    selected_file: Option<PathBuf>,
    sync_state: SyncState,
    snapshot: ConsoleSnapshot,
}

impl ThemeberryApp {
    pub fn from_config(cfg: AppConfig) -> Self {
        Self {
            active_tab: Tab::Sync,
            dark_mode: cfg.dark_mode,
            create_backup_on_import: true,
            selected_file: None,
            sync_state: SyncState::Idle,
            snapshot: theme::inspect_console_theme(),
        }
    }

    fn save_config(&self) {
        AppConfig {
            dark_mode: self.dark_mode,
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

    fn paint_brand_icon(painter: &egui::Painter, rect: Rect, accent: Color32) {
        painter.rect_filled(rect, CornerRadius::same(5), accent);
        let stroke = Stroke::new(1.6_f32, Color32::WHITE);
        let c = rect.center();
        let w = rect.width() * 0.22;
        let h = rect.height() * 0.19;
        // ">"
        painter.line_segment(
            [Pos2::new(c.x - w * 1.4, c.y - h), Pos2::new(c.x - w * 0.2, c.y)],
            stroke,
        );
        painter.line_segment(
            [Pos2::new(c.x - w * 0.2, c.y), Pos2::new(c.x - w * 1.4, c.y + h)],
            stroke,
        );
        // "_"
        painter.line_segment(
            [
                Pos2::new(c.x + w * 0.15, c.y + h),
                Pos2::new(c.x + w * 1.35, c.y + h),
            ],
            stroke,
        );
    }

    fn paint_export_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
        let s = Stroke::new(1.7_f32, color);
        // Up arrow
        painter.line_segment(
            [Pos2::new(center.x, center.y + 1.5), Pos2::new(center.x, center.y - 6.0)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x - 3.5, center.y - 2.5), Pos2::new(center.x, center.y - 6.0)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x + 3.5, center.y - 2.5), Pos2::new(center.x, center.y - 6.0)],
            s,
        );
        // Tray
        painter.line_segment(
            [Pos2::new(center.x - 6.0, center.y + 2.5), Pos2::new(center.x - 6.0, center.y + 5.5)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x - 6.0, center.y + 5.5), Pos2::new(center.x + 6.0, center.y + 5.5)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x + 6.0, center.y + 5.5), Pos2::new(center.x + 6.0, center.y + 2.5)],
            s,
        );
    }

    fn paint_import_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
        let s = Stroke::new(1.7_f32, color);
        // Down arrow
        painter.line_segment(
            [Pos2::new(center.x, center.y - 6.0), Pos2::new(center.x, center.y + 1.5)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x - 3.5, center.y - 2.0), Pos2::new(center.x, center.y + 1.5)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x + 3.5, center.y - 2.0), Pos2::new(center.x, center.y + 1.5)],
            s,
        );
        // Tray
        painter.line_segment(
            [Pos2::new(center.x - 6.0, center.y + 2.5), Pos2::new(center.x - 6.0, center.y + 5.5)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x - 6.0, center.y + 5.5), Pos2::new(center.x + 6.0, center.y + 5.5)],
            s,
        );
        painter.line_segment(
            [Pos2::new(center.x + 6.0, center.y + 5.5), Pos2::new(center.x + 6.0, center.y + 2.5)],
            s,
        );
    }

    fn action_button(
        ui: &mut egui::Ui,
        label: &str,
        width: f32,
        height: f32,
        enabled: bool,
        is_export: bool,
        p: &Palette,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(width, height),
            if enabled { Sense::click() } else { Sense::hover() },
        );

        let response = if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        };

        if ui.is_rect_visible(rect) {
            let (bg, fg) = if !enabled {
                (p.surface_subtle, p.text_muted)
            } else if response.is_pointer_button_down_on() {
                (p.accent_hover, Color32::WHITE)
            } else if response.hovered() {
                (p.accent_hover, Color32::WHITE)
            } else {
                (p.accent, Color32::WHITE)
            };

            let painter = ui.painter();
            painter.rect_filled(rect, CornerRadius::same(7), bg);
            if !enabled {
                painter.rect_stroke(
                    rect,
                    CornerRadius::same(7),
                    Stroke::new(1.0_f32, p.border),
                    StrokeKind::Inside,
                );
            }

            let font = egui::FontId::new(13.5, egui::FontFamily::Proportional);
            let galley = painter.layout_no_wrap(label.to_string(), font, fg);
            let icon_space = 20.0;
            let total_w = icon_space + galley.size().x;
            let start_x = rect.center().x - total_w * 0.5;
            let icon_center = Pos2::new(start_x + 7.0, rect.center().y);

            if is_export {
                Self::paint_export_icon(painter, icon_center, fg);
            } else {
                Self::paint_import_icon(painter, icon_center, fg);
            }

            let text_pos = Pos2::new(
                start_x + icon_space,
                rect.center().y - galley.size().y * 0.5,
            );
            painter.galley(text_pos, galley, fg);
        }

        response
    }

    fn tab_button(&mut self, ui: &mut egui::Ui, tab: Tab, label: &str, p: &Palette) {
        let active = self.active_tab == tab;
        let font = egui::FontId::new(13.0, egui::FontFamily::Proportional);
        let galley = ui.painter().layout_no_wrap(
            label.to_string(),
            font,
            if active { p.text } else { p.text_muted },
        );
        let size = Vec2::new(galley.size().x + 20.0, 28.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            if active {
                painter.rect_filled(rect, CornerRadius::same(6), p.accent_soft);
                let underline = Rect::from_min_max(
                    Pos2::new(rect.left() + 8.0, rect.bottom() - 2.0),
                    Pos2::new(rect.right() - 8.0, rect.bottom()),
                );
                painter.rect_filled(underline, CornerRadius::same(1), p.accent);
            } else if response.hovered() {
                painter.rect_filled(rect, CornerRadius::same(6), p.hover_fill);
            }

            let text_color = if active || response.hovered() {
                p.text
            } else {
                p.text_muted
            };
            let text_pos = Pos2::new(
                rect.center().x - galley.size().x * 0.5,
                rect.center().y - galley.size().y * 0.5,
            );
            painter.galley(text_pos, galley, text_color);
        }

        if response.clicked() {
            self.active_tab = tab;
        }
    }

    fn window_control_circle(
        ui: &mut egui::Ui,
        kind: u8,
        is_maximized: bool,
        p: &Palette,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let center = rect.center();
            let radius = 10.0;

            let (fill, glyph) = match (kind, response.hovered()) {
                (2, true) => (p.danger, Color32::WHITE),
                (_, true) => (p.hover_fill, p.text),
                _ => (p.surface_subtle, p.text_muted),
            };

            painter.circle_filled(center, radius, fill);
            painter.circle_stroke(center, radius, Stroke::new(1.0_f32, p.border));

            let s = Stroke::new(1.3_f32, glyph);
            match kind {
                // Minimize
                0 => {
                    painter.line_segment(
                        [Pos2::new(center.x - 4.0, center.y), Pos2::new(center.x + 4.0, center.y)],
                        s,
                    );
                }
                // Maximize / Restore
                1 => {
                    if is_maximized {
                        let back = Rect::from_center_size(
                            Pos2::new(center.x + 1.2, center.y - 1.2),
                            Vec2::splat(6.5),
                        );
                        let front = Rect::from_center_size(
                            Pos2::new(center.x - 1.2, center.y + 1.2),
                            Vec2::splat(6.5),
                        );
                        painter.rect_stroke(back, CornerRadius::same(1), s, StrokeKind::Inside);
                        painter.rect_filled(front, CornerRadius::same(1), fill);
                        painter.rect_stroke(front, CornerRadius::same(1), s, StrokeKind::Inside);
                    } else {
                        let sq = Rect::from_center_size(center, Vec2::splat(7.5));
                        painter.rect_stroke(sq, CornerRadius::same(1), s, StrokeKind::Inside);
                    }
                }
                // Close
                _ => {
                    painter.line_segment(
                        [
                            Pos2::new(center.x - 3.3, center.y - 3.3),
                            Pos2::new(center.x + 3.3, center.y + 3.3),
                        ],
                        s,
                    );
                    painter.line_segment(
                        [
                            Pos2::new(center.x + 3.3, center.y - 3.3),
                            Pos2::new(center.x - 3.3, center.y + 3.3),
                        ],
                        s,
                    );
                }
            }
        }

        response
    }

    fn ui_titlebar(&mut self, ctx: &egui::Context, p: &Palette) {
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

        egui::TopBottomPanel::top("custom_titlebar")
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(12, 8))
                    .stroke(Stroke::new(1.0_f32, p.border)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                    Self::paint_brand_icon(ui.painter(), icon_rect, p.accent);
                    ui.label(egui::RichText::new("Themeberry").strong().size(14.5));

                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);

                    self.tab_button(ui, Tab::Sync, "Sync", p);
                    self.tab_button(ui, Tab::Inspector, "Inspector", p);
                    self.tab_button(ui, Tab::Settings, "Settings", p);

                    // Remaining space minus the 3 circular window controls is draggable
                    let controls_w = 22.0 * 3.0 + 6.0 * 2.0 + 8.0;
                    let drag_w = (ui.available_width() - controls_w).max(16.0);
                    let (_, drag_resp) =
                        ui.allocate_exact_size(Vec2::new(drag_w, 24.0), Sense::click_and_drag());
                    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if drag_resp.double_clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
                    }

                    ui.spacing_mut().item_spacing.x = 6.0;
                    if Self::window_control_circle(ui, 0, is_maximized, p).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                    if Self::window_control_circle(ui, 1, is_maximized, p).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
                    }
                    if Self::window_control_circle(ui, 2, is_maximized, p).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
    }

    fn card_frame(p: &Palette) -> egui::Frame {
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0_f32, p.border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(14))
    }

    fn ui_sync(&mut self, ui: &mut egui::Ui, p: &Palette) {
        // TOP HALF: EXPORT
        Self::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("EXPORT")
                        .small()
                        .strong()
                        .color(p.text_muted),
                );
            });
            ui.label(
                egui::RichText::new(
                    "Save your current PowerShell colors, font, and shortcuts to one .tberry file.",
                )
                .color(p.text_muted),
            );
            ui.add_space(6.0);

            if Self::action_button(
                ui,
                "Export Current Theme",
                ui.available_width(),
                36.0,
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

        Self::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("IMPORT")
                    .small()
                    .strong()
                    .color(p.text_muted),
            );
            ui.add_space(4.0);

            // Drag & drop / click-to-browse zone
            let drop_size = Vec2::new(ui.available_width(), 68.0);
            let (drop_rect, drop_resp) = ui.allocate_exact_size(drop_size, Sense::click());
            let drop_resp = drop_resp.on_hover_cursor(egui::CursorIcon::PointingHand);

            if ui.is_rect_visible(drop_rect) {
                let painter = ui.painter();
                let (bg, border) = if is_hovering_file {
                    (p.accent_soft, Stroke::new(1.5_f32, p.accent))
                } else if drop_resp.hovered() {
                    (p.hover_fill, Stroke::new(1.0_f32, p.accent))
                } else {
                    (p.surface_subtle, Stroke::new(1.0_f32, p.border))
                };

                painter.rect_filled(drop_rect, CornerRadius::same(7), bg);
                painter.rect_stroke(drop_rect, CornerRadius::same(7), border, StrokeKind::Inside);

                let (title, sub, title_color) = if is_hovering_file {
                    (
                        "Release to load .tberry file".to_string(),
                        String::new(),
                        p.accent,
                    )
                } else if let Some(path) = &self.selected_file {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("theme.tberry")
                        .to_string();
                    (name, path.display().to_string(), p.success)
                } else {
                    (
                        "Drop a .tberry file here, or click to browse".to_string(),
                        "Applies console colors, font, and Start Menu shortcuts".to_string(),
                        p.text,
                    )
                };

                let title_galley = painter.layout_no_wrap(
                    title,
                    egui::FontId::new(13.5, egui::FontFamily::Proportional),
                    title_color,
                );
                if sub.is_empty() {
                    let pos = Pos2::new(
                        drop_rect.center().x - title_galley.size().x * 0.5,
                        drop_rect.center().y - title_galley.size().y * 0.5,
                    );
                    painter.galley(pos, title_galley, title_color);
                } else {
                    let sub_galley = painter.layout(
                        sub,
                        egui::FontId::new(11.5, egui::FontFamily::Monospace),
                        p.text_muted,
                        drop_rect.width() - 24.0,
                    );
                    let total_h = title_galley.size().y + 4.0 + sub_galley.size().y;
                    let top_y = drop_rect.center().y - total_h * 0.5;
                    painter.galley(
                        Pos2::new(drop_rect.center().x - title_galley.size().x * 0.5, top_y),
                        title_galley,
                        title_color,
                    );
                    painter.galley(
                        Pos2::new(
                            drop_rect.center().x - sub_galley.size().x * 0.5,
                            top_y + 20.0,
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

            ui.add_space(6.0);

            ui.checkbox(
                &mut self.create_backup_on_import,
                format!(
                    "Create backup file of current theme ({})",
                    theme::UNDO_FILENAME
                ),
            );

            ui.add_space(6.0);

            ui.horizontal(|ui| {
                let clear_w = if file_ready { 74.0 } else { 0.0 };
                let spacing = if file_ready {
                    ui.spacing().item_spacing.x
                } else {
                    0.0
                };
                let import_w = (ui.available_width() - clear_w - spacing).max(120.0);

                if Self::action_button(
                    ui,
                    "Import Theme",
                    import_w,
                    36.0,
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
                    let clear_btn = egui::Button::new("Clear").min_size(Vec2::new(clear_w, 36.0));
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

        // RESULT FEEDBACK BANNER
        match &mut self.sync_state {
            SyncState::Idle => {}
            SyncState::Exported { report, copied } => {
                ui.add_space(10.0);
                Self::card_frame(p).show(ui, |ui| {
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
                Self::card_frame(p).show(ui, |ui| {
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
                Self::card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        egui::RichText::new("Operation Failed")
                            .color(p.danger)
                            .strong(),
                    );
                    egui::ScrollArea::vertical()
                        .max_height(70.0)
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(err.as_str()).small().monospace());
                        });
                });
            }
        }
    }

    fn ui_inspector(&mut self, ui: &mut egui::Ui, p: &Palette) {
        Self::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("ACTIVE CONSOLE SNAPSHOT")
                    .small()
                    .strong()
                    .color(p.text_muted),
            );
            ui.add_space(6.0);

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

            ui.add_space(8.0);
            if ui
                .button("Refresh Snapshot")
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.refresh_snapshot();
            }
        });
    }

    fn ui_settings(&mut self, ui: &mut egui::Ui, p: &Palette) {
        Self::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("APPEARANCE")
                    .small()
                    .strong()
                    .color(p.text_muted),
            );
            ui.add_space(6.0);

            if ui.checkbox(&mut self.dark_mode, "Dark Mode").changed() {
                apply_theme(ui.ctx(), self.dark_mode);
                self.save_config();
            }
        });

        ui.add_space(10.0);

        Self::card_frame(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("HELP")
                    .small()
                    .strong()
                    .color(p.text_muted),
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
                    "When 'Create backup file of current theme' is checked, importing automatically saves your previous theme as undo-to-last.tberry in the same folder as the imported file. Drop that file back into Import anytime to revert.",
                )
                .color(p.text_muted),
            );
        });
    }

    fn handle_edge_resize(ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
            return;
        }
        let rect = ctx.screen_rect();
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };

        let m = 5.0;
        let left = pos.x < rect.left() + m;
        let right = pos.x > rect.right() - m;
        let top = pos.y < rect.top() + m;
        let bottom = pos.y > rect.bottom() - m;

        let dir = match (left, right, top, bottom) {
            (true, _, true, _) => Some(egui::ResizeDirection::NorthWest),
            (_, true, true, _) => Some(egui::ResizeDirection::NorthEast),
            (true, _, _, true) => Some(egui::ResizeDirection::SouthWest),
            (_, true, _, true) => Some(egui::ResizeDirection::SouthEast),
            (true, _, _, _) => Some(egui::ResizeDirection::West),
            (_, true, _, _) => Some(egui::ResizeDirection::East),
            (_, _, true, _) => Some(egui::ResizeDirection::North),
            (_, _, _, true) => Some(egui::ResizeDirection::South),
            _ => None,
        };

        if let Some(d) = dir {
            let icon = match d {
                egui::ResizeDirection::NorthWest | egui::ResizeDirection::SouthEast => {
                    egui::CursorIcon::ResizeNwSe
                }
                egui::ResizeDirection::NorthEast | egui::ResizeDirection::SouthWest => {
                    egui::CursorIcon::ResizeNeSw
                }
                egui::ResizeDirection::West | egui::ResizeDirection::East => {
                    egui::CursorIcon::ResizeHorizontal
                }
                egui::ResizeDirection::North | egui::ResizeDirection::South => {
                    egui::CursorIcon::ResizeVertical
                }
            };
            ctx.set_cursor_icon(icon);
            if ctx.input(|i| i.pointer.primary_pressed()) {
                ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(d));
            }
        }
    }
}

impl eframe::App for ThemeberryApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let p = palette(self.dark_mode);
        self.handle_dropped_files(ctx);
        Self::handle_edge_resize(ctx);

        self.ui_titlebar(ctx, &p);

        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .inner_margin(Margin::symmetric(14, 6))
                    .stroke(Stroke::new(1.0_f32, p.border)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let file_ready = self.selected_file.as_ref().is_some_and(|f| f.is_file());
                    let (dot_color, text) = if !self.snapshot.key_present {
                        (p.warning, "HKCU\\Console not found")
                    } else if file_ready {
                        (p.success, "Ready  |  Theme file loaded")
                    } else {
                        (p.success, "Ready")
                    };

                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(dot_rect.center(), 3.5, dot_color);
                    ui.label(egui::RichText::new(text).small().color(p.text_muted));
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.canvas)
                    .inner_margin(Margin::same(14)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                    Tab::Sync => self.ui_sync(ui, &p),
                    Tab::Inspector => self.ui_inspector(ui, &p),
                    Tab::Settings => self.ui_settings(ui, &p),
                });
            });

        // Crisp 1px outer frame border for the frameless window
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("window_border"),
        ))
        .rect_stroke(
            ctx.screen_rect(),
            CornerRadius::ZERO,
            Stroke::new(1.0_f32, p.border),
            StrokeKind::Inside,
        );
    }
}
