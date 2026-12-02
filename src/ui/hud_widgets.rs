//! Self-contained HUD pieces: the deslot vignette and the telemetry window.

use std::f32::consts::{FRAC_PI_4, PI};

use bevy::prelude::*;
use bevy_egui::egui;

use crate::car::{CarPhysics, DeslotedState, SlotCar};
use crate::UiLanguage;

pub fn draw_deslot_vignette(ctx: &egui::Context, p_phys: &CarPhysics) {
    // Red edge vignette as the guide flag approaches its limit: the telemetry logs show the
    // player deslots while pinned on the throttle, so the warning must be impossible to miss.
    let urgency = (p_phys.over_limit_timer / (0.28 * p_phys.drift_forgiveness)).clamp(0.0, 1.0);
    let danger = urgency.max(((p_phys.risk_ratio - 0.95) / 0.4).clamp(0.0, 1.0));
    if danger > 0.01 {
        let alpha = (30.0 + 120.0 * danger) as u8;
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("deslot_vignette"),
        ));
        let screen = ctx.content_rect();
        let col = egui::Color32::from_rgba_unmultiplied(255, 42, 30, alpha);
        let edge = 14.0;
        painter.rect_filled(
            egui::Rect::from_min_size(screen.min, egui::vec2(screen.width(), edge)),
            0.0,
            col,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(screen.left(), screen.bottom() - edge),
                egui::vec2(screen.width(), edge),
            ),
            0.0,
            col,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(screen.min, egui::vec2(edge, screen.height())),
            0.0,
            col,
        );
        painter.rect_filled(
            egui::Rect::from_min_size(
                egui::pos2(screen.right() - edge, screen.top()),
                egui::vec2(edge, screen.height()),
            ),
            0.0,
            col,
        );
    }
}

