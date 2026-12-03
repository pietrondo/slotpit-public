use bevy::prelude::*;

#[path = "car_systems.rs"]
mod car_systems;
#[path = "car_specs.rs"]
mod car_specs;
#[path = "car_visuals.rs"]
mod car_visuals;

pub use car_specs::*;
pub use car_visuals::*;
pub use car_systems::*;

use crate::track::Bead;

/// Identity, digital transponder, and lane-tracking state of a slot car.
#[derive(Component, Clone, Debug)]
pub struct SlotCar {
    pub id: u8,
    pub name: String,
    pub color: Color,
    pub car_class: CarClass,
    pub tire_compound: TireCompound,
    pub is_player: bool,
    pub lane: usize,
    pub target_lane: usize,
    pub pending_lane_switch: Option<usize>,
    pub lane_offset: f32,
    pub lane_switch_cooldown: f32,
    pub slip_angle_deg: f32,
    pub collision_cooldown: f32,
    pub collision_count: u32,
}

/// Longitudinal propulsion, grip, and real-time centrifugal telemetry.
#[derive(Component, Clone, Debug)]
pub struct CarPhysics {
    pub speed: f32,
    pub throttle: f32,
    pub brake: f32,
    pub mass: f32,
    pub max_motor_force: f32,
    pub grip_coeff: f32,
    pub magnet_downforce: f32,
    pub drag_coeff: f32,
    pub rolling_resistance: f32,
    pub wing_flap: f32,
    pub aero_downforce_max: f32,
    pub aero_drag_max: f32,
    /// Front-wing flap (0 low drag, 1 max front grip). Zero on cars without a front wing.
    pub front_flap: f32,
    pub aero_front_downforce_max: f32,
    pub risk_ratio: f32,
    pub g_force: f32,
    pub max_speed_achieved: f32,
    pub slipstream_factor: f32,
    pub over_limit_timer: f32,
    pub longitudinal_accel: f32,
    pub high_risk_logged: bool,
    pub drift_forgiveness: f32,
    pub scrub_mult: f32,
}

impl Default for CarPhysics {
    fn default() -> Self {
        Self {
            speed: 0.0,
            throttle: 0.0,
            brake: 0.0,
            mass: 0.12,             // 120g 1:32 performance slot car
            max_motor_force: 4.2,   // Strong electric motor punch
            grip_coeff: 1.38,       // Silicone/rubber racing tires
            magnet_downforce: 3.95, // Neodymium slot magnet attraction
            drag_coeff: 0.0042,
            rolling_resistance: 0.14,
            wing_flap: 0.5,
            aero_downforce_max: 0.0014,
            aero_drag_max: 0.0007,
            front_flap: 0.4,
            aero_front_downforce_max: 0.0007,
            risk_ratio: 0.0,
            g_force: 0.0,
            max_speed_achieved: 0.0,
            slipstream_factor: 0.0,
            over_limit_timer: 0.0,
            longitudinal_accel: 0.0,
            high_risk_logged: false,
            drift_forgiveness: 1.05,
            scrub_mult: 1.00,
        }
    }
}

impl CarPhysics {
    /// Maximum lateral force the tires can hold on a surface with the given slope
    /// (cosine of the track incline), including speed-dependent wing downforce.
    pub fn critical_force(&self, cos_slope: f32, speed: f32) -> f32 {
        (self.grip_coeff
            * (self.mass * 9.81 * cos_slope + self.magnet_downforce + self.aero_downforce_at(speed)))
        .max(0.1)
    }

    /// Wing flap position 0..=1 scales downforce and drag around the design setting (0.5).
    pub fn flap_factor(&self) -> f32 {
        0.35 + 1.30 * self.wing_flap.clamp(0.0, 1.0)
    }

    /// Front flap works like the real thing: it loads the front axle for turn-in.
    pub fn front_flap_factor(&self) -> f32 {
        0.35 + 1.30 * self.front_flap.clamp(0.0, 1.0)
    }

    /// Combined downforce: rear wing feeds overall grip, the front wing adds turn-in load.
    pub fn aero_downforce_at(&self, speed: f32) -> f32 {
        let rear = self.aero_downforce_max * self.flap_factor();
        let front = self.aero_front_downforce_max * self.front_flap_factor() * 0.55;
        (rear + front) * speed * speed
    }

    /// Drag: the rear wing dominates, the front adds induced drag.
    pub fn aero_drag_at(&self, speed: f32) -> f32 {
        let rear = self.aero_drag_max * self.flap_factor();
        let front = self.aero_front_downforce_max * self.front_flap_factor() * 0.35;
        (rear + front) * speed * speed
    }
}

