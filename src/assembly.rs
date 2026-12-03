//! The car as a set of blocks: body shell, motor, tyres, rims, ballast and aero.
//!
//! The studio writes the blocks, this module adds them up. The race uses the same
//! `physics` so what the player assembles is what the car does on the track.

use crate::car::{BodyKit, CarClass, CarPhysics, MotorPreset, RimStyle, TireCompound};
use crate::RaceConfig;

/// Everything that changes the visible shell: rebuild the preview only when this moves.
pub type BuildKey = (CarClass, BodyKit, RimStyle, TireCompound);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Assembly {
    pub body: BodyKit,
    pub motor: MotorPreset,
    pub tyres: TireCompound,
    pub rim: RimStyle,
    pub ballast_g: f32,
    pub wing: f32,
    pub front: f32,
}

impl Assembly {
    /// Reads the blocks from the studio state; per-class aero comes from the class slots.
    pub fn from_config(config: &RaceConfig) -> Self {
        let class = config.player_car_class;
        let idx = class.index();
        Self {
            body: config.custom_body,
            motor: config.motor,
            tyres: config.player_tire_compound,
            rim: config.rim_style,
            ballast_g: config.ballast_g,
            wing: config.wing_flap[idx],
            front: if class.has_front_wing() {
                config.front_flap[idx]
            } else {
                0.0
            },
        }
    }

    pub fn key(&self, class: CarClass) -> BuildKey {
        (class, self.body, self.rim, self.tyres)
    }

    /// The blocks add up to one physics preset: the same numbers the race spawns with.
    pub fn physics(&self, class: CarClass) -> CarPhysics {
        let mut p = class.physics_preset();
        self.tyres.apply_to(&mut p);
        self.motor.apply_to(&mut p);
        p.mass += self.ballast_g.clamp(0.0, 40.0) / 1000.0;
        p.wing_flap = self.wing.clamp(0.0, 1.0);
        p.front_flap = self.front.clamp(0.0, 1.0);
        p
    }

    pub fn mass_g(&self, class: CarClass) -> f32 {
        self.physics(class).mass * 1000.0
    }

    pub fn drive_n(&self, class: CarClass) -> f32 {
        self.physics(class).max_motor_force
    }
}

/// The shell a class is assembled with until the player picks another block.
pub fn natural_body(class: CarClass) -> BodyKit {
    match class {
        CarClass::ClassicF1 => BodyKit::Formula,
        CarClass::Lmp1Prototype
        | CarClass::Lmp2
        | CarClass::GroupCLegend
        | CarClass::HypercarConcept
        | CarClass::CanAm => BodyKit::Prototype,
        _ => BodyKit::Coupe,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> RaceConfig {
        RaceConfig::default()
    }

    #[test]
    fn blocks_change_the_physics() {
        let mut c = config();
        c.player_car_class = CarClass::Gt3Pro;
        let stock = Assembly::from_config(&c).physics(c.player_car_class);
        c.motor = MotorPreset::ALL[2];
        c.player_tire_compound = TireCompound::ALL[1];
        let motor_only = Assembly::from_config(&c).physics(c.player_car_class);
        assert_ne!(stock.max_motor_force, motor_only.max_motor_force);
        assert_ne!(stock.grip_coeff, motor_only.grip_coeff);
        c.ballast_g = 10.0;
        let built = Assembly::from_config(&c).physics(c.player_car_class);
        assert!((built.mass - motor_only.mass - 0.010).abs() < 1e-4);
    }

    #[test]
    fn every_block_that_matters_is_in_the_build_key() {
        let c = config();
        let class = c.player_car_class;
        let base = Assembly::from_config(&c).key(class);

        let mut other = c.clone();
        other.custom_body = BodyKit::Prototype;
        assert_ne!(Assembly::from_config(&other).key(class), base);

        let mut other = c.clone();
        other.rim_style = RimStyle::FiveSpoke;
        assert_ne!(Assembly::from_config(&other).key(class), base);

        let mut other = c.clone();
        other.player_tire_compound = TireCompound::ALL[3];
        assert_ne!(Assembly::from_config(&other).key(class), base);
    }

    #[test]
    fn a_class_starts_with_a_shell_that_matches_it() {
        assert_eq!(natural_body(CarClass::ClassicF1), BodyKit::Formula);
        assert_eq!(natural_body(CarClass::Gt3Pro), BodyKit::Coupe);
        assert_eq!(natural_body(CarClass::Lmp1Prototype), BodyKit::Prototype);
    }
}
