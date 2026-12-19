use super::style::{Palette, paint_gradient_rounded};
use eframe::egui::{self, Color32, CornerRadius, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

pub(super) fn card_frame(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.card_bg)
        .stroke(Stroke::new(1.0_f32, p.card_border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(15))
}

pub(super) fn paint_brand_icon(painter: &egui::Painter, rect: Rect, p: &Palette) {
    paint_gradient_rounded(painter, rect, 5.0, p.blue, p.aqua);
    let stroke = Stroke::new(1.7_f32, Color32::WHITE);
    let c = rect.center();
    let w = rect.width() * 0.22;
    let h = rect.height() * 0.19;
    painter.line_segment(
        [Pos2::new(c.x - w * 1.4, c.y - h), Pos2::new(c.x - w * 0.2, c.y)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(c.x - w * 0.2, c.y), Pos2::new(c.x - w * 1.4, c.y + h)],
        stroke,
    );
    painter.line_segment(
        [
            Pos2::new(c.x + w * 0.15, c.y + h),
            Pos2::new(c.x + w * 1.35, c.y + h),
        ],
        stroke,
    );
}

fn paint_export_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.8_f32, color);
    painter.line_segment(
        [Pos2::new(center.x, center.y + 1.5), Pos2::new(center.x, center.y - 6.5)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x - 3.8, center.y - 2.7), Pos2::new(center.x, center.y - 6.5)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x + 3.8, center.y - 2.7), Pos2::new(center.x, center.y - 6.5)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x - 6.5, center.y + 2.5), Pos2::new(center.x - 6.5, center.y + 5.8)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x - 6.5, center.y + 5.8), Pos2::new(center.x + 6.5, center.y + 5.8)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x + 6.5, center.y + 5.8), Pos2::new(center.x + 6.5, center.y + 2.5)],
        s,
    );
}

fn paint_import_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    let s = Stroke::new(1.8_f32, color);
    painter.line_segment(
        [Pos2::new(center.x, center.y - 6.5), Pos2::new(center.x, center.y + 1.5)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x - 3.8, center.y - 2.3), Pos2::new(center.x, center.y + 1.5)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x + 3.8, center.y - 2.3), Pos2::new(center.x, center.y + 1.5)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x - 6.5, center.y + 2.5), Pos2::new(center.x - 6.5, center.y + 5.8)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x - 6.5, center.y + 5.8), Pos2::new(center.x + 6.5, center.y + 5.8)],
        s,
    );
    painter.line_segment(
        [Pos2::new(center.x + 6.5, center.y + 5.8), Pos2::new(center.x + 6.5, center.y + 2.5)],
        s,
    );
}

pub(super) fn custom_checkbox(
    ui: &mut egui::Ui,
    checked: &mut bool,
    label: &str,
    p: &Palette,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 9.0;
        let (box_rect, box_resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
        let box_resp = box_resp.on_hover_cursor(egui::CursorIcon::PointingHand);

        let label_resp = ui
            .add(
                egui::Label::new(egui::RichText::new(label).size(14.0).color(p.text))
                    .sense(Sense::click()),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        if box_resp.clicked() || label_resp.clicked() {
            *checked = !*checked;
            changed = true;
        }

        if ui.is_rect_visible(box_rect) {
            let painter = ui.painter();
            let hovered = box_resp.hovered() || label_resp.hovered();
            if *checked {
                paint_gradient_rounded(painter, box_rect, 4.0, p.blue, p.aqua);
                let s = Stroke::new(2.0_f32, Color32::WHITE);
                let c = box_rect.center();
                painter.line_segment(
                    [Pos2::new(c.x - 4.2, c.y + 0.2), Pos2::new(c.x - 1.2, c.y + 3.4)],
                    s,
                );
                painter.line_segment(
                    [Pos2::new(c.x - 1.2, c.y + 3.4), Pos2::new(c.x + 4.5, c.y - 3.2)],
                    s,
                );
            } else {
                let fill = if hovered {
                    p.surface_hover
                } else {
                    p.surface_subtle
                };
                let border = if hovered { p.blue } else { p.text_muted };
                painter.rect_filled(box_rect, CornerRadius::same(4), fill);
                painter.rect_stroke(
                    box_rect,
                    CornerRadius::same(4),
                    Stroke::new(1.3_f32, border),
                    StrokeKind::Inside,
                );
            }
        }
    });
    changed
}

pub(super) fn action_button(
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
        let painter = ui.painter();
        let radius = 8.0;
        let fg = if enabled {
            let (left, right) = if response.hovered() || response.is_pointer_button_down_on() {
                (p.blue_hover, p.aqua_hover)
            } else {
                (p.blue, p.aqua)
            };
            paint_gradient_rounded(painter, rect, radius, left, right);
            Color32::WHITE
        } else {
            painter.rect_filled(rect, CornerRadius::same(radius as u8), p.surface_subtle);
            painter.rect_stroke(
                rect,
                CornerRadius::same(radius as u8),
                Stroke::new(1.0_f32, p.card_border),
                StrokeKind::Inside,
            );
            p.text_muted
        };

        let font = egui::FontId::new(14.5, egui::FontFamily::Proportional);
        let galley = painter.layout_no_wrap(label.to_string(), font, fg);
        let icon_space = 22.0;
        let total_w = icon_space + galley.size().x;
        let start_x = rect.center().x - total_w * 0.5;
        let icon_center = Pos2::new(start_x + 7.5, rect.center().y);

        if is_export {
            paint_export_icon(painter, icon_center, fg);
        } else {
            paint_import_icon(painter, icon_center, fg);
        }

        let text_pos = Pos2::new(
            start_x + icon_space,
            rect.center().y - galley.size().y * 0.5,
        );
        painter.galley(text_pos, galley, fg);
    }

    response
}
