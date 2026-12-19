use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke};
use std::f32::consts::{PI, TAU};

pub(super) struct Palette {
    // 4-stop smooth workspace wash (pure top -> blue + aquamarine bottom)
    pub bg_top: Color32,
    pub bg_mid_left: Color32,
    pub bg_mid_right: Color32,
    pub bg_bot_left: Color32,
    pub bg_bot_right: Color32,
    pub blue_sheen: Color32,
    pub blue_sheen_alpha: f32,

    // Office-style ribbon bar & tabs
    pub ribbon_bg: Color32,
    pub ribbon_border: Color32,
    pub tab_active_bg: Color32,
    pub tab_active_text: Color32,
    pub tab_hover_bg: Color32,
    pub tab_hover_text: Color32,

    // Cards & surfaces
    pub card_bg: Color32,
    pub card_border: Color32,
    pub surface_subtle: Color32,
    pub surface_hover: Color32,
    pub window_border: Color32,

    // Text
    pub text: Color32,
    pub text_muted: Color32,

    // Blue -> Aquamarine accents
    pub blue: Color32,
    pub aqua: Color32,
    pub blue_hover: Color32,
    pub aqua_hover: Color32,
    pub accent_soft: Color32,
    pub accent_text: Color32,

    // Status
    pub success: Color32,
    pub danger: Color32,
    pub warning: Color32,
    pub pill_bg: Color32,
    pub pill_border: Color32,
}

pub(super) fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            bg_top: Color32::from_rgb(18, 19, 23),
            bg_mid_left: Color32::from_rgb(20, 29, 48),
            bg_mid_right: Color32::from_rgb(18, 33, 39),
            bg_bot_left: Color32::from_rgb(22, 54, 114),
            bg_bot_right: Color32::from_rgb(16, 74, 86),
            blue_sheen: Color32::from_rgb(46, 116, 246),
            blue_sheen_alpha: 42.0,

            ribbon_bg: Color32::from_rgb(25, 28, 35),
            ribbon_border: Color32::from_rgb(44, 52, 66),
            tab_active_bg: Color32::from_rgb(18, 19, 23),
            tab_active_text: Color32::from_rgb(238, 243, 250),
            tab_hover_bg: Color32::from_rgb(35, 48, 70),
            tab_hover_text: Color32::from_rgb(214, 230, 255),

            card_bg: Color32::from_rgba_unmultiplied(27, 31, 41, 234),
            card_border: Color32::from_rgba_unmultiplied(112, 160, 240, 44),
            surface_subtle: Color32::from_rgba_unmultiplied(35, 42, 56, 220),
            surface_hover: Color32::from_rgba_unmultiplied(45, 56, 76, 235),
            window_border: Color32::from_rgb(52, 64, 84),

            text: Color32::from_rgb(235, 240, 246),
            text_muted: Color32::from_rgb(154, 166, 182),

            blue: Color32::from_rgb(46, 118, 242),
            aqua: Color32::from_rgb(20, 182, 174),
            blue_hover: Color32::from_rgb(72, 140, 250),
            aqua_hover: Color32::from_rgb(42, 202, 194),
            accent_soft: Color32::from_rgba_unmultiplied(46, 118, 242, 42),
            accent_text: Color32::from_rgb(118, 178, 255),

            success: Color32::from_rgb(52, 211, 153),
            danger: Color32::from_rgb(242, 139, 130),
            warning: Color32::from_rgb(253, 214, 99),
            pill_bg: Color32::from_rgba_unmultiplied(20, 27, 38, 224),
            pill_border: Color32::from_rgba_unmultiplied(118, 178, 255, 72),
        }
    } else {
        Palette {
            bg_top: Color32::from_rgb(255, 255, 255),
            bg_mid_left: Color32::from_rgb(232, 242, 255),
            bg_mid_right: Color32::from_rgb(232, 248, 247),
            bg_bot_left: Color32::from_rgb(168, 208, 255),
            bg_bot_right: Color32::from_rgb(162, 232, 224),
            blue_sheen: Color32::from_rgb(42, 120, 244),
            blue_sheen_alpha: 28.0,

            ribbon_bg: Color32::from_rgb(243, 246, 251),
            ribbon_border: Color32::from_rgb(212, 222, 235),
            tab_active_bg: Color32::from_rgb(255, 255, 255),
            tab_active_text: Color32::from_rgb(22, 30, 42),
            tab_hover_bg: Color32::from_rgb(220, 235, 252),
            tab_hover_text: Color32::from_rgb(21, 88, 184),

            card_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 238),
            card_border: Color32::from_rgba_unmultiplied(36, 102, 200, 42),
            surface_subtle: Color32::from_rgb(243, 247, 253),
            surface_hover: Color32::from_rgb(230, 240, 253),
            window_border: Color32::from_rgb(196, 212, 232),

            text: Color32::from_rgb(24, 32, 42),
            text_muted: Color32::from_rgb(86, 98, 114),

            blue: Color32::from_rgb(26, 115, 232),
            aqua: Color32::from_rgb(12, 174, 166),
            blue_hover: Color32::from_rgb(20, 96, 200),
            aqua_hover: Color32::from_rgb(10, 154, 146),
            accent_soft: Color32::from_rgba_unmultiplied(26, 115, 232, 28),
            accent_text: Color32::from_rgb(24, 104, 214),

            success: Color32::from_rgb(16, 163, 104),
            danger: Color32::from_rgb(217, 48, 37),
            warning: Color32::from_rgb(217, 119, 6),
            pill_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 232),
            pill_border: Color32::from_rgba_unmultiplied(26, 115, 232, 62),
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

    visuals.panel_fill = p.bg_top;
    visuals.window_fill = p.card_bg;
    visuals.faint_bg_color = p.surface_subtle;
    visuals.extreme_bg_color = p.surface_subtle;
    visuals.override_text_color = Some(p.text);

    visuals.selection.bg_fill = p.blue;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.noninteractive.bg_fill = p.card_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.card_border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = p.surface_subtle;
    visuals.widgets.inactive.weak_bg_fill = p.surface_subtle;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.card_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.blue);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.blue);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.expansion = 0.0;

    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 7.0);
        style.interaction.selectable_labels = false;
    });
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round() as u8,
    )
}