/// Arc-length progress, lap timing, and race classification.
#[derive(Component, Clone, Debug)]
pub struct DistanceOnTrack {
    pub distance: f32,
    pub lap: u32,
    pub current_lap_time: f32,
    pub best_lap_time: Option<f32>,
    pub total_distance: f32,
    pub race_position: usize,
    pub gap_to_leader: f32,
    pub finished: bool,
    pub finish_rank: Option<usize>,
}

impl DistanceOnTrack {
    pub fn new(start_distance: f32) -> Self {
        Self {
            distance: start_distance,
            lap: 1,
            current_lap_time: 0.0,
            best_lap_time: None,
            total_distance: start_distance,
            race_position: 1,
            gap_to_leader: 0.0,
            finished: false,
            finish_rank: None,
        }
    }
}

/// Tracks whether the car has desloted into a surface spin-out slide before slot recovery.
#[derive(Component, Clone, Debug, Default)]
pub struct DeslotedState {
    pub is_desloted: bool,
    pub timer: f32,
    pub recover_distance: f32,
    pub deslot_count: u32,
    pub forward_speed: f32,
    pub lateral_offset: f32,
    pub lateral_speed: f32,
    pub yaw_angle: f32,
    pub yaw_rate: f32,
    /// True when the car left the circuit over a jump: it falls and is recovered by the
    /// helicopter instead of sliding back onto the slot.
    pub crashed: bool,
    /// Where the crash happened, used as the start of the fall.
    pub crash_from: Vec3,
    /// Progress through the rescue, in seconds.
    pub rescue_t: f32,
}

/// Ballistic state while the car is flying off a crest instead of following the slot.
#[derive(Component, Clone, Debug, Default)]
pub struct Airborne {
    pub velocity: Vec3,
    pub timer: f32,
    pub launched_from: f32,
}

/// History of world positions, lateral vectors, and speeds for rendering glowing speed trails.
#[derive(Component, Clone, Debug, Default)]
pub struct SpeedTrail {
    pub points: Vec<(Vec3, Vec3, f32)>,
}

/// Marks a wheel mesh that spins around its axle with the parent car's speed.
#[derive(Component, Clone, Copy, Debug)]
pub struct WheelSpin {
    pub base: Quat,
    pub angle: f32,
    /// Local axis to spin around: Y for the cylinders, X for spokes lying in the wheel plane.
    pub axis: Vec3,
}

/// Tyre radius in world units: every part of a wheel turns at the same rate.
const WHEEL_RADIUS: f32 = 0.135;

/// Marker component for the human-controlled car.
#[derive(Component)]
pub struct PlayerCar;

/// Executes a pre-armed digital lane-change request when crossing an active crossover Bead.
pub fn try_actuate_digital_lane_switch(
    car: &mut SlotCar,
    current_bead: &Bead,
) -> Option<(usize, usize)> {
    let desired_lane = car.pending_lane_switch?;
    if !current_bead.can_switch_lane || car.lane_switch_cooldown > 0.0 {
        return None;
    }
    let from_lane = car.target_lane;
    car.pending_lane_switch = None;
    if desired_lane == from_lane {
        return None;
    }
    car.target_lane = desired_lane;
    car.lane = desired_lane;
    car.lane_switch_cooldown = 0.45;
    Some((from_lane, desired_lane))
}

