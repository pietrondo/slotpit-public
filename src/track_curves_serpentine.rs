//! Two serpentine circuits: long waves instead of a plain oval.

use bevy::prelude::*;

use super::TrackPreset;

pub(super) fn control_points(preset: TrackPreset) -> Vec<Vec3> {
    match preset {
        // A snake in a box: four stacked runs joined by tight end turns.
        TrackPreset::SerpentineRun => vec![
            Vec3::new(-50.0, 0.4, -34.0),
            Vec3::new(-34.0, 0.5, -38.0),
            Vec3::new(-18.0, 0.6, -36.0),
            Vec3::new(-2.0, 0.5, -30.0),
            Vec3::new(14.0, 0.6, -26.0),
            Vec3::new(30.0, 0.7, -28.0),
            Vec3::new(42.0, 0.8, -22.0),
            Vec3::new(48.0, 0.9, -10.0),
            Vec3::new(40.0, 1.0, 0.0),
            Vec3::new(24.0, 1.1, -2.0),
            Vec3::new(8.0, 1.0, -6.0),
            Vec3::new(-8.0, 0.9, -4.0),
            Vec3::new(-24.0, 0.8, 0.0),
            Vec3::new(-38.0, 0.8, 6.0),
            Vec3::new(-46.0, 0.9, 14.0),
            Vec3::new(-40.0, 1.0, 22.0),
            Vec3::new(-28.0, 1.0, 26.0),
            Vec3::new(-12.0, 0.9, 22.0),
            Vec3::new(4.0, 0.8, 18.0),
            Vec3::new(20.0, 0.9, 22.0),
            Vec3::new(36.0, 1.0, 26.0),
            Vec3::new(48.0, 0.9, 32.0),
            Vec3::new(40.0, 0.8, 40.0),
            Vec3::new(24.0, 0.7, 42.0),
            Vec3::new(6.0, 0.6, 40.0),
            Vec3::new(-12.0, 0.6, 38.0),
            Vec3::new(-30.0, 0.6, 36.0),
            Vec3::new(-44.0, 0.5, 30.0),
            Vec3::new(-50.0, 0.5, 18.0),
            Vec3::new(-54.0, 0.4, 2.0),
            Vec3::new(-54.0, 0.4, -16.0),
        ],
        // Out along one long wave, back along a straight return: a rolling S every lap.
        TrackPreset::NeonSerpentine => vec![
            Vec3::new(-88.0, 0.4, -20.0),
            Vec3::new(-70.0, 0.5, -26.0),
            Vec3::new(-52.0, 0.7, -30.0),
            Vec3::new(-34.0, 0.9, -24.0),
            Vec3::new(-17.0, 1.1, -12.0),
            Vec3::new(0.0, 1.3, 0.0),
            Vec3::new(17.0, 1.2, 12.0),
            Vec3::new(35.0, 1.0, 20.0),
            Vec3::new(55.0, 0.8, 22.0),
            Vec3::new(73.0, 0.6, 16.0),
            Vec3::new(85.0, 0.5, 6.0),
            Vec3::new(90.0, 0.4, -8.0),
            Vec3::new(86.0, 0.4, -22.0),
            Vec3::new(74.0, 0.5, -34.0),
            Vec3::new(56.0, 0.6, -42.0),
            Vec3::new(36.0, 0.7, -44.0),
            Vec3::new(16.0, 0.8, -44.0),
            Vec3::new(-4.0, 0.9, -44.0),
            Vec3::new(-24.0, 1.0, -44.0),
            Vec3::new(-44.0, 0.9, -42.0),
            Vec3::new(-62.0, 0.8, -38.0),
            Vec3::new(-76.0, 0.7, -34.0),
            Vec3::new(-86.0, 0.5, -28.0),
        ],
        _ => unreachable!("serpentine layouts cover exactly these presets"),
    }
}
