//! Two very long circuits: they are authored at twice the size of the rest, so the
//! arena floor grows with them (see `track_arena`) instead of being stretched.

use bevy::prelude::*;

use super::TrackPreset;

pub(super) fn control_points(preset: TrackPreset) -> Vec<Vec3> {
    match preset {
        // A long coastal lap: two big sweepers and a wavy top straight.
        TrackPreset::CoastlineUltra => vec![
            Vec3::new(-100.0, 0.4, -30.0),
            Vec3::new(-100.0, 0.4, 0.0),
            Vec3::new(-98.0, 0.5, 18.0),
            Vec3::new(-90.0, 0.6, 32.0),
            Vec3::new(-76.0, 0.5, 40.0),
            Vec3::new(-58.0, 0.4, 44.0),
            Vec3::new(-38.0, 0.4, 44.0),
            Vec3::new(-18.0, 0.4, 42.0),
            Vec3::new(2.0, 0.4, 40.0),
            Vec3::new(22.0, 0.5, 42.0),
            Vec3::new(42.0, 0.6, 44.0),
            Vec3::new(62.0, 0.5, 40.0),
            Vec3::new(80.0, 0.4, 32.0),
            Vec3::new(92.0, 0.5, 18.0),
            Vec3::new(99.0, 0.6, 0.0),
            Vec3::new(100.0, 0.5, -18.0),
            Vec3::new(92.0, 0.5, -32.0),
            Vec3::new(78.0, 0.4, -40.0),
            Vec3::new(60.0, 0.4, -44.0),
            Vec3::new(40.0, 0.4, -46.0),
            Vec3::new(20.0, 0.6, -46.0),
            Vec3::new(0.0, 0.8, -46.0),
            Vec3::new(-20.0, 0.6, -46.0),
            Vec3::new(-42.0, 0.5, -44.0),
            Vec3::new(-64.0, 0.4, -42.0),
            Vec3::new(-84.0, 0.4, -38.0),
        ],
        // The longest lap: long outer loop with rolling esses on both straights.
        TrackPreset::GrandTour => vec![
            Vec3::new(-110.0, 0.4, -20.0),
            Vec3::new(-110.0, 0.4, 5.0),
            Vec3::new(-105.0, 0.5, 25.0),
            Vec3::new(-92.0, 0.6, 38.0),
            Vec3::new(-74.0, 0.6, 44.0),
            Vec3::new(-54.0, 0.5, 44.0),
            Vec3::new(-34.0, 0.4, 40.0),
            Vec3::new(-16.0, 0.4, 34.0),
            Vec3::new(0.0, 0.5, 38.0),
            Vec3::new(16.0, 0.6, 44.0),
            Vec3::new(34.0, 0.5, 44.0),
            Vec3::new(54.0, 0.4, 40.0),
            Vec3::new(74.0, 0.5, 34.0),
            Vec3::new(92.0, 0.5, 24.0),
            Vec3::new(104.0, 0.6, 10.0),
            Vec3::new(110.0, 0.5, -8.0),
            Vec3::new(104.0, 0.5, -26.0),
            Vec3::new(92.0, 0.5, -38.0),
            Vec3::new(74.0, 0.4, -44.0),
            Vec3::new(54.0, 0.4, -44.0),
            Vec3::new(34.0, 0.5, -40.0),
            Vec3::new(16.0, 0.6, -34.0),
            Vec3::new(0.0, 0.8, -30.0),
            Vec3::new(-16.0, 0.6, -34.0),
            Vec3::new(-34.0, 0.5, -40.0),
            Vec3::new(-54.0, 0.4, -44.0),
            Vec3::new(-74.0, 0.4, -44.0),
            Vec3::new(-92.0, 0.5, -38.0),
            Vec3::new(-104.0, 0.4, -30.0),
        ],
        _ => Vec::new(),
    }
}
