use bevy::prelude::*;

use crate::car::{Airborne, CarPhysics, DeslotedState, DistanceOnTrack, SlotCar};

#[path = "physics_race.rs"]
mod physics_race;

pub use physics_race::*;
use physics_race::{landing_limit, landing_misses};
use crate::track::TrackSpline;
use crate::{RaceConfig, RaceLogger};

/// Gravity while the car is flying. Scaled up from 9.81 so a ramp at race speed
/// clears roughly 20 m instead of half the circuit.
/// Entry speed above which a ramp cannot be landed on the ribbon.
const JUMP_SAFE_SPEED: f32 = 25.0;
const JUMP_GRAVITY: f32 = 26.0;
/// Crest acceleration (m/s²) the guide needs before the car leaves the slot.
const JUMP_LAUNCH_ACCEL: f32 = 55.0;

/// Computes `(centrifugal_force, critical_retention_force, risk_ratio)` from Bead geometry.
pub fn calculate_forces(
    speed: f32,
    curvature: f32,
    tangent_y: f32,
    lane_changing: bool,
    bank: f32,
    physics: &CarPhysics,
) -> (f32, f32, f32) {
    let cos_slope = (1.0 - tangent_y * tangent_y).max(0.2).sqrt();
    // A banked ribbon carries part of the cornering load: the surface leans into
    // the turn, so the same car can hold a much faster line.
    let bank_support = if bank > 0.05 {
        physics.mass * 9.81 * bank.tan()
    } else {
        0.0
    };
    let critical_force =
        physics.critical_force(cos_slope, speed) / bank.cos().max(0.4) + bank_support;

    let lane_change_penalty = if lane_changing { 0.007 } else { 0.0 };
    let effective_curvature = curvature + lane_change_penalty;
    let centrifugal_force = physics.mass * speed * speed * effective_curvature;
    let risk_ratio = centrifugal_force / critical_force;

    (centrifugal_force, critical_force, risk_ratio)
}


