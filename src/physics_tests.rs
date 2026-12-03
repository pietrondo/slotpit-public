#![allow(clippy::field_reassign_with_default)]

use super::*;

#[test]
fn high_speed_on_curved_bead_exceeds_deslot_threshold() {
    let physics = CarPhysics::default();
    let (_, _, safe_ratio) = calculate_forces(10.0, 0.12, 0.0, false, 0.0, &physics);
    let (_, _, deslot_ratio) = calculate_forces(26.0, 0.12, 0.0, false, 0.0, &physics);

    assert!(
        safe_ratio < 1.0,
        "Slow cornering should stay locked in slot, got {safe_ratio}"
    );
    assert!(
        deslot_ratio > 1.0,
        "Overspeeding on sharp corner must exceed 1.0 risk ratio, got {deslot_ratio}"
    );
}

#[test]
fn low_and_moderate_speeds_never_exceed_deslot_threshold_on_any_track() {
    use crate::track::{TrackPreset, TrackSpline};

    let physics = CarPhysics::default();
    for preset in TrackPreset::ALL {
        let track = TrackSpline::from_preset(preset);
        for bead in &track.beads {
            let (_, _, ratio) =
                calculate_forces(15.0, bead.curvature, bead.tangent.y, true, bead.bank, &physics);
            assert!(
                ratio < 1.0,
                "{preset:?} exceeded deslot threshold at 15 m/s (curv {:.4}, ratio {ratio:.2})",
                bead.curvature
            );
        }
    }
}

#[test]
fn deslot_skids_along_track_surface_without_vertical_catapult() {
    use std::time::Duration;
    use bevy::time::{TimePlugin, TimeUpdateStrategy};
    use crate::track::{TrackPreset, TrackSpline};

    // Stretch-proof: the sharpest corner of every circuit, not one fixed track.
    let mut track = TrackSpline::from_preset(TrackPreset::FigureEightOverpass);
    let mut sharp_bead = track.beads[0];
    for preset in TrackPreset::ALL {
        let candidate = TrackSpline::from_preset(preset);
        let Some((_, bead)) = candidate
            .beads
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.curvature.total_cmp(&b.1.curvature))
        else {
            continue;
        };
        if bead.curvature > sharp_bead.curvature {
            sharp_bead = *bead;
            track = candidate;
        }
    }
    let start_dist = (sharp_bead.distance - 1.5).rem_euclid(track.total_length);
    let (_, start_bead) = track.sample_at_distance(start_dist);

    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f64(1.0 / 60.0),
        ))
        .insert_resource(track.clone())
        .insert_resource(RaceConfig::default())
        .add_systems(Update, (slot_physics_system, deslot_recovery_system).chain());

    let mut phys = CarPhysics::default();
    phys.speed = 34.0;
    phys.throttle = 1.0;

    let dist = DistanceOnTrack::new(start_dist);

    let car_entity = app
        .world_mut()
        .spawn((
            Transform::from_translation(
                track.lane_world_position(&start_bead, track.lane_offsets[0])
                    + start_bead.normal * 0.16,
            ),
            SlotCar {
                id: 0,
                name: "Test GT".to_string(),
                color: Color::WHITE,
                car_class: crate::car::CarClass::Gt3Pro,
                tire_compound: crate::car::TireCompound::SlotItF22Medium,
                is_player: true,
                lane: 0,
                target_lane: 0,
                pending_lane_switch: None,
                lane_offset: track.lane_offsets[0],
                lane_switch_cooldown: 0.0,
                slip_angle_deg: 0.0,
                collision_cooldown: 0.0,
                collision_count: 0,
            },
            phys,
            dist,
            DeslotedState::default(),
        ))
        .id();

    let mut max_height_above_track = 0.0_f32;
    let mut ever_desloted = false;

    for _ in 0..45 {
        app.update();
        let world = app.world();
        let tf = world.get::<Transform>(car_entity).unwrap();
        let d = world.get::<DistanceOnTrack>(car_entity).unwrap();
        let deslot = world.get::<DeslotedState>(car_entity).unwrap();
        if deslot.is_desloted {
            ever_desloted = true;
        }
        let (_, current_bead) = track.sample_at_distance(d.distance);
        let lat = if deslot.is_desloted {
            deslot.lateral_offset
        } else {
            track.lane_offsets[0]
        };
        let surface_pt = track.lane_world_position(&current_bead, lat);
        let height_above = (tf.translation - surface_pt).dot(current_bead.normal);
        max_height_above_track = max_height_above_track.max(height_above);
    }

    assert!(ever_desloted, "Car at 34 m/s on sharpest corner should deslot");
    assert!(
        max_height_above_track <= 0.20,
        "Car jumped {max_height_above_track:.2}m above banked track surface during deslot"
    );
}

