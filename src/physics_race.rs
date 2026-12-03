//! Recovery, car-to-car contact and the standings table: the systems that run after
//! the lap simulation itself.

use bevy::prelude::*;

use crate::car::{
    Airborne, CarPhysics, DeslotedState, DistanceOnTrack, SlotCar,
};
use crate::track::TrackSpline;
use crate::RaceLogger;


/// Smoothly recovers desloted cars at their final skid position with rolling momentum.
pub fn deslot_recovery_system(
    time: Res<Time>,
    track: Res<TrackSpline>,
    logger: Option<Res<RaceLogger>>,
    mut query: Query<(
        &mut Transform,
        &mut SlotCar,
        &mut CarPhysics,
        &mut DistanceOnTrack,
        &mut DeslotedState,
    )>,
) {
    let dt = time.delta_secs();
    for (mut transform, mut car, mut physics, mut dist, mut deslot) in &mut query {
        if !deslot.is_desloted {
            continue;
        }

        deslot.timer -= dt;
        // The rescue finishes in about 2.2 s. Past that, if nothing is flying the
        // helicopter (headless runs, tests), recover normally instead of stalling.
        let stalled = deslot.crashed && deslot.timer < -2.5;
        if (deslot.timer <= 0.0 || transform.translation.y < -5.0)
            && (!deslot.crashed || stalled)
        {
            let resume_speed = deslot.forward_speed.clamp(3.0, 7.0);
            let resume_lat = deslot.lateral_offset;
            deslot.is_desloted = false;
            deslot.timer = 0.0;
            deslot.forward_speed = 0.0;
            deslot.lateral_speed = 0.0;
            deslot.yaw_angle = 0.0;
            deslot.yaw_rate = 0.0;

            // Recover in place where the skid ended (no backward teleportation) and glide back into lane.
            // A crash with no helicopter (headless runs, tests) still restarts from the
            // straight the rescue would have used, so it does not fall again at once.
            if deslot.crashed {
                dist.distance = deslot.recover_distance;
            }
            let (idx, bead) = track.sample_at_distance(dist.distance);
            car.lane_offset = resume_lat;
            car.slip_angle_deg = 0.0;

            let pos = track.lane_world_position(&bead, car.lane_offset) + bead.normal * 0.16;
            let rot = Transform::from_translation(pos)
                .looking_to(bead.tangent, bead.normal)
                .rotation;

            transform.translation = pos;
            transform.rotation = rot;

            physics.speed = resume_speed;
            physics.risk_ratio = 0.0;
            physics.g_force = 0.0;
            physics.over_limit_timer = 0.0;
            physics.high_risk_logged = false;

            if let Some(log) = &logger {
                log.log(format!(
                    "[RECOVER] {}({}) rejoined lane {} at dist={:.1}m (bead {}, roll={:.1}m/s)",
                    car.name,
                    car.car_class.label(),
                    car.lane + 1,
                    bead.distance,
                    idx,
                    resume_speed
                ));
            }
        }
    }
}

