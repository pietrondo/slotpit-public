//! The pause overlay. Kept out of `hud.rs` so neither file grows without bound.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::video::VideoSettings;
use crate::{GameState, Paused, RaceConfig};

/// Esc opens this instead of throwing the race away.
pub fn pause_overlay_system(
    mut contexts: EguiContexts,
    mut config: ResMut<RaceConfig>,
    mut video: ResMut<VideoSettings>,
    paused: Res<Paused>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    if !paused.0 {
        return;
    }
    let lang = config.language;
    let mut action = None;
    egui::Window::new(lang.pick("IN PAUSA", "PAUSED"))
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .resizable(false)
        .collapsible(false)
        .title_bar(false)
        .frame(
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(10, 14, 24, 242))
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(90, 150, 220)))
                .corner_radius(12.0)
                .inner_margin(22.0),
        )
        .show(ctx, |ui| {
            ui.set_width(260.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new(lang.pick("IN PAUSA", "PAUSED"))
                        .size(24.0)
                        .strong()
                        .color(egui::Color32::from_rgb(120, 220, 255)),
                );
                // Where you are, so pausing does not lose the context.
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {} {}",
                        config.track_preset.display_name(),
                        lang.pick("GIRI", "LAPS"),
                        config.total_laps
                    ))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(150, 170, 195)),
                );
                ui.add_space(14.0);
                if ui
                    .add_sized(
                        [230.0, 38.0],
                        egui::Button::new(lang.pick("RIPRENDI  [Esc]", "RESUME  [Esc]")),
                    )
                    .clicked()
                {
                    action = Some("resume");
                }
                ui.add_space(6.0);
                if ui
                    .add_sized(
                        [230.0, 34.0],
                        egui::Button::new(lang.pick("RIPROVA  [F5]", "RESTART  [F5]")),
                    )
                    .clicked()
                {
                    action = Some("restart");
                }
                ui.add_space(6.0);
                if ui
                    .add_sized(
                        [230.0, 34.0],
                        egui::Button::new(lang.pick("TORNA AL MENU", "BACK TO MENU")),
                    )
                    .clicked()
                {
                    action = Some("menu");
                }

                // Settings belong here: quitting the race to change the volume is absurd.
                ui.add_space(14.0);
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(lang.pick("Musica", "Music"))
                            .size(11.5)
                            .color(egui::Color32::from_rgb(160, 178, 200)),
                    );
                    if ui
                        .add(
                            egui::Slider::new(&mut config.music_volume, 0.0..=1.0)
                                .show_value(false),
                        )
                        .changed()
                    {
                        // The music system watches this value and applies it live.
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(lang.pick("Effetti", "SFX"))
                            .size(11.5)
                            .color(egui::Color32::from_rgb(160, 178, 200)),
                    );
                    ui.add(
                        egui::Slider::new(&mut config.sfx_volume, 0.0..=1.0).show_value(false),
                    );
                });
                if ui
                    .checkbox(
                        &mut video.fullscreen,
                        lang.pick("Schermo intero  [F11]", "Fullscreen  [F11]"),
                    )
                    .changed()
                {
                    video.save();
                }
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(lang.pick("VIDEO", "VIDEO"))
                        .size(11.5)
                        .strong()
                        .color(egui::Color32::from_rgb(120, 215, 255)),
                );
                if super::video_block(ui, lang, &mut video) {
                    video.save();
                }
            });
        });

    match action {
        Some("restart") => next_state.set(GameState::RoundTransition),
        Some("menu") => next_state.set(GameState::SetupMenu),
        _ => {}
    }
}
