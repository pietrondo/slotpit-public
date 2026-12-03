//! UFOs with a grey pilot, cruising above a few synthwave circuits.

use bevy::prelude::*;

use crate::track::{TrackEntity, TrackSpline};
use crate::GameState;

/// A saucer that follows the circuit: `distance` along the lap, `offset` metres to
/// the side of the ribbon and `height` above the surface.
#[derive(Component)]
pub struct UfoDrift {
    pub distance: f32,
    pub speed: f32,
    pub offset: f32,
    pub height: f32,
    pub phase: f32,
}

/// Circuits where a saucer is part of the skyline.
pub fn has_ufos(track: &TrackSpline) -> bool {
    use crate::track::TrackPreset;
    matches!(
        track.preset,
        TrackPreset::NeonSunset
            | TrackPreset::VaporwaveBay
            | TrackPreset::GridZero
            | TrackPreset::NeonArena
            | TrackPreset::NeonSerpentine
            | TrackPreset::Velodrome
            | TrackPreset::Parabolica
    )
}

pub fn spawn_ufos(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    track: &TrackSpline,
) {
    if !has_ufos(track) {
        return;
    }

    let hull = materials.add(StandardMaterial {
        base_color: Color::srgb(0.64, 0.68, 0.76),
        metallic: 0.85,
        perceptual_roughness: 0.28,
        ..default()
    });
    let lamp = materials.add(StandardMaterial {
        base_color: Color::srgb(0.35, 1.0, 0.85),
        emissive: LinearRgba::new(0.6, 5.5, 4.2, 1.0),
        ..default()
    });
    let skin = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.70, 0.63),
        perceptual_roughness: 0.55,
        ..default()
    });
    let eye = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.02, 0.03),
        perceptual_roughness: 0.2,
        ..default()
    });

    let saucer = meshes.add(Cylinder::new(1.7, 0.30));
    let rim = meshes.add(Torus::new(1.30, 1.66));
    let head = meshes.add(Sphere::new(0.26));
    let torso = meshes.add(Capsule3d::new(0.13, 0.30));
    let eye_mesh = meshes.add(Sphere::new(0.065));

    // Three saucers spread around the lap, just outside the barriers: from the
    // chase camera one of them is always passing somewhere ahead.
    let spots = [
        (40.0_f32, 6.5_f32, 7.0_f32, 0.0_f32),
        (130.0, -7.5, 8.5, 2.1),
        (220.0, 8.0, 6.0, 4.0),
    ];

    for (distance, offset, height, phase) in spots {
        commands
            .spawn((
                Mesh3d(saucer.clone()),
                MeshMaterial3d(hull.clone()),
                Transform::from_xyz(0.0, height, 0.0),
                UfoDrift {
                    distance: distance.rem_euclid(track.total_length.max(1.0)),
                    speed: 7.0 + phase * 0.4,
                    offset,
                    height,
                    phase,
                },
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ))
            .with_children(|s| {
                // Glowing rim under the hull.
                s.spawn((
                    Mesh3d(rim.clone()),
                    MeshMaterial3d(lamp.clone()),
                    Transform::from_xyz(0.0, -0.06, 0.0)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ));
                // The pilot: grey body, big head, two black eyes, standing in the well.
                s.spawn((
                    Mesh3d(torso.clone()),
                    MeshMaterial3d(skin.clone()),
                    Transform::from_xyz(0.0, 0.30, 0.0),
                ));
                s.spawn((
                    Mesh3d(head.clone()),
                    MeshMaterial3d(skin.clone()),
                    Transform::from_xyz(0.0, 0.62, 0.0),
                ));
                for side in [-1.0_f32, 1.0] {
                    s.spawn((
                        Mesh3d(eye_mesh.clone()),
                        MeshMaterial3d(eye.clone()),
                        Transform::from_xyz(0.08 * side, 0.64, 0.22),
                    ));
                }
            });
    }
}

/// Cruises each saucer along the lap with a soft bob, banking into the turns.
pub fn ufo_drift_system(
    time: Res<Time>,
    track: Res<TrackSpline>,
    mut ufos: Query<(&mut Transform, &UfoDrift)>,
) {
    let t = time.elapsed_secs();
    for (mut transform, ufo) in &mut ufos {
        let (_, bead) = track.sample_at_distance(ufo.distance + t * ufo.speed);
        let pos = track.lane_world_position(&bead, ufo.offset)
            + bead.normal * ufo.height
            + Vec3::Y * ((t * 1.3 + ufo.phase).sin() * 0.25);
        transform.translation = pos;
        transform.rotation = Transform::from_translation(pos)
            .looking_to(bead.tangent, Vec3::Y)
            .rotation
            * Quat::from_rotation_z(0.10);
    }
}
