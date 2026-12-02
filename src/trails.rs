//! Neon light trails behind the cars: the signature synthwave detail.
//!
//! Each car drops a short emissive segment every few frames; segments shrink and
//! disappear, so the trail is a cheap particle ribbon with no custom shader.

use bevy::prelude::*;

use crate::car::{DeslotedState, SlotCar};
use crate::GameState;

const SPAWN_EVERY: f32 = 0.045;
const SEGMENT_LIFE: f32 = 0.72;

#[derive(Resource)]
pub struct TrailAssets {
    mesh: Handle<Mesh>,
    /// One emissive material per lane position, so the four trails stay distinguishable.
    materials: [Handle<StandardMaterial>; 4],
}

#[derive(Component)]
pub struct TrailSegment {
    life: f32,
}

pub fn setup_trail_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let colours = [
        Color::srgb(0.20, 0.95, 1.00), // cyan
        Color::srgb(1.00, 0.25, 0.85), // magenta
        Color::srgb(1.00, 0.78, 0.25), // amber
        Color::srgb(0.65, 0.45, 1.00), // violet
    ];
    let materials = colours.map(|c| {
        materials.add(StandardMaterial {
            base_color: c,
            emissive: LinearRgba::from(c) * 6.0,
            unlit: true,
            ..default()
        })
    });

    commands.insert_resource(TrailAssets {
        mesh: meshes.add(Cuboid::new(0.075, 0.012, 0.46)),
        materials,
    });
}

pub fn spawn_trail_system(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<TrailAssets>>,
    mut accumulator: Local<f32>,
    cars: Query<(&Transform, &SlotCar, Option<&DeslotedState>)>,
) {
    let Some(assets) = assets else {
        return;
    };
    *accumulator += time.delta_secs();
    if *accumulator < SPAWN_EVERY {
        return;
    }
    *accumulator = 0.0;

    for (transform, car, deslot) in &cars {
        if deslot.map(|d| d.is_desloted).unwrap_or(false) {
            continue;
        }
        let forward = transform.forward().as_vec3();
        // Just behind the car, at track height: a ribbon lying on the slot.
        let at = transform.translation - forward * 0.42 + Vec3::Y * -0.14;
        let rotation = Quat::from_rotation_y(transform.rotation.to_euler(EulerRot::YXZ).0);
        commands.spawn((
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.materials[car.id as usize % 4].clone()),
            Transform::from_translation(at)
                .with_rotation(rotation)
                .with_scale(Vec3::splat(1.0)),
            TrailSegment { life: SEGMENT_LIFE },
            DespawnOnExit(GameState::Racing),
        ));
    }
}

pub fn update_trail_system(
    mut commands: Commands,
    time: Res<Time>,
    mut segments: Query<(Entity, &mut TrailSegment, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut segment, mut transform) in &mut segments {
        segment.life -= dt;
        if segment.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let t = (segment.life / SEGMENT_LIFE).clamp(0.0, 1.0);
        // Thin out as it dies: reads as a fade without per-segment materials.
        transform.scale = Vec3::new(t, t, 0.55 + 0.45 * t);
    }
}
