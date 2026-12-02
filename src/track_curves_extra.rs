//! Control points for the three newest circuits, kept apart from the original set so
//! neither file grows past the line cap.

use bevy::prelude::*;

use super::TrackPreset;

pub(super) fn control_points(preset: TrackPreset) -> Vec<Vec3> {
    match preset {
        // Tight dock circuit: two hairpins, a chicane through the warehouses.
        TrackPreset::HarborSprint => vec![
            Vec3::new(-26.0, 0.4, 8.0),
            Vec3::new(-20.0, 0.4, 14.0),
            Vec3::new(-12.0, 0.4, 15.0),
            Vec3::new(-5.0, 0.4, 11.0),
            Vec3::new(-1.0, 0.4, 4.0),
            Vec3::new(4.0, 0.4, 1.0),
            Vec3::new(10.0, 0.4, 4.0),
            Vec3::new(15.0, 0.4, 10.0),
            Vec3::new(21.0, 0.4, 12.0),
            Vec3::new(26.0, 0.4, 6.0),
            Vec3::new(25.0, 0.4, -3.0),
            Vec3::new(19.0, 0.4, -9.0),
            Vec3::new(11.0, 0.4, -12.0),
            Vec3::new(3.0, 0.4, -13.0),
            Vec3::new(-4.0, 0.4, -10.0),
            Vec3::new(-10.0, 0.4, -5.0),
            Vec3::new(-16.0, 0.4, -2.0),
            Vec3::new(-22.0, 0.4, 1.0),
        ],
        // Two crests: the car gets light over the dunes and lands on the next straight.
        TrackPreset::DuneRidge => vec![
            Vec3::new(-28.0, 0.4, 2.0),
            Vec3::new(-22.0, 0.6, 10.0),
            Vec3::new(-14.0, 0.9, 14.0),
            Vec3::new(-8.0, 1.6, 13.0),
            Vec3::new(-3.0, 0.5, 10.0),
            Vec3::new(2.0, 0.4, 6.0),
            Vec3::new(8.0, 0.6, 6.0),
            Vec3::new(14.0, 1.4, 4.0),
            Vec3::new(19.0, 0.5, 0.0),
            Vec3::new(24.0, 0.4, -6.0),
            Vec3::new(20.0, 0.4, -13.0),
            Vec3::new(11.0, 0.4, -17.0),
            Vec3::new(1.0, 0.4, -18.0),
            Vec3::new(-9.0, 0.4, -15.0),
            Vec3::new(-18.0, 0.4, -10.0),
            Vec3::new(-25.0, 0.4, -4.0),
        ],
        // Fast banked ring: two long straights and a lazy infield.
        TrackPreset::NeonArena => vec![
            Vec3::new(-24.0, 0.4, 0.0),
            Vec3::new(-20.0, 0.5, 9.0),
            Vec3::new(-12.0, 0.7, 14.0),
            Vec3::new(-2.0, 0.8, 15.0),
            Vec3::new(8.0, 0.7, 14.0),
            Vec3::new(17.0, 0.5, 9.0),
            Vec3::new(23.0, 0.4, 1.0),
            Vec3::new(23.0, 0.4, -7.0),
            Vec3::new(17.0, 0.4, -13.0),
            Vec3::new(8.0, 0.4, -15.0),
            Vec3::new(-2.0, 0.4, -15.0),
            Vec3::new(-12.0, 0.4, -13.0),
            Vec3::new(-20.0, 0.4, -8.0),
        ],
        _ => Vec::new(),
    }
}
