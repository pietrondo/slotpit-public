//! Race flow: campaign progress, shortcuts, countdown, round scoring and transitions.

use bevy::prelude::*;

use crate::car::*;
use crate::track::*;
use crate::{
    compute_round_points, load_campaign_progress, save_campaign_progress, CampaignState, GameMode,
    GameState, Paused, RaceConfig, RaceLogger, RaceStartCountdown, TournamentDriverEntry,
    TournamentState, CameraMode,
};

pub(crate) fn load_campaign_progress_system(mut campaign: ResMut<CampaignState>) {
    let Some((_, unlocked)) = load_campaign_progress() else {
        return;
    };
    let last = campaign.stages.len().saturating_sub(1);
    let unlocked = unlocked.min(last);
    campaign.unlocked_stage = unlocked;
    // A stage that was passed is unlocked; resume at the frontier so a quit before the
    // podium button cannot cost the player a win.
    campaign.current_stage = unlocked;
}

/// Handles quick keyboard and gamepad shortcuts for camera, restart, and menu return.
pub(crate) fn global_shortcuts_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut config: ResMut<RaceConfig>,
    mut camera_mode: ResMut<CameraMode>,
    mut next_state: ResMut<NextState<GameState>>,
    mut paused: ResMut<Paused>,
    mut clock: ResMut<Time<Virtual>>,
    input: Res<crate::input_settings::InputSettings>,
) {
    let pad = |button: GamepadButton| gamepads.iter().any(|g| g.just_pressed(button));

    if keyboard.just_pressed(KeyCode::KeyB) {
        config.show_debug_beads = !config.show_debug_beads;
    }
    if input.bindings.just_pressed(&keyboard, crate::input_settings::Action::Camera)
        || pad(GamepadButton::RightThumb)
    {
        *camera_mode = camera_mode.next();
    }
    if keyboard.just_pressed(KeyCode::F5) || pad(GamepadButton::Start) {
        next_state.set(GameState::RoundTransition);
    }
    if keyboard.just_pressed(KeyCode::Escape) || pad(GamepadButton::Select) {
        // Esc pauses. Leaving the race stays an explicit choice in the overlay.
        paused.0 = !paused.0;
        if paused.0 {
            clock.pause();
        } else {
            clock.unpause();
        }
    }
}

/// Leaving the race must never leave the virtual clock stopped, whatever the reason.
pub(crate) fn unpause_on_exit_system(mut paused: ResMut<Paused>, mut clock: ResMut<Time<Virtual>>) {
    paused.0 = false;
    clock.unpause();
}

/// Resets the 5-light start gantry countdown at the beginning of every race heat.
pub(crate) fn reset_countdown_system(
    mut countdown: ResMut<RaceStartCountdown>,
    mut tournament: ResMut<TournamentState>,
) {
    countdown.remaining = 3.2;
    tournament.round_scored = false;
}

/// Counts down the 5-light start gantry timer before releasing cars onto the track.
pub(crate) fn race_countdown_system(time: Res<Time>, mut countdown: ResMut<RaceStartCountdown>) {
    countdown.remaining = (countdown.remaining - time.delta_secs()).max(-2.0);
}

/// Transitions immediately from `RoundTransition` back into `Racing` so the next circuit spawns cleanly.
pub(crate) fn round_transition_system(mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::Racing);
}

/// Scores the race round into `TournamentState` and `CampaignState` once the player finishes.
pub(crate) fn score_finished_round_system(
    config: Res<RaceConfig>,
    logger: Option<Res<RaceLogger>>,
    mut tournament: ResMut<TournamentState>,
    mut campaign: ResMut<CampaignState>,
    player_q: Query<&DistanceOnTrack, With<PlayerCar>>,
    cars_q: Query<(&SlotCar, &DistanceOnTrack, &DeslotedState)>,
) {
    let Ok(p_dist) = player_q.single() else {
        return;
    };
    if !p_dist.finished || tournament.round_scored {
        return;
    }
    tournament.round_scored = true;

    if config.game_mode == GameMode::CareerCampaign {
        let target_pos = campaign
            .stages
            .get(campaign.current_stage)
            .map(|s| s.target_pos)
            .unwrap_or(1);
        let passed = p_dist.race_position <= target_pos;
        campaign.last_stage_passed = passed;
        if passed && campaign.current_stage + 1 > campaign.unlocked_stage {
            campaign.unlocked_stage =
                (campaign.current_stage + 1).min(campaign.stages.len().saturating_sub(1));
        }
        save_campaign_progress(campaign.current_stage, campaign.unlocked_stage);
        if let Some(log) = &logger {
            log.log(format!(
                "[CAMPAIGN_STAGE] stage={}/{} finish=P{} target=P{} passed={} unlocked={}",
                campaign.current_stage + 1,
                campaign.stages.len(),
                p_dist.race_position,
                target_pos,
                passed,
                campaign.unlocked_stage + 1
            ));
        }
    }

    let fastest_lap = cars_q
        .iter()
        .filter_map(|(_, d, _)| d.best_lap_time)
        .fold(None, |acc: Option<f32>, t| Some(acc.map_or(t, |b| b.min(t))));

    let mut rows: Vec<_> = cars_q.iter().collect();
    rows.sort_by_key(|(_, d, _)| d.race_position);

    for (rank, (car, dist, deslot)) in rows.into_iter().enumerate() {
        let has_fl = match (dist.best_lap_time, fastest_lap) {
            (Some(mine), Some(best)) => (mine - best).abs() < 1e-4,
            _ => false,
        };
        let pts = compute_round_points(rank, has_fl, deslot.deslot_count, car.collision_count);
        let clean = deslot.deslot_count == 0 && car.collision_count == 0;
        let mut bonus_parts = Vec::new();
        if has_fl {
            bonus_parts.push("+2 FL");
        }
        if clean {
            bonus_parts.push("+3 Clean");
        }
        let bonus_note = if bonus_parts.is_empty() {
            "-".to_string()
        } else {
            bonus_parts.join(" ")
        };

        if let Some(entry) = tournament.standings.iter_mut().find(|e| e.id == car.id) {
            entry.total_points += pts;
            entry.last_round_points = pts;
            entry.last_bonus_note = bonus_note;
            if clean {
                entry.clean_rounds += 1;
            }
        } else {
            tournament.standings.push(TournamentDriverEntry {
                id: car.id,
                name: car.name.clone(),
                car_class: car.car_class.label(),
                total_points: pts,
                last_round_points: pts,
                last_bonus_note: bonus_note,
                clean_rounds: u32::from(clean),
            });
        }
    }

    tournament
        .standings
        .sort_by_key(|entry| std::cmp::Reverse(entry.total_points));

    if tournament.active && tournament.current_round + 1 >= TrackPreset::GP_TRACKS.len() {
        tournament.completed = true;
    }
    crate::storage::save_tournament_now(&tournament);

    if let Some(log) = &logger {
        log.log(format!(
            "[ROUND_RESULTS] round={}/{} track={:?}",
            if tournament.active { tournament.current_round + 1 } else { 1 },
            if tournament.active { TrackPreset::GP_TRACKS.len() } else { 1 },
            config.track_preset
        ));
        for (idx, entry) in tournament.standings.iter().enumerate() {
            log.log(format!(
                "[STANDING] #{} {}({}) +{}pts ({}) -> total={}pts",
                idx + 1,
                entry.name,
                entry.car_class,
                entry.last_round_points,
                entry.last_bonus_note,
                entry.total_points
            ));
        }
    }
}