/// Samples recent car positions and draws glowing velocity-scaled center + wingtip trails.
pub fn update_and_draw_speed_trails_system(
    mut gizmos: Gizmos,
    mut query: Query<(&Transform, &CarPhysics, &SlotCar, &DeslotedState, &mut SpeedTrail)>,
) {
    for (transform, physics, car, deslot, mut trail) in &mut query {
        if !deslot.is_desloted && physics.speed > 4.0 {
            let right = transform.right().as_vec3();
            let rear_anchor = transform.translation + transform.back().as_vec3() * 0.62 + Vec3::Y * 0.14;
            trail.points.push((rear_anchor, right, physics.speed));
            if trail.points.len() > 28 {
                trail.points.remove(0);
            }
        } else if !trail.points.is_empty() {
            trail.points.remove(0);
        }

        if trail.points.len() < 2 {
            continue;
        }

        let base = car.color.to_srgba();
        for i in 1..trail.points.len() {
            let (p0, r0, _) = trail.points[i - 1];
            let (p1, r1, spd) = trail.points[i];
            let alpha = (i as f32 / trail.points.len() as f32) * (spd / 28.0).clamp(0.2, 1.0);
            let wing_color = Color::srgba(
                (base.red + 0.30).min(1.0),
                (base.green + 0.30).min(1.0),
                (base.blue + 0.30).min(1.0),
                alpha * 0.85,
            );
            let core_color = Color::srgba(1.0, 1.0, 1.0, alpha * 0.35);

            gizmos.line(p0, p1, core_color);
            for side in [-0.34_f32, 0.34_f32] {
                gizmos.line(p0 + r0 * side, p1 + r1 * side, wing_color);
            }
        }

        // Dynamic braking light flare & exhaust backfire + high-G guide-blade sparks
        let right = transform.right().as_vec3();
        let back = transform.back().as_vec3();
        let fwd = transform.forward().as_vec3();
        let up = transform.up().as_vec3();

        if !deslot.is_desloted && (physics.brake > 0.1 || physics.longitudinal_accel < -9.0) {
            let glow_center = transform.translation + back * 0.72 + up * 0.04;
            let flare = Color::srgba(1.0, 0.16, 0.10, 0.88);
            for sx in [-0.20_f32, 0.20_f32] {
                gizmos.line(
                    glow_center + right * sx,
                    glow_center + right * sx + back * 0.35,
                    flare,
                );
            }
            if physics.speed > 14.0 {
                let flame = Color::srgba(0.35, 0.85, 1.0, 0.90);
                gizmos.line(
                    transform.translation + back * 0.71 - right * 0.14 - up * 0.04,
                    transform.translation + back * 0.96 - right * 0.14 - up * 0.04,
                    flame,
                );
            }
        }

        if !deslot.is_desloted && physics.risk_ratio > 0.85 {
            let blade_pt = transform.translation + fwd * 0.44 - up * 0.08;
            let spark_col = Color::srgba(1.0, 0.75, 0.18, 0.92);
            gizmos.line(blade_pt, blade_pt + back * 0.55 + right * 0.12 + up * 0.08, spark_col);
            gizmos.line(blade_pt, blade_pt + back * 0.48 - right * 0.10 + up * 0.06, spark_col);
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::field_reassign_with_default)]
    use super::*;
    use crate::track::{TrackPreset, TrackSpline};

    #[test]
    fn car_classes_have_distinct_physics_profiles() {
        let gt3 = CarClass::Gt3Pro.physics_preset();
        let lmp = CarClass::Lmp1Prototype.physics_preset();
        let grc = CarClass::GroupCLegend.physics_preset();
        let hyp = CarClass::HypercarConcept.physics_preset();

        assert!(lmp.magnet_downforce > gt3.magnet_downforce);
        assert!(lmp.mass < gt3.mass);
        assert!(grc.max_motor_force > gt3.max_motor_force);
        assert!(grc.grip_coeff < gt3.grip_coeff);
        assert!(hyp.max_motor_force > gt3.max_motor_force);
    }

    #[test]
    fn pre_armed_lane_change_executes_when_entering_switch_zone() {
        let track = TrackSpline::from_preset(TrackPreset::FigureEightOverpass);
        let curved_bead = track.beads.iter().find(|b| !b.can_switch_lane).unwrap();
        let switch_bead = track.beads.iter().find(|b| b.can_switch_lane).unwrap();

        let mut car = SlotCar {
            id: 0,
            name: "Player GT3".to_string(),
            color: Color::WHITE,
            car_class: CarClass::Gt3Pro,
            tire_compound: TireCompound::SlotItF22Medium,
            is_player: true,
            lane: 0,
            target_lane: 0,
            pending_lane_switch: Some(1),
            lane_offset: track.lane_offsets[0],
            lane_switch_cooldown: 0.0,
            slip_angle_deg: 0.0,
            collision_cooldown: 0.0,
            collision_count: 0,
        };

        assert!(try_actuate_digital_lane_switch(&mut car, curved_bead).is_none());
        assert_eq!(car.lane, 0);
        assert_eq!(car.pending_lane_switch, Some(1));

        let switched = try_actuate_digital_lane_switch(&mut car, switch_bead);
        assert_eq!(switched, Some((0, 1)));
        assert_eq!(car.lane, 1);
        assert_eq!(car.target_lane, 1);
        assert_eq!(car.pending_lane_switch, None);
    }

    #[test]
    fn tire_compounds_modify_grip_and_drift_forgiveness() {
        let mut soft = CarPhysics::default();
        TireCompound::NsrUltragripSoft.apply_to(&mut soft);

        let mut med = CarPhysics::default();
        TireCompound::SlotItF22Medium.apply_to(&mut med);

        let mut drift = CarPhysics::default();
        TireCompound::UrethaneForgiving.apply_to(&mut drift);

        let mut foam = CarPhysics::default();
        TireCompound::ScaleautoProCompFoam.apply_to(&mut foam);

        assert!(soft.grip_coeff > med.grip_coeff);
        assert!(drift.drift_forgiveness > med.drift_forgiveness);
        assert!(foam.scrub_mult < med.scrub_mult);
    }

    #[test]
    fn final_drive_and_magnet_options_scale_physics() {
        let base = CarClass::Gt3Pro.physics_preset();
        let mut short = base.clone();
        short.max_motor_force *= 1.2;
        short.drag_coeff *= 1.2 * 1.2;
        let mut tall = base.clone();
        tall.max_motor_force *= 0.8;
        tall.drag_coeff *= 0.8 * 0.8;
        assert!(short.max_motor_force > tall.max_motor_force);
        assert!(short.drag_coeff > tall.drag_coeff);

        let mut strong = base.clone();
        strong.magnet_downforce *= 1.25;
        let mut weak = base.clone();
        weak.magnet_downforce *= 0.75;
        assert!(strong.critical_force(1.0, 25.0) > weak.critical_force(1.0, 25.0));
    }

    #[test]
    fn signature_liveries_are_distinct() {
        let mut seen = std::collections::HashSet::new();
        for class in CarClass::ALL {
            if class == CarClass::Custom {
                continue;
            }
            let livery = class.signature_livery();
            assert!(
                seen.insert(livery.body),
                "{:?} shares its body colour with another class",
                class
            );
        }
    }

    #[test]
    fn tracks_are_listed_easy_to_hard() {
        let diffs: Vec<u8> = crate::track::TrackPreset::ALL
            .iter()
            .map(|t| t.difficulty())
            .collect();
        let mut sorted = diffs.clone();
        sorted.sort();
        assert_eq!(diffs, sorted, "ALL must stay ordered by difficulty");
        assert!(diffs.contains(&1));
        assert!(diffs.contains(&3));
    }

    #[test]
    fn catalog_counts_are_what_the_menu_shows() {
        assert_eq!(CarClass::ALL.len(), 16);
        assert_eq!(crate::track::TrackPreset::ALL.len(), 43);
    }

    #[test]
    fn motor_presets_trade_punch_for_weight() {
        let mut stock = CarPhysics::default();
        MotorPreset::ClubStock.apply_to(&mut stock);
        let mut torque = CarPhysics::default();
        MotorPreset::TorquePro.apply_to(&mut torque);
        let mut screamer = CarPhysics::default();
        MotorPreset::Screamer.apply_to(&mut screamer);

        assert!(torque.max_motor_force > stock.max_motor_force);
        assert!(screamer.max_motor_force > torque.max_motor_force);
        assert!(torque.mass > stock.mass);
        assert!(screamer.drag_coeff > stock.drag_coeff);
    }

    #[test]
    fn new_tyre_compounds_are_distinct() {
        let mut silicone = CarPhysics::default();
        TireCompound::SiliconeRacing.apply_to(&mut silicone);
        let mut hard = CarPhysics::default();
        TireCompound::NsrUltragripHard.apply_to(&mut hard);
        let mut f15 = CarPhysics::default();
        TireCompound::SlotItF15Soft.apply_to(&mut f15);

        assert!(silicone.grip_coeff > hard.grip_coeff);
        assert!(hard.drift_forgiveness > silicone.drift_forgiveness);
        assert!(f15.grip_coeff > hard.grip_coeff);
        assert_eq!(TireCompound::ALL.len(), 7);
        for compound in TireCompound::ALL {
            assert!(!compound.short_label().is_empty());
        }
    }

    #[test]
    fn wing_flap_trades_downforce_for_drag() {
        let mut low = CarPhysics::default();
        low.wing_flap = 0.0;
        let mut high = CarPhysics::default();
        high.wing_flap = 1.0;

        assert!(high.aero_downforce_at(30.0) > low.aero_downforce_at(30.0) * 1.5);
        assert!(high.aero_drag_at(30.0) > low.aero_drag_at(30.0));
        assert!(high.critical_force(1.0, 30.0) > low.critical_force(1.0, 30.0));
        // Downforce and drag follow speed squared.
        assert!(high.aero_downforce_at(30.0) > high.aero_downforce_at(10.0) * 8.0);
    }

    #[test]
    fn front_flap_adds_turn_in_load_and_only_front_wing_cars_have_it() {
        let mut low = CarPhysics::default();
        low.front_flap = 0.0;
        let mut high = CarPhysics::default();
        high.front_flap = 1.0;

        // Front flap feeds grip and a little drag, but less than the rear wing.
        assert!(high.aero_downforce_at(30.0) > low.aero_downforce_at(30.0));
        assert!(high.aero_drag_at(30.0) > low.aero_drag_at(30.0));
        let rear_only = {
            let mut p = CarPhysics::default();
            p.front_flap = 0.0;
            p.wing_flap = 1.0;
            p.aero_downforce_at(30.0)
        };
        assert!(high.aero_downforce_at(30.0) < rear_only);

        assert!(CarClass::Gt3Pro.has_front_wing());
        assert!(!CarClass::RallyRaid.has_front_wing());
        // Rally Raid is the only model without a front wing and without front aero.
        assert_eq!(CarClass::RallyRaid.physics_preset().aero_front_downforce_max, 0.0);
        assert!(CarClass::Lmp1Prototype.physics_preset().aero_front_downforce_max > 0.0);
    }
}
