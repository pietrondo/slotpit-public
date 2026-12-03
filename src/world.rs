//! Studio lighting and the main 3D camera, built once at startup.

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::camera::Hdr;

use crate::{video, MainCamera};

/// The one light that casts the arena shadow map.
#[derive(Component)]
pub struct KeyLight;

/// The sun and horizon are studio scenery: hidden while the car picker shows the 3D
/// showroom behind its transparent middle column.
#[derive(Component)]
pub(crate) struct StudioBackdrop;

/// Spawns studio lighting and the main 3D perspective camera.
pub(crate) fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    video: Res<video::VideoSettings>,
) {
    // Primary warm key sun light with crisp shadows.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.55, 0.85),
            illuminance: 15_000.0,
            shadow_maps_enabled: video.shadows,
            ..default()
        },
        Transform::from_xyz(20.0, 34.0, 22.0).looking_at(Vec3::ZERO, Vec3::Y),
        KeyLight,
    ));

    // Secondary cool rim directional light to accentuate metallic car contours and curbs.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.35, 0.85, 1.0),
            illuminance: 7_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-24.0, 22.0, -18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Neutral fill from above: without it, black tyres and dark panels pick up the
    // key's magenta and the whole car reads as one tinted blob.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.97, 0.94),
            illuminance: 5_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 40.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Atmospheric arena accent lights (cyan bridge, warm amber gantry, soft violet corner).
    let accent_lights = [
        (Color::srgb(0.25, 0.82, 1.0), 3_200_000.0, Vec3::new(-18.0, 14.0, -14.0)),
        (Color::srgb(1.0, 0.65, 0.25), 2_800_000.0, Vec3::new(0.0, 11.0, 18.0)),
        (Color::srgb(0.62, 0.35, 1.0), 2_200_000.0, Vec3::new(22.0, 12.0, -12.0)),
    ];
    for (color, intensity, pos) in accent_lights {
        commands.spawn((
            PointLight {
                color,
                intensity,
                range: 120.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(pos),
        ));
    }

    // Retro sun on the horizon, sliced by dark bars: the synthwave signature.
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(17.0, 0.4))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.35, 0.45),
            emissive: LinearRgba::new(9.0, 1.8, 2.6, 1.0),
            ..default()
        })),
        Transform::from_xyz(0.0, 16.0, -120.0)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        StudioBackdrop,
    ));
    for bar in 0..5 {
        let width = 26.0 - bar as f32 * 2.0;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(width, 0.9 + bar as f32 * 0.25, 0.2))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.02, 0.01, 0.05),
                ..default()
            })),
            Transform::from_xyz(0.0, 7.5 + bar as f32 * 2.2, -119.6),
            StudioBackdrop,
        ));
    }
    // Violet horizon band under the sun.
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(220.0, 0.25, 0.25))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.35, 0.12, 0.75),
            emissive: LinearRgba::new(2.4, 0.8, 5.0, 1.0),
            ..default()
        })),
        Transform::from_xyz(0.0, 2.0, -118.0),
        StudioBackdrop,
    ));

    commands.spawn((
        Camera3d::default(),
        video.msaa_mode(),
        Tonemapping::TonyMcMapface,
        video.bloom_mode(),
        Hdr,
        DistanceFog {
            color: Color::srgba(0.12, 0.02, 0.20, 1.0),
            falloff: FogFalloff::Linear {
                start: 55.0,
                end: 210.0,
            },
            ..default()
        },
        Transform::from_xyz(0.0, 26.0, 38.0).looking_at(Vec3::ZERO, Vec3::Y),
        MainCamera,
    ));
}
