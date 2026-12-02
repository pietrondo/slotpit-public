//! Synthwave backdrop shared by the flow, title and options screens.

use bevy_egui::egui;

/// Synthwave backdrop for the flow pages: horizon glow, banded sun, perspective grid.
/// It breathes — the sun pulses, the grid drifts, a scan line climbs — so the settings
/// screens stop looking like a still screenshot.
pub(super) fn backdrop(ui: &mut egui::Ui) {
    let rect = ui.max_rect();
    let t = ui.ctx().input(|i| i.time) as f32;
    let painter = ui.painter();
    let horizon = rect.center().y + rect.height() * 0.16;

    painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(9, 7, 16));
    // Sky above the horizon, slightly warmer near it.
    painter.rect_filled(
        egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, horizon)),
        0.0,
        egui::Color32::from_rgb(16, 10, 26),
    );
    painter.rect_filled(
        egui::Rect::from_min_max(egui::pos2(rect.min.x, horizon), rect.min.max(rect.max)),
        0.0,
        egui::Color32::from_rgb(12, 8, 22),
    );

    // Sun: a disc cut by horizontal bands, pulsing with a soft halo.
    let pulse = 0.5 + 0.5 * (t * 1.4).sin();
    let sun = egui::pos2(rect.right() - rect.width() * 0.18, horizon - rect.height() * 0.06);
    let radius = rect.height() * (0.13 + 0.004 * pulse);
    painter.circle_filled(
        sun,
        radius * 1.28,
        egui::Color32::from_rgba_unmultiplied(255, 90, 160, 6 + (pulse * 10.0) as u8),
    );
    painter.circle_filled(sun, radius, egui::Color32::from_rgb(255, 120, 170));
    for k in 0..6 {
        let y = sun.y + radius * (0.15 + k as f32 * 0.16);
        let half = (radius * radius - (y - sun.y).powi(2)).max(0.0).sqrt();
        painter.line_segment(
            [egui::pos2(sun.x - half, y), egui::pos2(sun.x + half, y)],
            egui::Stroke::new(rect.height() * 0.012, egui::Color32::from_rgb(9, 7, 16)),
        );
    }

    // Grid below the horizon: verticals converge, horizontals get denser. The sway and
    // the scroll are what make the floor read as moving instead of painted on.
    let grid = egui::Color32::from_rgba_unmultiplied(120, 70, 210, 90);
    for k in -8..=8 {
        let sway = (t * 0.9 + k as f32 * 0.45).sin() * rect.width() * 0.004;
        let x_top = rect.center().x + k as f32 * rect.width() * 0.02;
        let x_bottom = rect.center().x + k as f32 * rect.width() * 0.14 + sway;
        painter.line_segment(
            [egui::pos2(x_top, horizon), egui::pos2(x_bottom, rect.max.y)],
            egui::Stroke::new(1.0_f32, grid),
        );
    }
    let mut y = horizon + (t * 22.0) % (rect.height() * 0.012);
    let mut step = rect.height() * 0.012;
    while y < rect.max.y {
        painter.line_segment(
            [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
            egui::Stroke::new(1.0_f32, grid),
        );
        y += step;
        step *= 1.35;
    }

    // A scan line climbing the floor, cyan and faint.
    let scan = horizon + (rect.max.y - horizon) * ((t * 0.25) % 1.0);
    painter.line_segment(
        [egui::pos2(rect.min.x, scan), egui::pos2(rect.max.x, scan)],
        egui::Stroke::new(1.5_f32, egui::Color32::from_rgba_unmultiplied(120, 220, 255, 38)),
    );

    // Neon line on the horizon, breathing instead of fixed.
    let glow = 0.45 + 0.55 * (t * 2.1).sin().abs();
    painter.line_segment(
        [
            egui::pos2(rect.min.x, horizon),
            egui::pos2(rect.max.x, horizon),
        ],
        egui::Stroke::new(
            2.0_f32,
            egui::Color32::from_rgb(
                (150.0 * glow) as u8,
                (90.0 * glow) as u8,
                (220.0 + 20.0 * glow) as u8,
            ),
        ),
    );
}