#[test]
fn car_to_car_rear_bump_transfers_speed_and_prevents_overlap() {
    use std::time::Duration;
    use bevy::time::{TimePlugin, TimeUpdateStrategy};
    use crate::track::{TrackPreset, TrackSpline};

    let track = TrackSpline::from_preset(TrackPreset::TechnicalGrandPrix);
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f64(1.0 / 60.0),
        ))
        .insert_resource(track.clone())
        .add_systems(Update, car_collision_system);

    let mut fast_phys = CarPhysics::default();
    fast_phys.speed = 24.0;
    let trailer = app
        .world_mut()
        .spawn((
            SlotCar {
                id: 0,
                name: "Trailer".to_string(),
                color: Color::WHITE,
                car_class: crate::car::CarClass::Gt3Pro,
                tire_compound: crate::car::TireCompound::SlotItF22Medium,
                is_player: true,
                lane: 0,
                target_lane: 0,
                pending_lane_switch: None,
                lane_offset: track.lane_offsets[0],
                lane_switch_cooldown: 0.0,
                slip_angle_deg: 0.0,
                collision_cooldown: 0.0,
                collision_count: 0,
            },
            fast_phys,
            DistanceOnTrack::new(10.0),
            DeslotedState::default(),
        ))
        .id();

    let mut slow_phys = CarPhysics::default();
    slow_phys.speed = 14.0;
    let leader = app
        .world_mut()
        .spawn((
            SlotCar {
                id: 1,
                name: "Leader".to_string(),
                color: Color::WHITE,
                car_class: crate::car::CarClass::Lmp1Prototype,
                tire_compound: crate::car::TireCompound::SlotItF22Medium,
                is_player: false,
                lane: 0,
                target_lane: 0,
                pending_lane_switch: None,
                lane_offset: track.lane_offsets[0],
                lane_switch_cooldown: 0.0,
                slip_angle_deg: 0.0,
                collision_cooldown: 0.0,
                collision_count: 0,
            },
            slow_phys,
            DistanceOnTrack::new(10.9),
            DeslotedState::default(),
        ))
        .id();

    // Prime TimePlugin then step collision system.
    app.update();
    app.update();

    let t_phys = app.world().get::<CarPhysics>(trailer).unwrap();
    let l_phys = app.world().get::<CarPhysics>(leader).unwrap();
    let t_dist = app.world().get::<DistanceOnTrack>(trailer).unwrap();
    let l_dist = app.world().get::<DistanceOnTrack>(leader).unwrap();
    let t_car = app.world().get::<SlotCar>(trailer).unwrap();

    let gap = (l_dist.distance - t_dist.distance).rem_euclid(track.total_length);
    assert!(t_phys.speed < 24.0, "Trailing car must slow down on bump");
    assert!(l_phys.speed > 14.0, "Leading car must gain momentum on bump");
    assert!(gap >= 1.35, "Cars must not overlap after bump, gap={gap:.2}");
    assert!(t_car.collision_count >= 1);
}

#[test]
fn tournament_scoring_awards_position_fastest_lap_and_clean_bonus() {
    assert_eq!(crate::compute_round_points(0, true, 0, 0), 30);
    assert_eq!(crate::compute_round_points(1, false, 1, 0), 18);
    assert_eq!(crate::compute_round_points(2, false, 0, 0), 18);
    assert_eq!(crate::compute_round_points(3, true, 0, 2), 14);
}

