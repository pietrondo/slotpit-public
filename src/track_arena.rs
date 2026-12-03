//! The arena around the circuit: floor, neon grid, apron and outer frame.
//!
//! The floor grows with the layout, so the two very long circuits get a wide enough
//! table instead of running off the edge; the standard tracks still get the old 160 m.

use bevy::prelude::*;

use crate::track::{TrackEntity, TrackSpline};
use crate::GameState;

pub(crate) fn spawn_arena(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    track: &TrackSpline,
) {
    let bound = track.beads.iter().fold(0.0_f32, |m, b| {
        m.max(b.position.x.abs()).max(b.position.z.abs())
    });
    let half = (bound + 14.0).max(80.0);
    let side = half * 2.0;

    // Tabletop / studio arena floor with Rapier collision for desloted cars.
    let floor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.045, 0.055, 0.085),
        metallic: 0.28,
        perceptual_roughness: 0.78,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(side, side))),
        MeshMaterial3d(floor_mat),
        Transform::from_xyz(0.0, 0.0, 0.0),
        TrackEntity,
        DespawnOnExit(GameState::Racing),
    ));

    // Synthwave arena: neon floor grid, horizon pylons and coloured ground lights.
    let neon_cyan = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.85, 1.0),
        emissive: LinearRgba::new(0.6, 4.2, 6.5, 1.0),
        ..default()
    });
    let neon_magenta = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.15, 0.65),
        emissive: LinearRgba::new(6.0, 0.5, 3.4, 1.0),
        ..default()
    });
    let lines = (half / 10.0).floor() as i32;
    for i in -lines..=lines {
        let coord = i as f32 * 10.0;
        let mat = if i.rem_euclid(2) == 0 {
            &neon_cyan
        } else {
            &neon_magenta
        };
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(side, 0.03, 0.10))),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(0.0, 0.02, coord),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.10, 0.03, side))),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(coord, 0.02, 0.0),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
    }

    let ring = half * 0.9;
    for i in 0..16 {
        let angle = i as f32 / 16.0 * std::f32::consts::TAU;
        let mat = if i % 2 == 0 {
            &neon_cyan
        } else {
            &neon_magenta
        };
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.22, 7.0, 0.22))),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(angle.cos() * ring, 3.5, angle.sin() * ring),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        if i % 2 == 0 {
            commands.spawn((
                PointLight {
                    color: Color::srgb(0.25, 0.9, 1.0),
                    intensity: 90_000.0,
                    range: 55.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(angle.cos() * (ring - 6.0), 4.0, angle.sin() * (ring - 6.0)),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
    }

    // Concentric inner racing-table mat & brushed metallic apron trim.
    let apron_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.07, 0.09, 0.13),
        metallic: 0.18,
        perceptual_roughness: 0.65,
        ..default()
    });
    let apron_w = (half * 0.95).max(38.0);
    let apron_d = (half * 0.62).max(25.0);
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(apron_w, 0.015, apron_d))),
        MeshMaterial3d(apron_mat),
        Transform::from_xyz(0.0, 0.008, -2.0),
        TrackEntity,
        DespawnOnExit(GameState::Racing),
    ));
    let frame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.34, 0.44),
        metallic: 0.85,
        perceptual_roughness: 0.25,
        ..default()
    });
    let (fw, fd) = (apron_w + 0.35, apron_d + 0.5);
    for (fx, fz, sx, sz) in [
        (0.0, -2.0 + fd * 0.5, fw, 0.35),
        (0.0, -2.0 - fd * 0.5, fw, 0.35),
        (-apron_w * 0.5, -2.0, 0.35, fd),
        (apron_w * 0.5, -2.0, 0.35, fd),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(sx, 0.07, sz))),
            MeshMaterial3d(frame_mat.clone()),
            Transform::from_xyz(fx, 0.035, fz),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
    }
}
