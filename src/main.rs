#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod shortcuts;
mod theme;

use app::ThemeberryApp;
use config::AppConfig;
use eframe::egui::{self, FontFamily, FontId, TextStyle, Theme};
use std::sync::Arc;

fn create_app_icon() -> egui::IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    let radius = 7.5f32;
    let s = size as f32;

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;

            // Signed distance to a rounded square
            let dx = (fx - s * 0.5).abs() - (s * 0.5 - radius - 1.0);
            let dy = (fy - s * 0.5).abs() - (s * 0.5 - radius - 1.0);
            let dist = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - radius;

            let alpha = (0.5 - dist).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }

            // Crisp white ">_" prompt glyph
            let chevron_top = (fx >= 8.0 && fx <= 16.0) && ((fy - (fx + 3.0)).abs() <= 1.35);
            let chevron_bot = (fx >= 8.0 && fx <= 16.0) && ((fy - (29.0 - fx)).abs() <= 1.35);
            let underscore = (fx >= 17.5 && fx <= 24.5) && (fy >= 19.5 && fy <= 22.0);
            let is_glyph = chevron_top || chevron_bot || underscore;

            let idx = (y * size + x) * 4;
            if is_glyph {
                rgba[idx] = 255;
                rgba[idx + 1] = 255;
                rgba[idx + 2] = 255;
                rgba[idx + 3] = (alpha * 255.0) as u8;
            } else {
                // Deep slate-indigo gradient
                let t = fy / s;
                rgba[idx] = (79.0 - t * 22.0) as u8;
                rgba[idx + 1] = (70.0 - t * 18.0) as u8;
                rgba[idx + 2] = (229.0 - t * 35.0) as u8;
                rgba[idx + 3] = (alpha * 255.0) as u8;
            }
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([560.0, 500.0])
            .with_min_inner_size([500.0, 460.0])
            .with_decorations(false)
            .with_icon(Arc::new(create_app_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "Themeberry",
        options,
        Box::new(|cc| {
            let cfg = AppConfig::load();
            app::apply_theme(&cc.egui_ctx, cfg.dark_mode);

            for t in [Theme::Light, Theme::Dark] {
                cc.egui_ctx.style_mut_of(t, |style| {
                    style.text_styles.insert(
                        TextStyle::Heading,
                        FontId::new(16.0, FontFamily::Proportional),
                    );
                    style
                        .text_styles
                        .insert(TextStyle::Body, FontId::new(13.5, FontFamily::Proportional));
                    style.text_styles.insert(
                        TextStyle::Button,
                        FontId::new(13.0, FontFamily::Proportional),
                    );
                    style.text_styles.insert(
                        TextStyle::Monospace,
                        FontId::new(12.0, FontFamily::Monospace),
                    );
                    style.text_styles.insert(
                        TextStyle::Small,
                        FontId::new(12.0, FontFamily::Proportional),
                    );
                });
            }

            Ok(Box::new(ThemeberryApp::from_config(cfg)))
        }),
    )
}