#[test]
fn finished_car_locks_race_position_and_cannot_be_demoted() {
    let mut app = App::new();
    app.add_systems(Update, race_standings_system);

    let mut d_leader = DistanceOnTrack::new(0.0);
    d_leader.total_distance = 820.0;
    d_leader.finished = true;
    d_leader.finish_rank = Some(1);

    let mut d_p2 = DistanceOnTrack::new(0.0);
    d_p2.total_distance = 805.0;
    d_p2.finished = true;
    d_p2.finish_rank = Some(2);

    // Unfinished car continues accumulating more total_distance after P2 finished.
    let mut d_p3 = DistanceOnTrack::new(0.0);
    d_p3.total_distance = 815.0;
    d_p3.finished = false;
    d_p3.finish_rank = None;

    let e1 = app.world_mut().spawn((CarPhysics::default(), d_leader)).id();
    let e2 = app.world_mut().spawn((CarPhysics::default(), d_p2)).id();
    let e3 = app.world_mut().spawn((CarPhysics::default(), d_p3)).id();

    app.update();

    assert_eq!(app.world().get::<DistanceOnTrack>(e1).unwrap().race_position, 1);
    assert_eq!(app.world().get::<DistanceOnTrack>(e2).unwrap().race_position, 2);
    assert_eq!(app.world().get::<DistanceOnTrack>(e3).unwrap().race_position, 3);
}

#[test]
fn mild_drift_zone_scrubs_speed_without_desloting() {
    use std::time::Duration;
    use bevy::time::{TimePlugin, TimeUpdateStrategy};
    use crate::track::{TrackPreset, TrackSpline};

    let track = TrackSpline::from_preset(TrackPreset::TechnicalGrandPrix);
    let (_, sharp_bead) = track
        .beads
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.curvature.total_cmp(&b.1.curvature))
        .unwrap();

    let mut phys = CarPhysics::default();
    // Choose a speed right in the controllable 1.00..=1.16 drift band (~1.10 risk_ratio).
    let (_, crit, _) = calculate_forces(20.0, sharp_bead.curvature, sharp_bead.tangent.y, false, sharp_bead.bank, &phys);
    let drift_speed = (1.10 * crit / (phys.mass * sharp_bead.curvature.max(1e-4))).sqrt();
    phys.speed = drift_speed;
    phys.throttle = 0.38;

    let dist = DistanceOnTrack::new((sharp_bead.distance - 1.0).rem_euclid(track.total_length));
    let (_, start_bead) = track.sample_at_distance(dist.distance);

    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f64(1.0 / 60.0),
        ))
        .insert_resource(track.clone())
        .insert_resource(RaceConfig::default())
        .add_systems(Update, (slot_physics_system, deslot_recovery_system).chain());

    let car_entity = app
        .world_mut()
        .spawn((
            Transform::from_translation(
                track.lane_world_position(&start_bead, track.lane_offsets[0])
                    + start_bead.normal * 0.16,
            ),
            SlotCar {
                id: 0,
                name: "Drift Test".to_string(),
                color: Color::WHITE,
                car_class: crate::car::CarClass::Gt3Pro,
                tire_compound: crate::car::TireCompound::SlotItF22Medium,
                is_player: true,
                lane: 0,
                target_lane: 0,
                pending_lane_switch: None,
                lane_offset: track.lane_offsets[0],
                lane_switch_cooldown: 0.0,
                slip_angle_deg: 0.0,
                collision_cooldown: 0.0,
                collision_count: 0,
            },
            phys,
            dist,
            DeslotedState::default(),
        ))
        .id();

    for _ in 0..30 {
        app.update();
    }

    let deslot = app.world().get::<DeslotedState>(car_entity).unwrap();
    let after_phys = app.world().get::<CarPhysics>(car_entity).unwrap();
    assert_eq!(
        deslot.deslot_count, 0,
        "Controlled tail-out drift around 1.10x risk must not trigger a corner-exit deslot"
    );
    assert!(
        after_phys.over_limit_timer <= 1e-4,
        "over_limit_timer should stay clear below 1.16x risk (got {})",
        after_phys.over_limit_timer
    );
}

