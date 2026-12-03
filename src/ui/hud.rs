use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::ai::AiDriver;
use crate::car::{CarPhysics, DeslotedState, DistanceOnTrack, PlayerCar, SlotCar};
use crate::track::{TrackPreset, TrackSpline};
use crate::{
    CameraMode, CampaignState, GameMode, GameState, RaceConfig, RaceStartCountdown,
    TournamentState,
};

use super::format_lap_time;
use super::hud_widgets::{draw_deslot_vignette, draw_telemetry};
use super::minimap::draw_track_map;
use super::TrackMapCache;

/// Live race HUD with start lights, braking advisor, live radar, tachometer, and podium modal.
pub fn hud_ui_system(
    mut contexts: EguiContexts,
    mut config: ResMut<RaceConfig>,
    mut camera_mode: ResMut<CameraMode>,
    track: Res<TrackSpline>,
    countdown: Res<RaceStartCountdown>,
    mut tournament: ResMut<TournamentState>,
    mut campaign: ResMut<CampaignState>,
    mut next_state: ResMut<NextState<GameState>>,
    player_q: Query<(&SlotCar, &CarPhysics, &DistanceOnTrack, &DeslotedState), With<PlayerCar>>,
    mut map_cache: ResMut<TrackMapCache>,
    all_cars_q: Query<(&SlotCar, &CarPhysics, &DistanceOnTrack, &DeslotedState, Option<&AiDriver>)>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    let Ok((p_car, p_phys, p_dist, p_deslot)) = player_q.single() else {
        return;
    };
    let lang = config.language;

    draw_deslot_vignette(ctx, p_phys);

    let mut root = crate::ui::root_ui(ctx);
    egui::Panel::top("race_top_bar")
        .frame(
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(12, 16, 26, 225))
                .inner_margin(egui::Margin::symmetric(14, 8)),
        )
        .show(&mut root, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!("POS {}/4", p_dist.race_position))
                        .size(20.0)
                        .strong()
                        .color(egui::Color32::from_rgb(255, 200, 60)),
                );
                ui.separator();

                let shown_lap = p_dist.lap.min(config.total_laps);
                ui.label(
                    egui::RichText::new(format!(
                        "{} {shown_lap}/{}",
                        lang.pick("GIRO", "LAP"),
                        config.total_laps
                    ))
                    .size(18.0)
                    .strong(),
                );
                ui.separator();

                ui.label(
                    egui::RichText::new(format!(
                        "{} {}",
                        lang.pick("TEMPO", "TIME"),
                        format_lap_time(p_dist.current_lap_time)
                    ))
                    .monospace()
                    .size(16.0)
                    .color(egui::Color32::from_rgb(90, 235, 255)),
                );

                if let Some(best) = p_dist.best_lap_time {
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {}",
                            lang.pick("MIGLIORE", "BEST"),
                            format_lap_time(best)
                        ))
                        .monospace()
                        .size(15.0)
                        .color(egui::Color32::from_rgb(120, 255, 145)),
                    );
                }

                ui.separator();
                let gap_text = if p_dist.race_position == 1 {
                    "LEADER".to_string()
                } else {
                    format!("+{:.2}s", p_dist.gap_to_leader)
                };
                ui.label(
                    egui::RichText::new(gap_text)
                        .monospace()
                        .color(egui::Color32::from_rgb(220, 225, 235)),
                );

                ui.separator();
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {}",
                        lang.pick("Contatti", "Hits"),
                        p_car.collision_count
                    ))
                    .monospace()
                    .color(egui::Color32::from_rgb(235, 165, 110)),
                );
                ui.separator();
                ui.label(
                    egui::RichText::new(format!(
                        "{}: {}",
                        lang.pick("Uscite", "Deslots"),
                        p_deslot.deslot_count
                    ))
                    .monospace()
                    .color(egui::Color32::from_rgb(245, 120, 100)),
                );

                // A crossover gate only answers when it is close: say so.
                if track.next_gate_ahead(p_dist.distance, 16.0).is_some() {
                    ui.separator();
                    ui.label(
                        egui::RichText::new(lang.pick("CAMBIO CORSIA", "LANE CHANGE"))
                            .strong()
                            .color(egui::Color32::from_rgb(120, 255, 160)),
                    );
                }

                // Banked turn ahead: show the speed it needs, in red when short.
                let (_, bank_bead) = track.sample_at_distance(p_dist.distance + 18.0);
                let bank_min = bank_bead.bank_min_speed();
                if bank_min > 0.0 {
                    ui.separator();
                    let kmh = bank_min * 3.6;
                    let short = p_phys.speed < bank_min * 0.95;
                    let text = if short {
                        format!(
                            "{} {:.0} km/h",
                            lang.pick("PARABOLICA: SERVE", "BANKED: NEED"),
                            kmh
                        )
                    } else {
                        format!("{} {:.0} km/h", lang.pick("PARABOLICA", "BANKED"), kmh)
                    };
                    ui.label(
                        egui::RichText::new(text).monospace().strong().color(if short {
                            egui::Color32::from_rgb(255, 110, 70)
                        } else {
                            egui::Color32::from_rgb(150, 220, 255)
                        }),
                    );
                }

                if config.game_mode == GameMode::CareerCampaign {
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!(
                            "STAGE {}/{}",
                            campaign.current_stage + 1,
                            campaign.stages.len()
                        ))
                        .strong()
                        .color(egui::Color32::from_rgb(255, 205, 95)),
                    );
                } else if tournament.active {
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!(
                            "GP ROUND {}/{}",
                            tournament.current_round + 1,
                            TrackPreset::GP_TRACKS.len()
                        ))
                        .strong()
                        .color(egui::Color32::from_rgb(100, 235, 185)),
                    );
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Menu [Esc]").clicked() {
                        next_state.set(GameState::SetupMenu);
                    }
                    if ui.button(lang.pick("Riprova [F5]", "Restart [F5]")).clicked() {
                        next_state.set(GameState::RoundTransition);
                    }
                    if ui.button(format!("Cam: {}", camera_mode.label())).clicked() {
                        *camera_mode = camera_mode.next();
                    }
                    let beads_label = if config.show_debug_beads {
                        "Beads: ON [B]"
                    } else {
                        "Beads: OFF [B]"
                    };
                    if ui.button(beads_label).clicked() {
                        config.show_debug_beads = !config.show_debug_beads;
                    }
                });
            });
        });

    draw_telemetry(ctx, lang, p_car, p_phys, p_deslot);


    // Left Leaderboard, Live Track Radar & AI Driver Telemetry Panel
    if config.show_ai_telemetry {
        egui::Window::new(lang.pick("RADAR", "RADAR"))
            .anchor(egui::Align2::LEFT_BOTTOM, [14.0, -14.0])
            .resizable(false)
            .title_bar(false)
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(14, 18, 28, 225))
                    .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(55, 85, 125)))
                    .corner_radius(10.0)
                    .inner_margin(12.0),
            )
            .show(ctx, |ui| {
                ui.set_width(236.0);
                let mut rows: Vec<_> = all_cars_q.iter().collect();
                rows.sort_by_key(|(_, _, d, _, _)| d.race_position);

                let radar_cars: Vec<(&SlotCar, &DistanceOnTrack, &DeslotedState)> = rows
                    .iter()
                    .map(|(car, _, dist, deslot, _)| (*car, *dist, *deslot))
                    .collect();
                draw_track_map(ui, &track, 150.0, false, &radar_cars, &mut map_cache);
                ui.add_space(6.0);

                for (car, phys, dist, deslot, ai_opt) in rows {
                    let srgba = car.color.to_srgba();
                    let swatch = egui::Color32::from_rgb(
                        (srgba.red * 255.0) as u8,
                        (srgba.green * 255.0) as u8,
                        (srgba.blue * 255.0) as u8,
                    );

                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("#{}", dist.race_position))
                                .strong()
                                .color(swatch),
                        );
                        ui.label(egui::RichText::new(&car.name).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let status = if deslot.is_desloted {
                                "OFF".to_string()
                            } else {
                                format!("{:.1} m/s", phys.speed)
                            };
                            ui.label(egui::RichText::new(status).monospace());
                        });
                    });

                    // The AI's internal target/risk/grip belongs in telemetry files, not
                    // on the windscreen: it made the HUD read like a debug panel.
                    let _ = ai_opt;
                    ui.add_space(2.0);
                }
            });
    }

    // Center-Top Look-Ahead Driving Assistant (Drift-Save Meter, Corner Braking Cue & X-Gate Distance)
    if countdown.remaining <= -1.2 && !p_dist.finished {
        let mut upcoming_max_curv = 0.0_f32;
        for step in 2..=15 {
            let (_, future_bead) = track.sample_at_distance(p_dist.distance + step as f32);
            upcoming_max_curv = upcoming_max_curv.max(future_bead.curvature);
        }
        let safe_entry_spd = crate::ai::compute_safe_corner_speed(upcoming_max_curv, 0.0, p_phys, 0.92);
        let mut next_switch_dist = None;
        for step in 1..=40 {
            let d = step as f32;
            let (_, fb) = track.sample_at_distance(p_dist.distance + d);
            if fb.can_switch_lane {
                next_switch_dist = Some(d);
                break;
            }
        }

        let overload_frac =
            (p_phys.over_limit_timer / (0.28 * p_phys.drift_forgiveness)).clamp(0.0, 1.0);
        let show_braking_cue =
            p_phys.speed > safe_entry_spd + 2.2 && upcoming_max_curv > 0.068;
        let show_drift_warning = p_phys.over_limit_timer > 0.02 || p_phys.risk_ratio > 0.94;
        let show_assist = p_deslot.is_desloted
            || show_drift_warning
            || show_braking_cue
            || p_car.pending_lane_switch.is_some();

        if show_assist {
            let border_col = if p_deslot.is_desloted || show_drift_warning {
                egui::Color32::from_rgb(255, 85, 70)
            } else if show_braking_cue {
                egui::Color32::from_rgb(255, 185, 55)
            } else {
                egui::Color32::from_rgb(65, 225, 255)
            };
            egui::Window::new("Driving Assistant")
                .title_bar(false)
                .anchor(egui::Align2::CENTER_TOP, [0.0, 52.0])
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(12, 16, 26, 225))
                        .stroke(egui::Stroke::new(1.5_f32, border_col))
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(16, 8)),
                )
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        if p_deslot.is_desloted {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {:.1}s  [R]",
                                    lang.pick(
                                        "! USCITA DI PISTA! Rientro in corsia tra",
                                        "! DESLOTED! Rejoining track in"
                                    ),
                                    p_deslot.timer.max(0.0)
                                ))
                                .strong()
                                .size(14.5)
                                .color(egui::Color32::from_rgb(255, 95, 85)),
                            );
                        } else if show_drift_warning {
                            ui.label(
                                egui::RichText::new(lang.pick(
                                    "! LIMITE DERAPATA — ALZA IL GAS PER SALVARE LA CURVA!",
                                    "! DRIFT LIMIT — LIFT THROTTLE TO SAVE THE CORNER!",
                                ))
                                .strong()
                                .size(14.0)
                                .color(egui::Color32::from_rgb(255, 130, 65)),
                            );
                            ui.add(
                                egui::ProgressBar::new(overload_frac)
                                    .desired_width(290.0)
                                    .fill(egui::Color32::from_rgb(255, 70, 60)),
                            );
                        } else if show_braking_cue {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} ({:.0} km/h)",
                                    lang.pick(
                                        "! PARZIALIZZA / FRENA — CURVA STRETTA IN ARRIVO",
                                        "! LIFT / BRAKE — TIGHT CORNER AHEAD"
                                    ),
                                    safe_entry_spd * 10.5
                                ))
                                .strong()
                                .size(13.5)
                                .color(egui::Color32::from_rgb(255, 200, 70)),
                            );
                        }

                        if let Some(target_lane) = p_car.pending_lane_switch {
                            let dist_str = next_switch_dist
                                .map(|d| format!(" (~{:.0}m)", d))
                                .unwrap_or_default();
                            ui.label(
                                egui::RichText::new(format!(
                                    "{} {}{}",
                                    lang.pick("DEVIAZIONE ARMATA -> CORSIA", "X-SWITCH ARMED -> LANE"),
                                    target_lane + 1,
                                    dist_str
                                ))
                                .strong()
                                .size(12.5)
                                .color(egui::Color32::from_rgb(80, 240, 255)),
                            );
                        }
                    });
                });
        }
    }

    // Starting Gantry 5-Light Countdown Banner
    if countdown.remaining > -1.2 && !p_dist.finished {
        let (banner_text, banner_col) = if countdown.remaining > 2.2 {
            (
                lang.pick("LIGHTS 1/5   IN GRIGLIA", "LIGHTS 1/5   ON THE GRID"),
                egui::Color32::from_rgb(255, 85, 75),
            )
        } else if countdown.remaining > 1.2 {
            (
                lang.pick("LIGHTS 3/5   PRONTI...", "LIGHTS 3/5   SET..."),
                egui::Color32::from_rgb(255, 85, 75),
            )
        } else if countdown.remaining > 0.0 {
            (
                lang.pick(
                    "LIGHTS 5/5   TIENI IL GAS PRONTO!",
                    "LIGHTS 5/5   HOLD THROTTLE!",
                ),
                egui::Color32::from_rgb(255, 60, 50),
            )
        } else {
            (
                lang.pick("BANDIERA VERDE — VIA!", "GREEN FLAG — GO!"),
                egui::Color32::from_rgb(80, 255, 145),
            )
        };
        egui::Window::new("Start Gantry")
            .title_bar(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 56.0])
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(12, 16, 26, 235))
                    .stroke(egui::Stroke::new(1.5_f32, banner_col))
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(20, 10)),
            )
            .show(ctx, |ui| {
                ui.label(egui::RichText::new(banner_text).size(22.0).strong().color(banner_col));
            });
    }

    // Finish & Championship Standings Overlay
    if p_dist.finished {
        let title = if tournament.active {
            format!(
                "{} {}/{}",
                lang.pick("Round Completato", "Round Complete"),
                tournament.current_round + 1,
                TrackPreset::GP_TRACKS.len()
            )
        } else {
            lang.pick("Gara Completata!", "Race Complete").to_string()
        };
        egui::Window::new(title)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_min_width(440.0);
                ui.vertical_centered(|ui| {
                    ui.heading(format!(
                        "P{} — {}",
                        p_dist.race_position,
                        config.track_preset.display_name()
                    ));
                    if let Some(best) = p_dist.best_lap_time {
                        ui.label(format!(
                            "{}: {}",
                            lang.pick("Giro Migliore", "Best Lap"),
                            format_lap_time(best)
                        ));
                    }
                    ui.label(format!(
                        "{}: {:.1} km/h | {}: {} | {}: {}",
                        lang.pick("Vel. Max", "Top Speed"),
                        p_phys.max_speed_achieved * 10.5,
                        lang.pick("Uscite", "Deslots"),
                        p_deslot.deslot_count,
                        lang.pick("Contatti", "Collisions"),
                        p_car.collision_count
                    ));

                    if !tournament.standings.is_empty() {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(6.0);
                        let header = if tournament.active {
                            lang.pick("Classifica Campionato GP", "Championship Standings")
                        } else {
                            lang.pick("Punti & Bonus Gara", "Race Points Breakdown")
                        };
                        ui.label(egui::RichText::new(header).strong().size(15.0));
                        ui.add_space(4.0);

                        egui::Grid::new("tournament_grid")
                            .striped(true)
                            .spacing([12.0, 4.0])
                            .show(ui, |ui| {
                                ui.strong("Pos");
                                ui.strong(lang.pick("Pilota", "Driver"));
                                ui.strong("Round");
                                ui.strong("Bonus");
                                ui.strong(lang.pick("Totale", "Total"));
                                ui.end_row();
                                for (idx, entry) in tournament.standings.iter().enumerate() {
                                    ui.label(format!("#{}", idx + 1));
                                    ui.label(format!("{} ({})", entry.name, entry.car_class));
                                    ui.label(format!("+{}", entry.last_round_points));
                                    ui.label(&entry.last_bonus_note);
                                    ui.strong(format!("{} pts", entry.total_points));
                                    ui.end_row();
                                }
                            });
                    }

                    ui.add_space(12.0);
                    if config.game_mode == GameMode::CareerCampaign {
                        let target_pos = campaign
                            .stages
                            .get(campaign.current_stage)
                            .map(|s| s.target_pos)
                            .unwrap_or(1);
                        let status_msg = if campaign.last_stage_passed {
                            config.language.pick(
                                "OBIETTIVO CARRIERA SUPERATO!",
                                "CAREER STAGE GOAL ACHIEVED!",
                            )
                        } else {
                            config.language.pick(
                                "Obiettivo podio non raggiunto — riprova!",
                                "Stage podium target missed — try again!",
                            )
                        };
                        ui.label(
                            egui::RichText::new(format!("{status_msg} (Target: P{target_pos})"))
                                .strong()
                                .color(if campaign.last_stage_passed {
                                    egui::Color32::from_rgb(90, 245, 150)
                                } else {
                                    egui::Color32::from_rgb(255, 165, 80)
                                }),
                        );
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if campaign.last_stage_passed
                                && campaign.current_stage + 1 < campaign.stages.len()
                            {
                                if ui
                                    .button(config.language.pick(
                                        "PROSSIMO STAGE CARRIERA ->",
                                        "NEXT CAMPAIGN STAGE ->",
                                    ))
                                    .clicked()
                                {
                                    campaign.current_stage += 1;
                                    campaign.last_stage_passed = false;
                                    crate::save_campaign_progress(
                                        campaign.current_stage,
                                        campaign.unlocked_stage,
                                    );
                                    if let Some(st) = campaign.stages.get(campaign.current_stage) {
                                        config.track_preset = st.track_preset;
                                        config.total_laps = st.laps;
                                        config.ai_difficulty = st.ai_difficulty;
                                    }
                                    next_state.set(GameState::RoundTransition);
                                }
                            } else if !campaign.last_stage_passed
                                && ui
                                    .button(config.language.pick("RIPROVA STAGE", "RETRY STAGE"))
                                    .clicked()
                            {
                                next_state.set(GameState::RoundTransition);
                            }
                            if ui
                                .button(config.language.pick("Menu Principale", "Setup Menu"))
                                .clicked()
                            {
                                next_state.set(GameState::SetupMenu);
                            }
                        });
                    } else if tournament.active
                        && tournament.current_round + 1 < TrackPreset::GP_TRACKS.len()
                    {
                        if ui
                            .button(config.language.pick(
                                "PROSSIMO ROUND TORNEO ->",
                                "NEXT TOURNAMENT ROUND ->",
                            ))
                            .clicked()
                        {
                            tournament.current_round += 1;
                            config.track_preset = TrackPreset::GP_TRACKS[tournament.current_round];
                            tournament.round_scored = false;
                            next_state.set(GameState::RoundTransition);
                        }
                    } else {
                        if tournament.active
                            && let Some(champ) = tournament.standings.first() {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "GRAND PRIX CHAMPION: {} ({} pts)!",
                                        champ.name, champ.total_points
                                    ))
                                    .strong()
                                    .size(16.0)
                                    .color(egui::Color32::from_rgb(255, 215, 70)),
                                );
                                ui.add_space(8.0);
                            }
                        if ui
                            .button(config.language.pick("Torna al Menu", "Return to Setup Menu"))
                            .clicked()
                        {
                            next_state.set(GameState::SetupMenu);
                        }
                    }
                });
            });
    }
}
