
use super::*;

use crate::car::{BodyKit, CarClass, CarPhysics, DeslotedState, DistanceOnTrack, PlayerCar, SlotCar};
use crate::race_flow::score_finished_round_system;
use crate::track::{TrackPreset, TrackSpline};

fn spawn_car(
    app: &mut App,
    id: u8,
    position: usize,
    best_lap: f32,
    finished: bool,
    player: bool,
) -> Entity {
    let mut dist = DistanceOnTrack::new(0.0);
    dist.race_position = position;
    dist.best_lap_time = Some(best_lap);
    dist.finished = finished;
    let entity = app
        .world_mut()
        .spawn((
            SlotCar {
                id,
                name: format!("Driver {id}"),
                color: Color::WHITE,
                car_class: CarClass::Gt3Pro,
                tire_compound: TireCompound::SlotItF22Medium,
                is_player: player,
                lane: 0,
                target_lane: 0,
                pending_lane_switch: None,
                lane_offset: 0.0,
                lane_switch_cooldown: 0.0,
                slip_angle_deg: 0.0,
                collision_cooldown: 0.0,
                collision_count: 0,
            },
            CarPhysics::default(),
            dist,
            DeslotedState::default(),
        ))
        .id();
    if player {
        app.world_mut().entity_mut(entity).insert(PlayerCar);
    }
    entity
}

#[test]
fn finishing_scores_points_once_and_unlocks_next_career_stage() {
    let mut app = App::new();
    app.insert_resource(RaceConfig {
        game_mode: GameMode::CareerCampaign,
        ..default()
    })
    .init_resource::<TournamentState>()
    .init_resource::<CampaignState>()
    .add_systems(Update, score_finished_round_system);

    // Stage 1 target is P3, so a P2 finish must pass and unlock stage 2.
    let _player = spawn_car(&mut app, 0, 2, 30.0, true, true);
    spawn_car(&mut app, 1, 1, 29.0, true, false);
    spawn_car(&mut app, 2, 3, 31.0, true, false);
    spawn_car(&mut app, 3, 4, 32.0, true, false);

    app.update();

    let tournament = app.world().resource::<TournamentState>();
    assert_eq!(tournament.standings.len(), 4);
    let player_points = tournament
        .standings
        .iter()
        .find(|entry| entry.id == 0)
        .unwrap()
        .total_points;
    assert_eq!(
        player_points, 21,
        "P2 = 18 base + 3 clean; P1 has the fastest lap, not the player"
    );

    let campaign = app.world().resource::<CampaignState>();
    assert!(campaign.last_stage_passed);
    assert_eq!(campaign.unlocked_stage, 1);

    // Running the system again must not score the same finish twice.
    app.update();
    let tournament = app.world().resource::<TournamentState>();
    assert_eq!(
        tournament
            .standings
            .iter()
            .find(|entry| entry.id == 0)
            .unwrap()
            .total_points,
        21
    );
}

#[test]
fn every_track_preset_builds_a_sane_spline() {
    for preset in TrackPreset::ALL {
        let track = TrackSpline::from_preset(preset);
        assert!(
            track.total_length > 60.0,
            "{preset:?} is only {:.1} m long",
            track.total_length
        );
        assert!(track.beads.len() > 100, "{preset:?} has no geometry");
        assert!(
            track.beads.iter().all(|b| b.position.is_finite() && b.curvature.is_finite()),
            "{preset:?} produced a non-finite bead"
        );
    }
}

#[test]
fn skyline_gauntlet_straight_runs_into_the_loop() {
    let track = TrackSpline::from_preset(TrackPreset::SkylineGauntlet);
    // The loop apex is the highest bead; the approach is the flat run before it.
    let (apex_index, apex) = track
        .beads
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.position.y.total_cmp(&b.1.position.y))
        .expect("Skyline Gauntlet has beads");
    assert!(apex.position.y > 4.0, "the loop is not vertical");
    let apex_distance = apex.distance;
    let approach: Vec<_> = track
        .beads
        .iter()
        .filter(|b| {
            let behind = apex_distance - b.distance;
            b.position.y < 0.9 && behind > 30.0 && behind < 60.0
        })
        .collect();
    let _ = apex_index;
    assert!(
        approach.len() >= 6,
        "the loop has no straight approach: {} beads",
        approach.len()
    );
    // The approach must contain a genuinely straight run, not just low beads.
    let straight_run = approach
        .iter()
        .filter(|b| b.curvature.abs() < 0.05)
        .count();
    assert!(
        straight_run >= 12,
        "the approach to the loop bends: only {straight_run} straight beads"
    );
}

#[test]
fn car_classes_are_unique_and_indexed() {
    let mut labels = std::collections::HashSet::new();
    for (i, class) in CarClass::ALL.iter().enumerate() {
        assert_eq!(class.index(), i, "{class:?} has a stale index");
        assert!(labels.insert(class.label()), "duplicate label for {class:?}");
        assert!(class.physics_preset().grip_coeff > 1.0, "{class:?} has no grip");
        let setup = RaceConfig::default();
        assert!(class.index() < setup.wing_flap.len(), "{class:?} index past wing_flap");
        assert!(class.index() < setup.front_flap.len(), "{class:?} index past front_flap");
    }
}

#[test]
fn custom_car_borrows_a_real_kit() {
    for kit in BodyKit::ALL {
        assert!(
            CarClass::ALL.contains(&kit.as_class()),
            "{kit:?} maps to a class outside ALL"
        );
    }
}