#[test]
fn full_throttle_into_corner_without_lifting_causes_deslot() {
    use std::time::Duration;
    use bevy::time::{TimePlugin, TimeUpdateStrategy};
    use crate::track::{TrackPreset, TrackSpline};

    // Stretch-proof: take the sharpest corner of every circuit, not one fixed track.
    let mut track = TrackSpline::from_preset(TrackPreset::FigureEightOverpass);
    let mut sharp_bead = track.beads[0];
    for preset in TrackPreset::ALL {
        let candidate = TrackSpline::from_preset(preset);
        let Some((_, bead)) = candidate
            .beads
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.curvature.total_cmp(&b.1.curvature))
        else {
            continue;
        };
        if bead.curvature > sharp_bead.curvature {
            sharp_bead = *bead;
            track = candidate;
        }
    }

    let mut phys = CarPhysics::default();
    phys.speed = 30.5;
    phys.throttle = 1.0;

    let dist = DistanceOnTrack::new((sharp_bead.distance - 6.0).rem_euclid(track.total_length));
    let (_, start_bead) = track.sample_at_distance(dist.distance);

    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f64(1.0 / 60.0),
        ))
        .insert_resource(track.clone())
        .insert_resource(RaceConfig::default())
        .add_systems(Update, (slot_physics_system, deslot_recovery_system).chain());

    let car_entity = app
        .world_mut()
        .spawn((
            Transform::from_translation(
                track.lane_world_position(&start_bead, track.lane_offsets[0])
                    + start_bead.normal * 0.16,
            ),
            SlotCar {
                id: 0,
                name: "Full Throttle Test".to_string(),
                color: Color::WHITE,
                car_class: crate::car::CarClass::Gt3Pro,
                tire_compound: crate::car::TireCompound::SlotItF22Medium,
                is_player: true,
                lane: 0,
                target_lane: 0,
                pending_lane_switch: None,
                lane_offset: track.lane_offsets[0],
                lane_switch_cooldown: 0.0,
                slip_angle_deg: 0.0,
                collision_cooldown: 0.0,
                collision_count: 0,
            },
            phys,
            dist,
            DeslotedState::default(),
        ))
        .id();

    for _ in 0..45 {
        app.update();
    }

    let deslot = app.world().get::<DeslotedState>(car_entity).unwrap();
    assert!(
        deslot.deslot_count >= 1,
        "Holding 100% full throttle into a corner at 28.5 m/s must trigger a power-oversteer deslot"
    );
}

#[test]
fn side_by_side_rub_sends_each_car_back_to_its_own_lane() {
    use std::time::Duration;
    use bevy::time::{TimePlugin, TimeUpdateStrategy};
    use crate::track::{TrackPreset, TrackSpline};

    let track = TrackSpline::from_preset(TrackPreset::TechnicalGrandPrix);
    let mut app = App::new();
    app.add_plugins(TimePlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f64(1.0 / 60.0),
        ))
        .insert_resource(track.clone())
        .add_systems(Update, car_collision_system);

    let make_car = |lane: usize, offset: f32, dist: f32| {
        (
            SlotCar {
                id: lane as u8,
                name: format!("Car {lane}"),
                color: Color::WHITE,
                car_class: crate::car::CarClass::Gt3Pro,
                tire_compound: crate::car::TireCompound::SlotItF22Medium,
                is_player: lane == 0,
                lane,
                target_lane: 0,
                pending_lane_switch: None,
                lane_offset: offset,
                lane_switch_cooldown: 0.0,
                slip_angle_deg: 0.0,
                collision_cooldown: 0.0,
                collision_count: 0,
            },
            CarPhysics::default(),
            DistanceOnTrack::new(dist),
            DeslotedState::default(),
        )
    };

    // Car 0 sits in lane 0; car 1 is still sliding from lane 1 into lane 0.
    let car_a = app.world_mut().spawn(make_car(0, track.lane_offsets[0], 10.0)).id();
    let car_b = app.world_mut().spawn(make_car(1, 0.10, 10.5)).id();

    app.update();
    app.update();

    let a = app.world().get::<SlotCar>(car_a).unwrap();
    let b = app.world().get::<SlotCar>(car_b).unwrap();
    assert_eq!(a.lane, 0, "Car already in lane 0 must stay in lane 0");
    assert_eq!(b.lane, 1, "Rejected lane change must return to lane 1");
    assert!(
        a.collision_count + b.collision_count >= 1,
        "Door rub must count as a collision"
    );
}

#[test]
fn centred_landing_is_clean() {
    assert!(!landing_misses(0.0, 0.0, 1.6));
    assert!(!landing_misses(0.2, -0.2, 1.6));
}

#[test]
fn outside_the_rails_is_a_crash() {
    let limit = landing_limit(1.6);
    assert!(landing_misses(limit + 0.1, 0.0, 1.6));
}

#[test]
fn a_short_jump_crashes_even_if_centred() {
    assert!(landing_misses(0.0, -0.9, 1.6));
}

#[test]
fn narrow_tracks_keep_a_usable_limit() {
    assert!(landing_limit(0.4) >= 0.35);
}