fn paint_soft_sheen(
    painter: &egui::Painter,
    center: Pos2,
    rx: f32,
    ry: f32,
    color: Color32,
    peak_alpha: f32,
) {
    let rings = 8usize;
    let segments = 32usize;
    let mut mesh = egui::Mesh::default();

    mesh.colored_vertex(
        center,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), peak_alpha.round() as u8),
    );

    for r in 1..=rings {
        let t = r as f32 / rings as f32;
        let a = (peak_alpha * (1.0 - t).powi(2)).round() as u8;
        let col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a);
        for s in 0..segments {
            let angle = (s as f32 / segments as f32) * TAU;
            mesh.colored_vertex(
                Pos2::new(center.x + rx * t * angle.cos(), center.y + ry * t * angle.sin()),
                col,
            );
        }
    }

    for s in 0..segments {
        let next = (s + 1) % segments;
        mesh.add_triangle(0, 1 + s as u32, 1 + next as u32);
    }
    for r in 1..rings {
        let inner = 1 + (r - 1) * segments;
        let outer = 1 + r * segments;
        for s in 0..segments {
            let next = (s + 1) % segments;
            let i0 = (inner + s) as u32;
            let i1 = (inner + next) as u32;
            let o0 = (outer + s) as u32;
            let o1 = (outer + next) as u32;
            mesh.add_triangle(i0, o0, o1);
            mesh.add_triangle(i0, o1, i1);
        }
    }

    painter.add(egui::Shape::mesh(mesh));
}

pub(super) fn paint_workspace_backdrop(painter: &egui::Painter, rect: Rect, p: &Palette) {
    let clipped = painter.with_clip_rect(rect);
    let h = rect.height();
    let y1 = rect.top() + h * 0.36;
    let y2 = rect.top() + h * 0.72;

    // Linear 3-band wash: clean top -> soft sky/mist -> rich blue (left) to aquamarine (right)
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), p.bg_top);
    mesh.colored_vertex(rect.right_top(), p.bg_top);
    mesh.colored_vertex(Pos2::new(rect.left(), y1), p.bg_top);
    mesh.colored_vertex(Pos2::new(rect.right(), y1), p.bg_top);
    mesh.colored_vertex(Pos2::new(rect.left(), y2), p.bg_mid_left);
    mesh.colored_vertex(Pos2::new(rect.right(), y2), p.bg_mid_right);
    mesh.colored_vertex(rect.left_bottom(), p.bg_bot_left);
    mesh.colored_vertex(rect.right_bottom(), p.bg_bot_right);

    for row in 0..3u32 {
        let top_l = row * 2;
        let top_r = top_l + 1;
        let bot_l = top_l + 2;
        let bot_r = top_l + 3;
        mesh.add_triangle(top_l, top_r, bot_r);
        mesh.add_triangle(top_l, bot_r, bot_l);
    }
    clipped.add(egui::Shape::mesh(mesh));

    // Gentle wide blue sheen along the bottom (no harsh circular blob)
    paint_soft_sheen(
        &clipped,
        Pos2::new(rect.left() + rect.width() * 0.34, rect.bottom() + h * 0.08),
        rect.width() * 1.15,
        h * 0.48,
        p.blue_sheen,
        p.blue_sheen_alpha,
    );
}

pub(super) fn paint_gradient_rounded(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    left: Color32,
    right: Color32,
) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let steps = 8usize;
    let mut ring = Vec::with_capacity((steps + 1) * 4);

    let corners = [
        (Pos2::new(rect.left() + r, rect.top() + r), PI, 1.5 * PI),
        (Pos2::new(rect.right() - r, rect.top() + r), 1.5 * PI, 2.0 * PI),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0, 0.5 * PI),
        (Pos2::new(rect.left() + r, rect.bottom() - r), 0.5 * PI, PI),
    ];

    for (center, start_a, end_a) in corners {
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let angle = start_a + (end_a - start_a) * t;
            ring.push(Pos2::new(
                center.x + r * angle.cos(),
                center.y + r * angle.sin(),
            ));
        }
    }

    let mut mesh = egui::Mesh::default();
    let w = rect.width().max(1.0);
    mesh.colored_vertex(rect.center(), lerp_color(left, right, 0.5));

    for &pt in &ring {
        let t = (pt.x - rect.left()) / w;
        mesh.colored_vertex(pt, lerp_color(left, right, t));
    }

    let n = ring.len() as u32;
    for i in 0..n {
        let next = (i + 1) % n;
        mesh.add_triangle(0, 1 + i, 1 + next);
    }

    painter.add(egui::Shape::mesh(mesh));
}