pub fn draw_telemetry(
    ctx: &egui::Context,
    lang: UiLanguage,
    p_car: &SlotCar,
    p_phys: &CarPhysics,
    p_deslot: &DeslotedState,
) {
    // Right Telemetry Window: Analog Tachometer, Velocity, Voltage & Centrifugal Risk Bar
    egui::Window::new(lang.pick("Telemetria & Forza Centrifuga", "Telemetry & Centrifugal Force"))
        .anchor(egui::Align2::RIGHT_BOTTOM, [-14.0, -14.0])
        .resizable(false)
        .collapsible(false)
        .frame(
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(14, 18, 28, 225))
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 85, 125)))
                .corner_radius(10.0)
                .inner_margin(14.0),
        )
        .show(ctx, |ui| {
            ui.set_width(206.0);

            // Custom painted analog tachometer
            let dial_size = egui::vec2(186.0, 124.0);
            let (rect, _) = ui.allocate_exact_size(dial_size, egui::Sense::hover());
            let painter = ui.painter_at(rect);
            let center = egui::pos2(rect.center().x, rect.bottom() - 24.0);
            let radius = 72.0_f32;

            painter.circle_stroke(
                center,
                radius,
                egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(70, 105, 150)),
            );

            // Tick marks from -225 deg to +45 deg (sweep of 270 deg, clamped to upper arc)
            let start_angle = PI + FRAC_PI_4;
            let sweep = PI + PI * 0.5;
            for i in 0..=10 {
                let frac = i as f32 / 10.0;
                let angle = start_angle - frac * sweep;
                let dir = egui::vec2(angle.cos(), -angle.sin());
                let p_outer = center + dir * (radius - 4.0);
                let p_inner = center + dir * (radius - 13.0);
                let col = if frac > 0.78 {
                    egui::Color32::from_rgb(255, 85, 70)
                } else {
                    egui::Color32::from_rgb(175, 200, 225)
                };
                painter.line_segment([p_inner, p_outer], egui::Stroke::new(2.0_f32, col));
            }

            let speed_frac = (p_phys.speed / 34.0).clamp(0.0, 1.0);
            let needle_angle = start_angle - speed_frac * sweep;
            let needle_dir = egui::vec2(needle_angle.cos(), -needle_angle.sin());
            let needle_col = if p_phys.risk_ratio > 0.82 {
                egui::Color32::from_rgb(255, 70, 60)
            } else {
                egui::Color32::from_rgb(65, 225, 255)
            };
            painter.line_segment(
                [center, center + needle_dir * (radius - 12.0)],
                egui::Stroke::new(3.2_f32, needle_col),
            );
            painter.circle_filled(center, 5.5, egui::Color32::WHITE);

            let scale_kmh = p_phys.speed * 10.5; // 1:32 slot scale equivalent km/h
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("{scale_kmh:5.1} km/h"))
                        .size(22.0)
                        .strong()
                        .monospace()
                        .color(egui::Color32::from_rgb(80, 235, 255)),
                );
                ui.label(
                    egui::RichText::new(format!("({:.1} m/s)", p_phys.speed))
                        .monospace()
                        .color(egui::Color32::from_rgb(160, 175, 195)),
                );
            });
            ui.label(
                egui::RichText::new(format!(
                    "{} · {} · {} {}",
                    p_car.car_class.label(),
                    p_car.tire_compound.short_label(),
                    lang.pick("Corsia", "Lane"),
                    p_car.lane + 1
                ))
                .size(11.5)
                .color(egui::Color32::from_rgb(160, 178, 200)),
            );
            if let Some(target_lane) = p_car.pending_lane_switch {
                ui.label(
                    egui::RichText::new(format!(
                        "{} -> {} (X-GATE)",
                        lang.pick("CAMBIO ARMATO", "LC ARMED"),
                        target_lane + 1
                    ))
                    .strong()
                    .color(egui::Color32::from_rgb(80, 240, 175)),
                );
            }

            ui.add_space(6.0);
            ui.add(
                egui::ProgressBar::new(p_phys.throttle.clamp(0.0, 1.0))
                    .fill(egui::Color32::from_rgb(50, 195, 255)),
            );

            ui.add_space(6.0);
            ui.label(format!(
                "{}: {:.0}%  ({:.2} G)",
                lang.pick("Rischio Centrifugo", "Centrifugal Risk"),
                (p_phys.risk_ratio * 100.0).min(150.0),
                p_phys.g_force
            ));
            let risk_clamped = p_phys.risk_ratio.clamp(0.0, 1.0);
            let risk_color = if p_phys.risk_ratio > 0.85 {
                egui::Color32::from_rgb(245, 55, 55)
            } else if p_phys.risk_ratio > 0.60 {
                egui::Color32::from_rgb(245, 180, 45)
            } else {
                egui::Color32::from_rgb(50, 215, 120)
            };
            ui.add(egui::ProgressBar::new(risk_clamped).fill(risk_color));

            ui.add_space(6.0);
            if p_deslot.is_desloted {
                ui.label(
                    egui::RichText::new(format!(
                        "{} {:.1}s [R]",
                        if p_deslot.crashed {
                    lang.pick("RECUPERO IN CORSO", "RECOVERING")
                } else {
                    lang.pick("FUORI PISTA! Rientro", "DESLOTED! Reset in")
                },
                        p_deslot.timer.max(0.0)
                    ))
                    .strong()
                    .color(egui::Color32::from_rgb(255, 80, 75)),
                );
            } else if p_phys.risk_ratio > 0.88 {
                ui.label(
                    egui::RichText::new(lang.pick(
                        "ATTENZIONE: LIMITE TENUTA!",
                        "WARNING: APPROACHING DESLOT LIMIT",
                    ))
                    .strong()
                    .color(egui::Color32::from_rgb(255, 195, 50)),
                );
            } else if p_phys.slipstream_factor > 0.01 {
                ui.label(
                    egui::RichText::new(lang.pick(
                        "SCIA AERODINAMICA ATTIVA",
                        "SLIPSTREAM DRAFT BOOST ACTIVE",
                    ))
                    .strong()
                    .color(egui::Color32::from_rgb(100, 255, 175)),
                );
            } else {
                ui.label(
                    egui::RichText::new(lang.pick(
                        "MAGNETE IN PRESA SULLO SLOT",
                        "SLOT MAGNET LOCKED",
                    ))
                    .color(egui::Color32::from_rgb(130, 215, 165)),
                );
            }
        });
}