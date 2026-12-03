//! Banked circuits: the ribbon leans into the corner far enough that the turn has
//! to be taken fast. Slow down on the banking and the car slides off and waits for
//! the helicopter, which puts it back on the straight for another run-up.

use bevy::prelude::*;

use super::TrackPreset;

pub(super) fn control_points(preset: TrackPreset) -> Vec<Vec3> {
    match preset {
        // A velodrome: two long straights, two tight banked ends. The lap starts on
        // the bottom straight, never inside a banked turn.
        TrackPreset::Velodrome => vec![
            Vec3::new(10.0, 0.4, -15.0),
            Vec3::new(34.0, 0.5, -13.0),
            Vec3::new(48.0, 0.7, -7.0),
            Vec3::new(52.0, 0.9, 0.0),
            Vec3::new(48.0, 0.7, 7.0),
            Vec3::new(34.0, 0.5, 13.0),
            Vec3::new(10.0, 0.4, 15.0),
            Vec3::new(-20.0, 0.4, 15.0),
            Vec3::new(-50.0, 0.4, 15.0),
            Vec3::new(-62.0, 0.6, 10.0),
            Vec3::new(-68.0, 0.9, 0.0),
            Vec3::new(-62.0, 0.6, -10.0),
            Vec3::new(-50.0, 0.4, -15.0),
            Vec3::new(-20.0, 0.4, -15.0),
        ],
        // A parabolica ring: a long run-up, one very tight banked left and an S
        // through the climb, so entry speed decides the whole lap.
        TrackPreset::Parabolica => vec![
            Vec3::new(-30.0, 0.4, -22.0),
            Vec3::new(10.0, 0.4, -22.0),
            Vec3::new(40.0, 0.5, -18.0),
            Vec3::new(58.0, 0.8, -6.0),
            Vec3::new(60.0, 1.2, 10.0),
            Vec3::new(50.0, 1.4, 22.0),
            Vec3::new(30.0, 1.5, 26.0),
            Vec3::new(8.0, 1.4, 22.0),
            Vec3::new(-6.0, 1.1, 10.0),
            Vec3::new(-20.0, 0.9, 20.0),
            Vec3::new(-34.0, 1.2, 30.0),
            Vec3::new(-52.0, 1.3, 28.0),
            Vec3::new(-66.0, 1.0, 18.0),
            Vec3::new(-70.0, 0.4, -20.0),
        ],
        _ => Vec::new(),
    }
}