/// Resolves car-to-car rear bumps, side-swipes, and collisions with desloted wrecks.
pub fn car_collision_system(
    time: Res<Time>,
    track: Res<TrackSpline>,
    logger: Option<Res<RaceLogger>>,
    mut query: Query<(
        Entity,
        &mut SlotCar,
        &mut CarPhysics,
        &mut DistanceOnTrack,
        &mut DeslotedState,
        Option<&Airborne>,
    )>,
) {
    let dt = time.delta_secs();
    let track_len = track.total_length.max(1.0);

    for (_, mut car, _, _, _, _) in &mut query {
        car.collision_cooldown = (car.collision_cooldown - dt).max(0.0);
    }

    let entities: Vec<Entity> = query.iter().map(|(e, _, _, _, _, _)| e).collect();
    for i in 0..entities.len() {
        for j in (i + 1)..entities.len() {
            let e_a = entities[i];
            let e_b = entities[j];

            let Ok([(_, mut car_a, mut phys_a, mut dist_a, mut deslot_a, air_a), (_, mut car_b, mut phys_b, mut dist_b, mut deslot_b, air_b)]) =
                query.get_many_mut([e_a, e_b])
            else {
                continue;
            };
            // A car in the air flies over the one below it.
            if air_a.is_some() || air_b.is_some() {
                continue;
            }

            let raw_gap = (dist_b.distance - dist_a.distance).rem_euclid(track_len);
            let signed_ds = if raw_gap > track_len * 0.5 {
                raw_gap - track_len
            } else {
                raw_gap
            };
            let lat_a = if deslot_a.is_desloted {
                deslot_a.lateral_offset
            } else {
                car_a.lane_offset
            };
            let lat_b = if deslot_b.is_desloted {
                deslot_b.lateral_offset
            } else {
                car_b.lane_offset
            };
            let lat_diff = (lat_a - lat_b).abs();
            // A car sideways covers the lane next to it: widen both collision windows.
            let spin = car_a
                .slip_angle_deg
                .to_radians()
                .sin()
                .abs()
                .max(car_b.slip_angle_deg.to_radians().sin().abs());

            // Case C: active car clips a desloted car skidding across the track.
            if deslot_a.is_desloted != deslot_b.is_desloted {
                if signed_ds.abs() < 1.25 + 0.22 * spin && lat_diff < 0.62 + 0.25 * spin {
                    let (active_car, active_phys, active_dist, wreck_car, wreck_deslot) =
                        if deslot_a.is_desloted {
                            (&mut car_b, &mut phys_b, &dist_b, &car_a, &mut deslot_a)
                        } else {
                            (&mut car_a, &mut phys_a, &dist_a, &car_b, &mut deslot_b)
                        };
                    // Clipping a car that is already off the slot is a brush, not a
                    // second wreck: the pointer is not to punish the innocent car.
                    active_phys.speed = (active_phys.speed * 0.94).max(3.0);
                    wreck_deslot.yaw_rate += 1.2;
                    if active_car.collision_cooldown <= 0.0 {
                        active_car.collision_count += 1;
                        active_car.collision_cooldown = 0.6;
                        if let Some(log) = &logger {
                            log.log(format!(
                                "[COLLISION_WRECK] {} clipped desloted {} at dist={:.1}m spd={:.1}m/s",
                                active_car.name, wreck_car.name, active_dist.distance, active_phys.speed
                            ));
                        }
                    }
                }
                continue;
            }

            if deslot_a.is_desloted && deslot_b.is_desloted {
                continue;
            }

            // Case A: Same-lane rear-end bump (order trailer -> leader by signed_ds).
            if signed_ds.abs() < 1.38 + 0.22 * spin && lat_diff < 0.40 + 0.30 * spin {
                let (trailer_car, trailer_phys, trailer_dist, leader_car, leader_phys, leader_dist) =
                    if signed_ds >= 0.0 {
                        (&mut car_a, &mut phys_a, &mut dist_a, &mut car_b, &mut phys_b, &mut dist_b)
                    } else {
                        (&mut car_b, &mut phys_b, &mut dist_b, &mut car_a, &mut phys_a, &mut dist_a)
                    };

                if trailer_phys.speed > leader_phys.speed {
                    let impact = (trailer_phys.speed - leader_phys.speed).max(0.5);
                    let old_d = trailer_dist.distance;
                    let new_d = (leader_dist.distance - 1.38).rem_euclid(track_len);
                    // Push both progress fields back together, or the bump grants free ranking metres.
                    trailer_dist.total_distance -= (old_d - new_d).rem_euclid(track_len);
                    trailer_dist.distance = new_d;
                    leader_phys.speed = (leader_phys.speed + impact * 0.42).min(36.0);
                    trailer_phys.speed = (leader_phys.speed * 0.88).max(2.0);
                    leader_phys.over_limit_timer += impact * 0.006;

                    if trailer_car.collision_cooldown <= 0.0 {
                        trailer_car.collision_count += 1;
                        trailer_car.collision_cooldown = 0.6;
                        if let Some(log) = &logger {
                            log.log(format!(
                                "[COLLISION_BUMP] {} bumped {} at dist={:.1}m impact={:.1}m/s",
                                trailer_car.name, leader_car.name, leader_dist.distance, impact
                            ));
                        }
                    }
                }
            } else if signed_ds.abs() < 1.28 && (0.30..0.75).contains(&lat_diff) {
                // Two cars at the same distance whose bodies overlap sideways: this used
                // to require the same target lane, so a car drifting across another one
                // passed straight through it.
                // Case B: Side-by-side door rub or rejected unsafe lane change into the same occupied lane.
                let push_dir = if lat_a >= lat_b { 1.0 } else { -1.0 };
                car_a.lane_offset = (car_a.lane_offset + push_dir * 0.09).clamp(-0.52, 0.52);
                car_b.lane_offset = (car_b.lane_offset - push_dir * 0.09).clamp(-0.52, 0.52);

                if (track.lane_offsets[car_a.target_lane] - car_a.lane_offset).abs() > 0.12 {
                    let safe_lane = usize::from(lat_a >= 0.0);
                    car_a.target_lane = safe_lane;
                    car_a.lane = safe_lane;
                }
                if (track.lane_offsets[car_b.target_lane] - car_b.lane_offset).abs() > 0.12 {
                    let safe_lane = usize::from(lat_b >= 0.0);
                    car_b.target_lane = safe_lane;
                    car_b.lane = safe_lane;
                }

                phys_a.speed = (phys_a.speed - 1.2).max(3.0);
                phys_b.speed = (phys_b.speed - 1.2).max(3.0);
                phys_a.over_limit_timer += 0.022;
                phys_b.over_limit_timer += 0.022;

                if car_a.collision_cooldown <= 0.0 {
                    car_a.collision_count += 1;
                    car_a.collision_cooldown = 0.6;
                    car_b.collision_cooldown = 0.6;
                    if let Some(log) = &logger {
                        log.log(format!(
                            "[COLLISION_SIDESWIPE] {} rubbed doors with {} at dist={:.1}m",
                            car_a.name, car_b.name, dist_a.distance
                        ));
                    }
                }
            }
        }
    }
}

