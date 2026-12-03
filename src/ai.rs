use bevy::prelude::*;

use crate::car::{
    try_actuate_digital_lane_switch, CarPhysics, DeslotedState, DistanceOnTrack, SlotCar,
};
use crate::track::TrackSpline;
use crate::{RaceConfig, RaceLogger};

/// Behavioral profile governing cornering risk appetite and overtake aggression.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiPersonality {
    Aggressive,
    Conservative,
    Adaptive,
}

impl AiPersonality {
    pub fn label(self) -> &'static str {
        match self {
            AiPersonality::Aggressive => "Aggressive",
            AiPersonality::Conservative => "Conservative",
            AiPersonality::Adaptive => "Adaptive",
        }
    }

    pub fn base_risk(self) -> f32 {
        match self {
            AiPersonality::Aggressive => 0.88,
            AiPersonality::Conservative => 0.76,
            AiPersonality::Adaptive => 0.82,
        }
    }
}

/// Predictive AI controller that scans upcoming Beads without cheating.
#[derive(Component, Clone, Debug)]
pub struct AiDriver {
    pub personality: AiPersonality,
    pub base_risk: f32,
    pub effective_risk: f32,
    pub lookahead_distance: f32,
    pub target_speed: f32,
}

impl AiDriver {
    pub fn new(personality: AiPersonality) -> Self {
        Self {
            personality,
            base_risk: personality.base_risk(),
            effective_risk: personality.base_risk(),
            lookahead_distance: 24.0,
            target_speed: 20.0,
        }
    }
}

/// Computes the physics-derived safe cornering speed for a single Bead.
pub fn compute_safe_corner_speed(
    curvature: f32,
    tangent_y: f32,
    physics: &CarPhysics,
    risk_factor: f32,
) -> f32 {
    if curvature < 0.008 {
        return 34.0;
    }
    let cos_slope = (1.0 - tangent_y * tangent_y).max(0.2).sqrt();
    let critical_force = physics.critical_force(cos_slope, physics.speed);
    let crit_speed = (critical_force / (physics.mass * curvature.max(1e-4))).sqrt();
    let speed_factor = risk_factor.clamp(0.45, 0.95).sqrt();
    (crit_speed * speed_factor).clamp(4.2, 34.0)
}

/// Target speed that keeps a safe gap behind the car ahead.
pub fn follow_speed(gap_m: f32, ahead_speed: f32) -> f32 {
    if gap_m < 3.0 {
        (ahead_speed * 0.92).max(5.0)
    } else {
        (ahead_speed + (gap_m - 3.0) * 1.1).max(5.0)
    }
}

