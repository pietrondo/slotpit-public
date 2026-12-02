//! Race logging: geometry and car specs at green light, then a telemetry row every 0.5 s.

use bevy::prelude::*;

use crate::ai::AiDriver;
use crate::car::{CarPhysics, DeslotedState, DistanceOnTrack, SlotCar};
use crate::track::TrackSpline;
use crate::{RaceConfig, RaceLogger};

/// Logs track geometry and vehicle physics specs when a race starts.
pub fn log_race_start_system(
    config: Res<RaceConfig>,
    track: Res<TrackSpline>,
    logger: Res<RaceLogger>,
    cars_q: Query<(&SlotCar, &CarPhysics)>,
) {
    let max_curv = track
        .beads
        .iter()
        .map(|b| b.curvature)
        .fold(0.0_f32, f32::max);
    let switch_beads = track.beads.iter().filter(|b| b.can_switch_lane).count();
    logger.log(format!(
        "[RACE_START] track={:?} len={:.1}m beads={} switch_beads={} max_curv={:.4} laps={} ai_diff={:.2}",
        config.track_preset,
        track.total_length,
        track.beads.len(),
        switch_beads,
        max_curv,
        config.total_laps,
        config.ai_difficulty
    ));
    for (car, phys) in &cars_q {
        logger.log(format!(
            "[CAR_SPEC] {} class={} tire={} lane={} mass={:.3}kg motor={:.2}N grip={:.2} magnet={:.2}N forg={:.2} flap={:.2} fflap={:.2} df25={:.2}N drag25={:.2}N",
            car.name,
            car.car_class.label(),
            car.tire_compound.short_label(),
            car.lane + 1,
            phys.mass,
            phys.max_motor_force,
            phys.grip_coeff,
            phys.magnet_downforce,
            phys.drift_forgiveness,
            phys.wing_flap,
            phys.front_flap,
            phys.aero_downforce_at(25.0),
            phys.aero_drag_at(25.0)
        ));
    }
}

/// Logs a complete per-car telemetry snapshot every 0.5 seconds during a race.
pub fn periodic_telemetry_log_system(
    time: Res<Time>,
    mut logger: ResMut<RaceLogger>,
    cars_q: Query<(&SlotCar, &CarPhysics, &DistanceOnTrack, &DeslotedState, Option<&AiDriver>)>,
) {
    logger.telemetry_timer += time.delta_secs();
    if logger.telemetry_timer < 0.5 {
        return;
    }
    logger.telemetry_timer = 0.0;

    let mut rows: Vec<_> = cars_q.iter().collect();
    rows.sort_by_key(|(_, _, d, _, _)| d.race_position);

    for (car, phys, dist, deslot, ai_opt) in rows {
        let pending = car
            .pending_lane_switch
            .map(|l| (l + 1).to_string())
            .unwrap_or_else(|| "-".to_string());
        let (ai_tgt, ai_risk) = ai_opt
            .map(|a| (a.target_speed, a.effective_risk))
            .unwrap_or((0.0, 0.0));
        logger.log(format!(
            "[TELEMETRY] P{} {}({}) lap={} dist={:.1}m lane={} lc_arm={} spd={:.1}m/s thr={:.2} brk={:.2} risk={:.2} g={:.2} slip={:.1}deg ai_tgt={:.1} ai_risk={:.2} deslot={}",
            dist.race_position,
            car.name,
            car.car_class.label(),
            dist.lap,
            dist.distance,
            car.lane + 1,
            pending,
            phys.speed,
            phys.throttle,
            phys.brake,
            phys.risk_ratio,
            phys.g_force,
            car.slip_angle_deg,
            ai_tgt,
            ai_risk,
            deslot.is_desloted
        ));
    }
}