/// Computes live race positions, locking finished cars permanently by their finish order.
pub fn race_standings_system(
    mut query: Query<(Entity, &CarPhysics, &mut DistanceOnTrack)>,
) {
    let mut entries: Vec<(Entity, Option<usize>, f32, f32)> = query
        .iter()
        .map(|(e, p, d)| {
            let locked = if d.finished {
                d.finish_rank.or(Some(d.race_position))
            } else {
                None
            };
            (e, locked, d.total_distance, p.speed)
        })
        .collect();

    entries.sort_by(|a, b| match (a.1, b.1) {
        (Some(ra), Some(rb)) => ra.cmp(&rb),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => b.2.total_cmp(&a.2),
    });

    let leader_dist = entries.first().map(|e| e.2).unwrap_or(0.0);
    let leader_speed = entries.first().map(|e| e.3).unwrap_or(0.0).max(12.0);

    for (rank, (entity, locked, total_d, _)) in entries.into_iter().enumerate() {
        if let Ok((_, _, mut dist)) = query.get_mut(entity) {
            dist.race_position = rank + 1;
            if dist.finished && locked.is_none() {
                dist.finish_rank = Some(rank + 1);
            }
            let gap_meters = (leader_dist - total_d).max(0.0);
            dist.gap_to_leader = gap_meters / leader_speed;
        }
    }
}

/// Half-width a landing may be off before the guide flag cannot catch: the rails sit at
/// `width * 0.5`, minus half a car.
pub(super) fn landing_limit(width: f32) -> f32 {
    (width * 0.5 - 0.25).max(0.35)
}

/// A landing is clean only if the wheels come down inside the rails. Coming down below
/// the ribbon (a short jump) is a miss even when it is centred.
pub(super) fn landing_misses(sideways: f32, height: f32, width: f32) -> bool {
    sideways > landing_limit(width) || height < -0.6
}

/// Advances along the spline and counts a completed lap, including while the car is skidding
/// off-slot. Crossing the line during a deslot used to skip the lap counter entirely.
pub fn advance_distance(
    dist: &mut DistanceOnTrack,
    ds: f32,
    track_len: f32,
    total_laps: u32,
    finished_count: &mut usize,
) -> Option<f32> {
    dist.total_distance += ds;
    let raw_next_d = dist.distance + ds;
    if raw_next_d < track_len {
        dist.distance = raw_next_d;
        return None;
    }
    dist.distance = raw_next_d.rem_euclid(track_len);
    // Ignore the initial pre-grid crossing at race start.
    if dist.total_distance <= track_len * 0.45 {
        return None;
    }
    let completed = dist.current_lap_time;
    // A lap cannot be quicker than the circuit at the fastest speed the physics allows
    // (45 m/s). Anything shorter is a timer left over from a reset, and storing it made
    // the HUD show records like 0.867 s.
    if completed >= track_len / 45.0 {
        dist.best_lap_time = Some(match dist.best_lap_time {
            Some(best) => best.min(completed),
            None => completed,
        });
    }
    dist.current_lap_time = 0.0;
    dist.lap += 1;
    if dist.lap > total_laps {
        dist.finished = true;
        *finished_count += 1;
        dist.finish_rank = Some(*finished_count);
    }
    Some(completed)
}

pub fn log_completed_lap(
    logger: Option<&RaceLogger>,
    car: &SlotCar,
    physics: &CarPhysics,
    dist: &DistanceOnTrack,
    deslot: &DeslotedState,
    completed: f32,
    during_deslot: bool,
) {
    let Some(log) = logger else {
        return;
    };
    log.log(format!(
        "[LAP] {}({}) completed lap {} in {:.3}s (best={:.3}s pos=P{} peak={:.1}km/h deslots={}){}",
        car.name,
        car.car_class.label(),
        dist.lap - 1,
        completed,
        dist.best_lap_time.unwrap_or(completed),
        dist.finish_rank.unwrap_or(dist.race_position),
        physics.max_speed_achieved * 10.5,
        deslot.deslot_count,
        if during_deslot { " [DESLOT]" } else { "" }
    ));
}