/// Simulates slot-constrained propulsion, slipstream, lap timing, and centrifugal desloting.
pub fn slot_physics_system(
    mut commands: Commands,
    time: Res<Time>,
    track: Res<TrackSpline>,
    config: Res<RaceConfig>,
    countdown: Option<Res<crate::RaceStartCountdown>>,
    logger: Option<Res<RaceLogger>>,
    mut query: Query<(
        Entity,
        &mut Transform,
        &mut SlotCar,
        &mut CarPhysics,
        &mut DistanceOnTrack,
        &mut DeslotedState,
        Option<&mut Airborne>,
    )>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt <= 0.0 {
        return;
    }

    let track_len = track.total_length.max(1.0);
    let grid_hold = countdown.as_ref().is_some_and(|c| c.remaining > 0.0);
    let mut finished_count = query
        .iter()
        .filter(|(_, _, _, _, d, _, _)| d.finished)
        .count();

    // Snapshot positions to calculate aerodynamic slipstream drafting.
    let car_positions: Vec<(Entity, usize, f32, bool)> = query
        .iter()
        .map(|(e, _, c, _, d, deslot, _)| (e, c.lane, d.distance, deslot.is_desloted))
        .collect();

    for (
        entity,
        mut transform,
        mut car,
        mut physics,
        mut dist,
        mut deslot,
        mut airborne,
    ) in &mut query
    {
        if grid_hold {
            physics.speed = 0.0;
            dist.current_lap_time = 0.0;
            let (_, grid_bead) = track.sample_at_distance(dist.distance);
            let pos = track.lane_world_position(&grid_bead, car.lane_offset) + grid_bead.normal * 0.16;
            transform.translation = pos;
            transform.rotation = Transform::from_translation(pos)
                .looking_to(grid_bead.tangent, grid_bead.normal)
                .rotation;
            continue;
        }

        if dist.finished {
            // Smooth post-finish cool-down lap cruise; immune to desloting.
            deslot.is_desloted = false;
            let target_cool = 14.5_f32;
            physics.speed += (target_cool - physics.speed) * (dt * 4.0).min(1.0);
            physics.throttle = 0.25;
            physics.brake = 0.0;
            physics.risk_ratio = 0.22;
            physics.over_limit_timer = 0.0;
            car.slip_angle_deg = 0.0;

            let cool_ds = physics.speed * dt;
            dist.distance = (dist.distance + cool_ds).rem_euclid(track_len);
            let desired_offset = track.lane_offsets[car.target_lane];
            car.lane_offset += (desired_offset - car.lane_offset) * (dt * 6.0).min(1.0);

            let (_, cool_bead) = track.sample_at_distance(dist.distance);
            let pos = track.lane_world_position(&cool_bead, car.lane_offset) + cool_bead.normal * 0.16;
            transform.translation = pos;
            transform.rotation = Transform::from_translation(pos)
                .looking_to(cool_bead.tangent, cool_bead.normal)
                .rotation;
            continue;
        }

        dist.current_lap_time += dt;

        // Airborne: ballistic flight over a ramp, no guide, no lateral grip.
        if let Some(air) = airborne.as_mut() {
            air.timer += dt;
            air.velocity += Vec3::NEG_Y * (JUMP_GRAVITY * dt);
            transform.translation += air.velocity * dt;

            let (_, air_bead) = track.sample_at_distance(dist.distance);
            let along = air.velocity.dot(air_bead.tangent).max(0.0);
            if let Some(completed) = advance_distance(
                &mut dist,
                along * dt,
                track_len,
                config.total_laps,
                &mut finished_count,
            ) {
                log_completed_lap(
                    logger.as_deref(),
                    &car,
                    &physics,
                    &dist,
                    &deslot,
                    completed,
                    false,
                );
            }
            transform.rotation = Transform::from_translation(transform.translation)
                .looking_to(air_bead.tangent, air_bead.normal)
                .rotation;
            car.slip_angle_deg = 0.0;
            physics.speed = along;
            physics.risk_ratio = 0.0;
            physics.g_force = 0.0;
            physics.over_limit_timer = 0.0;

            // Land once the chassis drops back onto the ribbon, or after a long flight.
            let surface =
                track.lane_world_position(&air_bead, car.lane_offset) + air_bead.normal * 0.16;
            let height = (transform.translation - surface).dot(air_bead.normal);
            let falling = air.velocity.dot(air_bead.normal) <= 0.0;
            let landed = (height <= 0.05 && falling) || air.timer > 2.6;
            // Where the wheels would touch down, compared with the ribbon itself.
            let side_axis = air_bead.tangent.cross(air_bead.normal).normalize_or_zero();
            let sideways = (transform.translation - surface).dot(side_axis).abs();
            let limit = landing_limit(air_bead.width);
            if landed && landing_misses(sideways, height, air_bead.width) {
                // Misses the slot: it drops to the ground and waits for the helicopter.
                deslot.is_desloted = true;
                deslot.crashed = true;
                deslot.timer = 0.0;
                deslot.rescue_t = 0.0;
                deslot.crash_from = transform.translation;
                deslot.recover_distance = dist.distance;
                deslot.forward_speed = 0.0;
                deslot.lateral_offset = 0.0;
                deslot.lateral_speed = 0.0;
                deslot.yaw_angle = 0.0;
                deslot.yaw_rate = 0.0;
                physics.speed = 0.0;
                physics.risk_ratio = 0.0;
                commands.entity(entity).remove::<Airborne>();
                if let Some(log) = &logger {
                    log.log(format!(
                        "[CRASH] {}({}) air={:.2}s off={:.2}m limit={:.2} height={:.2}",
                        car.name,
                        car.car_class.label(),
                        air.timer,
                        sideways,
                        limit,
                        height
                    ));
                }
                continue;
            }
            if landed {
                transform.translation = surface;
                // Tyres scrub a little on touchdown.
                physics.speed =
                    (air.velocity.dot(air_bead.tangent).max(0.0) * 0.92).clamp(0.0, 36.0);
                let airtime = air.timer;
                let flight = (dist.distance - air.launched_from).rem_euclid(track_len);
                commands.entity(entity).remove::<Airborne>();
                if let Some(log) = &logger {
                    log.log(format!(
                        "[LAND] {}({}) air={:.2}s flight={:.1}m spd={:.1}m/s",
                        car.name,
                        car.car_class.label(),
                        airtime,
                        flight,
                        physics.speed
                    ));
                }
            }
            continue;
        }

        if deslot.is_desloted {
            // Crashed cars belong to the rescue sequence: the helicopter owns their
            // transform, and `recover_distance` may differ from where they fell.
            if deslot.crashed {
                continue;
            }
            // Barrier-aligned 2.5D spin-out skid along the track surface (no backward teleporting).
            let skid_ds = deslot.forward_speed * dt;
            if let Some(completed) =
                advance_distance(&mut dist, skid_ds, track_len, config.total_laps, &mut finished_count)
            {
                log_completed_lap(
                    logger.as_deref(),
                    &car,
                    &physics,
                    &dist,
                    &deslot,
                    completed,
                    true,
                );
            }
            deslot.forward_speed = (deslot.forward_speed - 18.0 * dt).max(0.0);
            deslot.lateral_offset += deslot.lateral_speed * dt;
            // The guardrail is the end of the world for a slot car: clamp the skid to the
            // barrier width instead of letting the body slide through it.
            let (_, rail_bead) = track.sample_at_distance(dist.distance);
            let rail = (rail_bead.width * 0.5 - 0.18).max(0.45);
            if deslot.lateral_offset.abs() > rail {
                deslot.lateral_offset = deslot.lateral_offset.clamp(-rail, rail);
                deslot.lateral_speed *= -0.18;
                deslot.yaw_rate *= 0.45;
                // Align chassis along the guardrail while scraping.
                deslot.yaw_angle *= 1.0 - (4.5 * dt).min(0.4);
            }
            deslot.lateral_speed *= (1.0 - 4.0 * dt).max(0.0);
            deslot.yaw_rate *= (1.0 - 3.6 * dt).max(0.0);
            deslot.yaw_angle = (deslot.yaw_angle + deslot.yaw_rate * dt).clamp(-0.82, 0.82);

            let (_, skid_bead) = track.sample_at_distance(dist.distance);
            let pos = track.lane_world_position(&skid_bead, deslot.lateral_offset)
                + skid_bead.normal * 0.16;
            let base_rot = Transform::from_translation(pos)
                .looking_to(skid_bead.tangent, skid_bead.normal)
                .rotation;
            transform.translation = pos;
            transform.rotation = base_rot * Quat::from_axis_angle(Vec3::Y, deslot.yaw_angle);

            physics.speed = deslot.forward_speed;
            physics.risk_ratio = 0.0;
            physics.g_force = 0.0;
            physics.over_limit_timer = 0.0;
            car.slip_angle_deg = deslot.yaw_angle.to_degrees();
            continue;
        }

        let (bead_idx, bead) = track.sample_at_distance(dist.distance);

        // Check drafting slipstream behind another car in the same lane within 6.5m.
        let mut slipstream = 0.0_f32;
        for &(other_e, other_lane, other_d, other_desloted) in &car_positions {
            if other_e == entity || other_desloted || other_lane != car.lane {
                continue;
            }
            let gap = (other_d - dist.distance).rem_euclid(track_len);
            if gap > 0.6 && gap < 6.5 {
                let strength = (1.0 - gap / 6.5) * 0.11;
                slipstream = slipstream.max(strength);
            }
        }
        physics.slipstream_factor = slipstream;

        // Longitudinal force balance along the slot tangent.
        let motor_force =
            physics.throttle * physics.max_motor_force * (1.0 + physics.slipstream_factor);
        let brake_force = physics.brake * physics.max_motor_force * 1.65;
        let engine_brake_force = if physics.throttle < 0.12 && physics.speed > 0.5 {
            (1.0 - physics.throttle / 0.12) * 1.35
        } else {
            0.0
        };
        let drag_force = physics.drag_coeff * physics.speed * physics.speed
            + physics.aero_drag_at(physics.speed);
        let rolling_force = if physics.speed > 0.02 {
            physics.rolling_resistance
        } else {
            0.0
        };
        let slope_force = -physics.mass * 9.81 * bead.tangent.y;

        let (_, _, pre_risk) = calculate_forces(
            physics.speed,
            bead.curvature,
            bead.tangent.y,
            false,
            bead.bank,
            &physics,
        );
        // On-throttle rear wheelspin scrubs little speed; lifting off throttle engages strong tire + back-EMF scrub.
        let throttle_scrub_factor = 1.0 - physics.throttle.clamp(0.0, 1.0) * 0.68;
        let corner_scrub_force = if pre_risk > 0.68 {
            (pre_risk - 0.68).powf(1.40) * 8.6 * throttle_scrub_factor * physics.scrub_mult
        } else {
            0.0
        };

        let net_force = motor_force
            - brake_force
            - engine_brake_force
            - corner_scrub_force
            - drag_force
            - rolling_force
            + slope_force;
        let accel = net_force / physics.mass;
        physics.longitudinal_accel = accel;
        physics.speed = (physics.speed + accel * dt).clamp(0.0, 36.0);
        if physics.speed > physics.max_speed_achieved {
            physics.max_speed_achieved = physics.speed;
        }

        // Advance distance along spline and detect lap crossings (also while skidding).
        let ds = physics.speed * dt;
        if let Some(completed) =
            advance_distance(&mut dist, ds, track_len, config.total_laps, &mut finished_count)
        {
            log_completed_lap(
                logger.as_deref(),
                &car,
                &physics,
                &dist,
                &deslot,
                completed,
                false,
            );
        }

        // Crest launch: when the ribbon bends away faster than gravity can follow, the car
        // takes off. Required centripetal acceleration v^2*k is checked against the hold limit.
        let (_, crest_ahead) = track.sample_at_distance(dist.distance + 1.0);
        let (_, crest_behind) = track.sample_at_distance(dist.distance - 1.0);
        let vertical_curv =
            -((crest_ahead.tangent - crest_behind.tangent) / 2.0).dot(bead.normal);
        if bead.normal.y > 0.55
            && physics.speed > 8.0
            && physics.speed * physics.speed * vertical_curv > JUMP_LAUNCH_ACCEL
        {
            // A ramp has a maximum entry speed. Above it the car overshoots the landing
            // ribbon, which is the failure mode a slot car jumps with. Coming in sideways
            // adds to the same error.
            let side = bead.tangent.cross(bead.normal).normalize_or_zero();
            let overshoot = (physics.speed - JUMP_SAFE_SPEED).max(0.0);
            let sideways_push = overshoot * 0.55 + car.slip_angle_deg.abs() * 0.10;
            let velocity = bead.tangent * physics.speed
                + bead.normal * (physics.speed * 0.05)
                + side * sideways_push;
            if let Some(log) = &logger {
                log.log(format!(
                    "[JUMP] {}({}) spd={:.1}m/s k_v={:.3} dist={:.1}m",
                    car.name,
                    car.car_class.label(),
                    physics.speed,
                    vertical_curv,
                    dist.distance
                ));
            }
            commands.entity(entity).insert(Airborne {
                velocity,
                timer: 0.0,
                launched_from: dist.distance,
            });
            physics.over_limit_timer = 0.0;
            continue;
        }

        // Banking has a minimum speed: gravity pulls a slow car down the slope, so
        // a parabolica taken too gently drops the car off the ribbon. The rescue
        // puts it back on the straight before the turn for another run-up.
        let bank_min = bead.bank_min_speed();
        if bank_min > 0.0 && physics.speed < bank_min * 0.80 {
            let spd = physics.speed;
            let back = track.straight_before(dist.distance, 90.0);
            deslot.is_desloted = true;
            deslot.crashed = true;
            deslot.timer = 0.0;
            deslot.rescue_t = 0.0;
            deslot.deslot_count += 1;
            deslot.crash_from = transform.translation;
            deslot.recover_distance = back;
            deslot.forward_speed = 0.0;
            deslot.lateral_offset = car.lane_offset;
            deslot.lateral_speed = 0.0;
            deslot.yaw_angle = 0.0;
            deslot.yaw_rate = 0.0;
            physics.speed = 0.0;
            physics.risk_ratio = 0.0;
            physics.over_limit_timer = 0.0;
            car.pending_lane_switch = None;
            if let Some(log) = &logger {
                log.log(format!(
                    "[BANK_FALL] {}({}) spd={:.1}m/s need={:.1} bank={:.2}rad dist={:.1}m back={:.1}m",
                    car.name,
                    car.car_class.label(),
                    spd,
                    bank_min,
                    bead.bank,
                    dist.distance,
                    back
                ));
            }
            continue;
        }

        // Smooth lane-change transition.
        let desired_offset = track.lane_offsets[car.target_lane];
        let offset_delta = desired_offset - car.lane_offset;
        let lane_changing = offset_delta.abs() > 0.04;
        car.lane_offset += offset_delta * (dt * 9.5).min(1.0);

        let (centrifugal, critical, risk_ratio) = calculate_forces(
            physics.speed,
            bead.curvature,
            bead.tangent.y,
            lane_changing,
            bead.bank,
            &physics,
        );
        physics.risk_ratio = risk_ratio;
        physics.g_force = centrifugal / (physics.mass * 9.81);

        // Guide-flag overload integration:
        // - Pinned throttle (>= 0.55) over the limit (> 1.10) triggers power-oversteer wheelspin & deslot.
        // - Feathering (< 0.55) holds a controllable drift up to 1.18x risk.
        // - Lifting off throttle (< 0.25) rapidly drains overload as the magnet pulls the chassis flat.
        if risk_ratio > 1.10 && physics.throttle >= 0.55 {
            let power_mult = 0.70 + 0.45 * physics.throttle;
            physics.over_limit_timer += dt * power_mult * (1.0 + (risk_ratio - 1.10) * 2.7);
        } else if risk_ratio > 1.18 && physics.throttle >= 0.25 {
            physics.over_limit_timer += dt * (0.65 + (risk_ratio - 1.18) * 2.2);
        } else if risk_ratio > 1.32 {
            physics.over_limit_timer += dt * (risk_ratio - 1.28) * 1.8;
        } else {
            let recovery_rate = if physics.throttle < 0.25 { 10.5 } else { 6.5 };
            physics.over_limit_timer = (physics.over_limit_timer - dt * recovery_rate).max(0.0);
        }

        if risk_ratio > 0.88 && !physics.high_risk_logged {
            physics.high_risk_logged = true;
            if let Some(log) = &logger {
                log.log(format!(
                    "[HIGH_RISK_DRIFT] {}({}) spd={:.1}m/s curv={:.4} risk={:.2} over_t={:.3}s slip={:.1}deg",
                    car.name,
                    car.car_class.label(),
                    physics.speed,
                    bead.curvature,
                    risk_ratio,
                    physics.over_limit_timer,
                    car.slip_angle_deg
                ));
            }
        } else if risk_ratio < 0.72 {
            physics.high_risk_logged = false;
        }

        // Sustained guide-flag overload -> barrier-aligned 2.5D skid without teleporting backwards.
        if (physics.over_limit_timer > 0.28 * physics.drift_forgiveness
            || risk_ratio > 2.30 * physics.drift_forgiveness)
            && physics.speed > 13.5
        {
            let (_, prev_bead) = track.sample_at_distance(dist.distance - 0.5);
            let (_, ahead_bead) = track.sample_at_distance(dist.distance + 0.5);
            let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
            let turn_dot = (ahead_bead.tangent - prev_bead.tangent).dot(binormal);
            let inward_sign = if turn_dot.abs() > 1e-4 {
                turn_dot.signum()
            } else {
                1.0
            };

            let lat_spd = -inward_sign * (physics.speed * 0.18).clamp(1.8, 4.8);
            // Data: 3 deslots a lap still produced P1, so the skid was a fast line.
            let fwd_spd = physics.speed * 0.45;
            let yaw_rate = -inward_sign * 3.4;

            deslot.is_desloted = true;
            deslot.timer = 1.25;
            deslot.recover_distance = dist.distance;
            deslot.deslot_count += 1;
            deslot.forward_speed = fwd_spd;
            deslot.lateral_offset = car.lane_offset;
            deslot.lateral_speed = lat_spd;
            deslot.yaw_angle = -inward_sign * 0.28;
            deslot.yaw_rate = yaw_rate;
            // A deslot in mid-air is a crash off the circuit, not a barrier scrape.
            deslot.crashed = airborne.is_some();
            deslot.crash_from = transform.translation;
            deslot.rescue_t = 0.0;
            car.pending_lane_switch = None;

            if let Some(log) = &logger {
                log.log(format!(
                    "[DESLOT] {}({}) spd={:.1}m/s dist={:.1}m bead={} pos=({:.2},{:.2},{:.2}) curv={:.4} slope={:.3} cf={:.2}N crit={:.2}N risk={:.2} over_t={:.3}s skid_fwd={:.1} skid_lat={:.1}",
                    car.name,
                    car.car_class.label(),
                    physics.speed,
                    dist.distance,
                    bead_idx,
                    transform.translation.x,
                    transform.translation.y,
                    transform.translation.z,
                    bead.curvature,
                    bead.tangent.y,
                    centrifugal,
                    critical,
                    risk_ratio,
                    physics.over_limit_timer,
                    fwd_spd,
                    lat_spd
                ));
            }

            physics.speed = 0.0;
            physics.throttle = 0.0;
            physics.over_limit_timer = 0.0;
            continue;
        }

        // Update constrained transform on the slot Bead with progressive rear-axle slip yaw & chassis float.
        let (_, updated_bead) = track.sample_at_distance(dist.distance);
        let (_, prev_bead) = track.sample_at_distance(dist.distance - 0.45);
        let (_, look_bead) = track.sample_at_distance(dist.distance + 0.45);
        let binormal = updated_bead.tangent.cross(updated_bead.normal).normalize_or_zero();
        let turn_dot = (look_bead.tangent - prev_bead.tangent).dot(binormal);
        let inward_sign = if turn_dot.abs() > 1e-4 {
            turn_dot.signum()
        } else {
            0.0
        };
        let outward = -binormal * inward_sign;

        let power_slip_boost = if risk_ratio > 0.70 {
            1.0 + physics.throttle * 0.22 + (physics.over_limit_timer * 1.4).min(0.35)
        } else {
            1.0
        };
        let target_slip_yaw = -inward_sign
            * (risk_ratio - 0.22).clamp(0.0, 1.15).powf(1.25)
            * 0.34
            * power_slip_boost;
        let current_slip_rad = car.slip_angle_deg.to_radians();
        let slip_yaw = current_slip_rad + (target_slip_yaw - current_slip_rad) * (dt * 14.0).min(1.0);
        let body_roll = inward_sign * (risk_ratio - 0.22).clamp(0.0, 0.95) * 0.20;
        let pitch_float = (-physics.longitudinal_accel / 32.0).clamp(-0.05, 0.06);
        car.slip_angle_deg = slip_yaw.to_degrees();

        // Pivot drift yaw around the front guide pin (~0.38m ahead of car center).
        let world_pos = track.lane_world_position(&updated_bead, car.lane_offset)
            + updated_bead.normal * 0.16
            + outward * (slip_yaw.abs().sin() * 0.38);

        let base_rot = Transform::from_translation(world_pos)
            .looking_to(updated_bead.tangent, updated_bead.normal)
            .rotation;
        let drift_rot = Quat::from_axis_angle(Vec3::Y, slip_yaw);
        let roll_rot = Quat::from_axis_angle(Vec3::Z, body_roll);
        let pitch_rot = Quat::from_axis_angle(Vec3::X, pitch_float);

        transform.translation = world_pos;
        transform.rotation = base_rot * drift_rot * roll_rot * pitch_rot;
    }
}

#[cfg(test)]
#[path = "physics_tests.rs"]
mod tests;