/// Evaluates upcoming Beads along the spline, adapts to race pressure, and avoids rear-end crashes.
pub fn ai_lookahead_system(
    time: Res<Time>,
    track: Res<TrackSpline>,
    config: Res<RaceConfig>,
    logger: Option<Res<RaceLogger>>,
    mut cars: Query<(
        Entity,
        &mut SlotCar,
        &mut CarPhysics,
        &DistanceOnTrack,
        &DeslotedState,
        Option<&mut AiDriver>,
    )>,
) {
    let dt = time.delta_secs();
    let len = track.total_length.max(1.0);

    // Snapshot all car positions (including desloted wrecks) for traffic and slipstream awareness.
    let traffic_snapshot: Vec<(Entity, usize, f32, f32)> = cars
        .iter()
        .map(|(e, c, p, dist, d, _)| {
            let effective_lane = if d.is_desloted {
                usize::from(d.lateral_offset >= 0.0)
            } else {
                c.lane
            };
            let effective_speed = if d.is_desloted { d.forward_speed } else { p.speed };
            (e, effective_lane, dist.distance, effective_speed)
        })
        .collect();

    let player_total_dist = cars
        .iter()
        .find(|(_, c, _, _, _, _)| c.is_player)
        .map(|(_, _, _, dist, _, _)| dist.total_distance)
        .unwrap_or(0.0);

    for (entity, mut car, mut physics, dist, deslot, ai_opt) in &mut cars {
        let Some(mut ai) = ai_opt else {
            continue;
        };
        car.lane_switch_cooldown = (car.lane_switch_cooldown - dt).max(0.0);

        if deslot.is_desloted {
            physics.throttle = 0.0;
            physics.brake = 0.0;
            continue;
        }

        // Modulate effective risk by configured difficulty and adaptive personality.
        let mut risk = ai.base_risk * config.ai_difficulty;
        if ai.personality == AiPersonality::Adaptive {
            let delta = player_total_dist - dist.total_distance;
            let pressure_adj = if delta > 5.0 {
                0.06
            } else if delta < -8.0 {
                -0.05
            } else {
                0.0
            };
            let deslot_penalty = (deslot.deslot_count as f32 * 0.035).min(0.10);
            risk = (risk + pressure_adj - deslot_penalty).clamp(0.55, 0.95);
        } else {
            risk = risk.clamp(0.55, 0.95);
        }
        ai.effective_risk = risk;

        // Look ahead proportionally to current speed.
        ai.lookahead_distance = (physics.speed * 1.65).clamp(16.0, 52.0);
        let braking_decel = 17.5; // Realistic braking budget accounting for ramp delay.

        let mut best_target_speed = 34.0_f32;

        let step_m = 0.5_f32;
        let steps = (ai.lookahead_distance / step_m).ceil() as usize;
        let lane_change_buffer =
            if (track.lane_offsets[car.target_lane] - car.lane_offset).abs() > 0.03 {
                0.008
            } else {
                0.0
            };

        for s in 0..=steps {
            let offset = s as f32 * step_m;
            let (_, future_bead) = track.sample_at_distance(dist.distance + offset);
            let safe_corner = compute_safe_corner_speed(
                future_bead.curvature + lane_change_buffer,
                future_bead.tangent.y,
                &physics,
                risk,
            );
            let effective_offset = (offset - physics.speed * 0.08).max(0.0);
            let allowed_here =
                (safe_corner * safe_corner + 2.0 * braking_decel * effective_offset).sqrt()
                    // A banked turn has a floor, not a ceiling: too slow and the car
                    // slides down the slope, so never plan below it.
                    .max(future_bead.bank_min_speed() * 1.1);

            if allowed_here < best_target_speed {
                best_target_speed = allowed_here;
            }
        }

        // Traffic management & opportunistic digital lane-change overtaking.
        let (bead_idx, current_bead) = track.sample_at_distance(dist.distance);
        let mut min_same_lane_gap = f32::MAX;
        let mut ahead_speed = best_target_speed;
        let mut other_lane_clear = true;

        for &(other_e, other_lane, other_d, other_spd) in &traffic_snapshot {
            if other_e == entity {
                continue;
            }
            let forward_gap = (other_d - dist.distance).rem_euclid(len);
            if other_lane == car.lane && forward_gap > 0.1 && forward_gap < 12.0 {
                if forward_gap < min_same_lane_gap {
                    min_same_lane_gap = forward_gap;
                    ahead_speed = other_spd;
                }
            } else if other_lane != car.lane && (forward_gap < 4.0 || (len - forward_gap) < 3.0) {
                other_lane_clear = false;
            }
        }

        if min_same_lane_gap < 12.0 {
            let wants_overtake = best_target_speed > ahead_speed + 1.2;
            // Respect the car ahead at every distance inside the radar range, not only when
            // the gap is already small: this is what prevents the high-speed rear-end taps.
            best_target_speed =
                best_target_speed.min(follow_speed(min_same_lane_gap, ahead_speed));
            if car.lane_switch_cooldown <= 0.0
                && other_lane_clear
                && wants_overtake
                && track.next_gate_ahead(dist.distance, 20.0).is_some()
            {
                car.pending_lane_switch = Some(1 - car.lane);
            }
        } else {
            car.pending_lane_switch = None;
        }

        if let Some((from_lane, to_lane)) = try_actuate_digital_lane_switch(&mut car, &current_bead)
        {
            car.lane_switch_cooldown = 0.85;
            if let Some(log) = &logger {
                log.log(format!(
                    "[LC_SWITCH] {}({}) AI solenoid flipped lane {} -> {} at dist={:.1}m (bead {}) spd={:.1}m/s",
                    car.name,
                    car.car_class.label(),
                    from_lane + 1,
                    to_lane + 1,
                    dist.distance,
                    bead_idx,
                    physics.speed
                ));
            }
        }

        ai.target_speed = best_target_speed;

        // Convert speed error into proportional throttle and braking commands.
        let speed_err = ai.target_speed - physics.speed;
        let (desired_throttle, desired_brake) = if speed_err > 0.25 {
            ((speed_err * 0.42).clamp(0.12, 1.0), 0.0)
        } else if speed_err > -0.15 {
            (0.10, 0.0)
        } else {
            (0.0, ((-speed_err - 0.10) * 0.55).clamp(0.05, 1.0))
        };

        let throttle_resp = (dt * 12.0).min(1.0);
        let brake_resp = (dt * 22.0).min(1.0);
        physics.throttle += (desired_throttle - physics.throttle) * throttle_resp;
        physics.brake += (desired_brake - physics.brake) * brake_resp;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn higher_curvature_reduces_safe_corner_speed() {
        let physics = CarPhysics::default();
        let mild = compute_safe_corner_speed(0.03, 0.0, &physics, 0.88);
        let sharp = compute_safe_corner_speed(0.14, 0.0, &physics, 0.88);
        assert!(
            sharp < mild,
            "Sharp corner ({sharp}) must require lower speed than mild corner ({mild})"
        );
    }

    #[test]
    fn aggressive_ai_targets_higher_speed_than_conservative() {
        let physics = CarPhysics::default();
        let agg = compute_safe_corner_speed(
            0.10,
            0.0,
            &physics,
            AiPersonality::Aggressive.base_risk(),
        );
        let con = compute_safe_corner_speed(
            0.10,
            0.0,
            &physics,
            AiPersonality::Conservative.base_risk(),
        );
        assert!(agg > con);
    }

    #[test]
    fn ai_lookahead_system_runs_without_query_conflict() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<TrackSpline>()
            .init_resource::<RaceConfig>()
            .add_systems(Update, ai_lookahead_system);

        app.update();
    }

    #[test]
    fn ai_cars_stay_on_track_across_high_difficulty_laps() {
        use std::time::Duration;
        use bevy::time::TimeUpdateStrategy;
        use crate::physics::{deslot_recovery_system, slot_physics_system};
        use crate::track::TrackPreset;

        let personalities = [
            (1, "Aggressive AI", 0, AiPersonality::Aggressive),
            (2, "Conservative AI", 1, AiPersonality::Conservative),
            (3, "Adaptive AI", 0, AiPersonality::Adaptive),
        ];

        for preset in TrackPreset::ALL {
            let track = TrackSpline::from_preset(preset);
            let mut app = App::new();
            app.add_plugins(bevy::time::TimePlugin)
                .insert_resource(TimeUpdateStrategy::ManualDuration(
                    Duration::from_secs_f64(1.0 / 60.0),
                ))
                .insert_resource(track.clone())
                .insert_resource(RaceConfig {
                    track_preset: preset,
                    ai_difficulty: 1.05,
                    ..Default::default()
                })
                .add_systems(
                    Update,
                    (
                        ai_lookahead_system,
                        slot_physics_system,
                        deslot_recovery_system,
                    )
                        .chain(),
                );

            let mut entities = Vec::new();
            for (id, name, lane, personality) in personalities {
                let e = app
                    .world_mut()
                    .spawn((
                        Transform::default(),
                        SlotCar {
                            id,
                            name: name.to_string(),
                            color: Color::WHITE,
                            car_class: crate::car::CarClass::Gt3Pro,
                            tire_compound: crate::car::TireCompound::SlotItF22Medium,
                            is_player: false,
                            lane,
                            target_lane: lane,
                            pending_lane_switch: None,
                            lane_offset: track.lane_offsets[lane],
                            lane_switch_cooldown: 0.0,
                            slip_angle_deg: 0.0,
                            collision_cooldown: 0.0,
                            collision_count: 0,
                        },
                        CarPhysics::default(),
                        DistanceOnTrack::new(0.0),
                        DeslotedState::default(),
                        AiDriver::new(personality),
                    ))
                    .id();
                entities.push(e);
            }

            // Prime Time resource then simulate 900 frames (15s at 60 FPS).
            for _ in 0..901 {
                app.update();
            }

            for e in entities {
                let dist = app.world().get::<DistanceOnTrack>(e).unwrap();
                let deslot = app.world().get::<DeslotedState>(e).unwrap();
                let car = app.world().get::<SlotCar>(e).unwrap();
                assert_eq!(
                    deslot.deslot_count, 0,
                    "{} desloted {} times on {:?} during 15s simulation",
                    car.name, deslot.deslot_count, preset
                );
                assert!(
                    dist.total_distance > 120.0,
                    "{} only covered {:.1}m on {:?}",
                    car.name,
                    dist.total_distance,
                    preset
                );
            }
        }
    }

    #[test]
    fn ai_oval_cornering_speed_scales_with_sqrt_risk_budget() {
        let physics = CarPhysics::default();
        let oval_speed = compute_safe_corner_speed(0.08, 0.0, &physics, 0.69);
        assert!(
            oval_speed >= 20.0,
            "AI cornering speed on curv=0.08 with 0.69 risk budget should be >= 20.0 m/s, got {oval_speed:.2}"
        );
    }

    #[test]
    fn follow_speed_keeps_a_safe_gap() {
        assert!(follow_speed(1.5, 20.0) < 20.0);
        assert_eq!(follow_speed(3.0, 20.0), 20.0);
        assert!(follow_speed(10.0, 20.0) > 20.0);
        assert!(follow_speed(0.0, 0.0) >= 5.0);
    }
}
