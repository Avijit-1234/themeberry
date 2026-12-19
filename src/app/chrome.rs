use super::style::Palette;
use super::widgets;
use super::{Tab, ThemeberryApp};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Layout, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

impl ThemeberryApp {
    pub(super) fn ui_titlebar(&mut self, ctx: &egui::Context, p: &Palette) {
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let bar_h = 38.0;

        egui::TopBottomPanel::top("ribbon_titlebar")
            .exact_height(bar_h)
            .show_separator_line(false)
            .frame(egui::Frame::new().fill(p.ribbon_bg).inner_margin(Margin::ZERO))
            .show(ctx, |ui| {
                let bar_rect = ui.max_rect();
                ui.painter().line_segment(
                    [
                        Pos2::new(bar_rect.left(), bar_rect.bottom() - 0.5),
                        Pos2::new(bar_rect.right(), bar_rect.bottom() - 0.5),
                    ],
                    Stroke::new(1.0_f32, p.ribbon_border),
                );

                // Vertically center icon, title, and window buttons across the 38px bar
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), bar_h),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.add_space(14.0);

                        let (icon_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
                        widgets::paint_brand_icon(ui.painter(), icon_rect, p);
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new("Themeberry").strong().size(15.0));
                        ui.add_space(16.0);

                        self.ribbon_tab(ui, Tab::Sync, "Sync", bar_h, p);
                        self.ribbon_tab(ui, Tab::Inspector, "Inspector", bar_h, p);
                        self.ribbon_tab(ui, Tab::Settings, "Settings", bar_h, p);

                        let controls_w = 22.0 * 3.0 + 6.0 * 2.0 + 20.0;
                        let drag_w = (ui.available_width() - controls_w).max(16.0);
                        let (_, drag_resp) = ui
                            .allocate_exact_size(Vec2::new(drag_w, bar_h), Sense::click_and_drag());
                        if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        if drag_resp.double_clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
                        }

                        ui.add_space(8.0);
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
                        ui.add_space(6.0);
                    },
                );
            });
    }

    fn ribbon_tab(&mut self, ui: &mut egui::Ui, tab: Tab, label: &str, bar_h: f32, p: &Palette) {
        let active = self.active_tab == tab;
        let font = egui::FontId::new(14.0, egui::FontFamily::Proportional);
        let text_w = ui
            .painter()
            .layout_no_wrap(label.to_string(), font.clone(), p.text)
            .size()
            .x;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(text_w + 28.0, bar_h), Sense::click());
        let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let tab_rect = Rect::from_min_max(
                Pos2::new(rect.left(), rect.top() + 5.0),
                Pos2::new(rect.right(), rect.bottom()),
            );

            let text_color = if active {
                let merge_rect = Rect::from_min_max(
                    tab_rect.left_top(),
                    Pos2::new(tab_rect.right(), tab_rect.bottom() + 1.0),
                );
                painter.rect_filled(merge_rect, CornerRadius::ZERO, p.tab_active_bg);
                let border = Stroke::new(1.0_f32, p.ribbon_border);
                painter.line_segment([tab_rect.left_top(), tab_rect.right_top()], border);
                painter.line_segment([tab_rect.left_top(), tab_rect.left_bottom()], border);
                painter.line_segment([tab_rect.right_top(), tab_rect.right_bottom()], border);
                p.tab_active_text
            } else if response.hovered() {
                painter.rect_filled(tab_rect, CornerRadius::ZERO, p.tab_hover_bg);
                p.tab_hover_text
            } else {
                p.text_muted
            };

            // Lay out with the exact state color so hover contrast is always crisp
            let galley = painter.layout_no_wrap(label.to_string(), font, text_color);
            let text_pos = Pos2::new(
                tab_rect.center().x - galley.size().x * 0.5,
                tab_rect.center().y - galley.size().y * 0.5,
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
                (_, true) => (p.surface_hover, p.text),
                _ => (p.surface_subtle, p.text_muted),
            };

            painter.circle_filled(center, radius, fill);
            painter.circle_stroke(center, radius, Stroke::new(1.0_f32, p.ribbon_border));

            let s = Stroke::new(1.3_f32, glyph);
            match kind {
                0 => {
                    painter.line_segment(
                        [Pos2::new(center.x - 4.0, center.y), Pos2::new(center.x + 4.0, center.y)],
                        s,
                    );
                }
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

    pub(super) fn ui_status_pill(&self, ui: &mut egui::Ui, p: &Palette) {
        let file_ready = self.selected_file.as_ref().is_some_and(|f| f.is_file());
        let (dot_color, text) = if !self.snapshot.key_present {
            (p.warning, "HKCU\\Console not found")
        } else if file_ready {
            (p.success, "Ready  |  Theme file loaded")
        } else {
            (p.success, "Ready")
        };

        egui::Frame::new()
            .fill(p.pill_bg)
            .stroke(Stroke::new(1.0_f32, p.pill_border))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::symmetric(11, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(11.0), Sense::hover());
                    let center = dot_rect.center();
                    let halo = Color32::from_rgba_unmultiplied(
                        dot_color.r(),
                        dot_color.g(),
                        dot_color.b(),
                        72,
                    );
                    ui.painter().circle_filled(center, 5.5, halo);
                    ui.painter().circle_filled(center, 3.6, dot_color);
                    ui.label(
                        egui::RichText::new(text)
                            .size(13.0)
                            .strong()
                            .color(p.text),
                    );
                });
            });
    }

    pub(super) fn handle_edge_resize(ctx: &egui::Context) {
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
