//! Trackside trees and sponsor billboards around the perimeter.

use bevy::prelude::*;

use crate::track::{TrackEntity, TrackSpline};
use crate::GameState;

pub fn spawn_trackside_scenery(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    track: &TrackSpline,
    mast_mat: &Handle<StandardMaterial>,
) {
    // Trackside Stylized Alpine Pines & Illuminated Sponsor Billboards safely clear of the track ribbon
    let trunk_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.20, 0.12),
        perceptual_roughness: 0.85,
        ..default()
    });
    let foliage_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.09, 0.34, 0.16),
        perceptual_roughness: 0.78,
        ..default()
    });
    let trunk_mesh = meshes.add(Cylinder::new(0.14, 0.9));
    let foliage_mesh = meshes.add(Cone::new(0.68, 2.0));
    // Trees spaced along the lap, outside the barriers and alternating sides, so
    // every circuit gets them where its ribbon actually runs.
    let mut tree_at = 10.0_f32;
    let mut tree_side = 1.0_f32;
    while tree_at < track.total_length {
        let (_, bead) = track.sample_at_distance(tree_at);
        let offset = 7.5 + (tree_at * 0.11).sin().abs() * 3.5;
        let base = track.lane_world_position(&bead, tree_side * offset) + bead.normal * 0.45;
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_mat.clone()),
            Transform::from_translation(base),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        commands.spawn((
            Mesh3d(foliage_mesh.clone()),
            MeshMaterial3d(foliage_mat.clone()),
            Transform::from_translation(base + bead.normal * 1.30),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        tree_at += 29.0;
        tree_side = -tree_side;
    }

    // Sponsor gantry billboards around the perimeter
    let sponsor_colors = [
        Color::srgb(0.12, 0.78, 1.0),
        Color::srgb(1.0, 0.28, 0.22),
        Color::srgb(0.20, 0.95, 0.55),
    ];
    for (idx, frac) in [0.18_f32, 0.52, 0.84].iter().enumerate() {
        let (_, bead) = track.sample_at_distance(track.total_length * frac);
        let right = bead.tangent.cross(bead.normal).normalize_or_zero();
        let p = track.lane_world_position(&bead, 6.6) + bead.normal * 0.95;
        let col = sponsor_colors[idx % sponsor_colors.len()];
        let sign_mat = materials.add(StandardMaterial {
            base_color: col,
            emissive: LinearRgba::from(col) * 1.15,
            ..default()
        });
        // The flat side faces the track, so it reads from the cockpit.
        let rot = Transform::from_translation(p).looking_to(-right, Vec3::Y).rotation;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(3.8, 0.95, 0.14))),
            MeshMaterial3d(sign_mat),
            Transform::from_translation(p).with_rotation(rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        for leg in [-1.6_f32, 1.6_f32] {
            let offset = rot * Vec3::new(leg, -0.35, 0.0);
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.12, 0.70, 0.14))),
                MeshMaterial3d(mast_mat.clone()),
                Transform::from_translation(p + offset).with_rotation(rot),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
    }
    // Synthwave holo arches over the circuit: two posts and a glowing bar every
    // ~60 m, alternating cyan and magenta, so each lap has landmarks.
    let holo_cyan = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.85, 1.0),
        emissive: LinearRgba::new(0.5, 3.6, 6.0, 1.0),
        ..default()
    });
    let holo_magenta = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.2, 0.7),
        emissive: LinearRgba::new(5.4, 0.6, 3.2, 1.0),
        ..default()
    });
    let arch_step = (track.total_length / 7.0).max(45.0);
    let mut at = arch_step * 0.5;
    let mut index = 0;
    while at < track.total_length {
        let (_, bead) = track.sample_at_distance(at);
        let mat = if index % 2 == 0 {
            holo_cyan.clone()
        } else {
            holo_magenta.clone()
        };
        let half = 3.9;
        for side in [-1.0_f32, 1.0] {
            let post = track.lane_world_position(&bead, half * side) + bead.normal * 1.6;
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.16, 3.2, 0.16))),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(post),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
        // The bar spans the two posts, so on a banked turn it leans with them.
        let across = track.lane_world_position(&bead, half) - track.lane_world_position(&bead, -half);
        let bar_rot = Quat::from_rotation_arc(Vec3::X, across.normalize_or_zero());
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(half * 2.0, 0.16, 0.16))),
            MeshMaterial3d(mat),
            Transform::from_translation(
                track.lane_world_position(&bead, 0.0) + bead.normal * 3.2,
            )
            .with_rotation(bar_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        at += arch_step;
        index += 1;
    }

    // Synthwave palms: dark trunks with glowing fronds, alternating sides.
    let palm_trunk = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.10, 0.30),
        metallic: 0.3,
        perceptual_roughness: 0.7,
        ..default()
    });
    let palm_frond = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.85, 0.55),
        emissive: LinearRgba::new(0.2, 3.2, 1.8, 1.0),
        ..default()
    });
    let trunk_mesh = meshes.add(Cylinder::new(0.10, 1.9));
    let frond_mesh = meshes.add(Cuboid::new(0.09, 0.05, 0.95));
    let mut palm_at = 18.0_f32;
    let mut palm_side = 1.0_f32;
    while palm_at < track.total_length {
        let (_, bead) = track.sample_at_distance(palm_at);
        let base = track.lane_world_position(&bead, 5.4 * palm_side);
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(palm_trunk.clone()),
            Transform::from_translation(base + bead.normal * 0.95),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        for k in 0..5 {
            let angle = k as f32 * std::f32::consts::TAU / 5.0;
            commands.spawn((
                Mesh3d(frond_mesh.clone()),
                MeshMaterial3d(palm_frond.clone()),
                Transform::from_translation(base + bead.normal * 1.95)
                    .with_rotation(Quat::from_rotation_y(angle) * Quat::from_rotation_x(0.45)),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
        palm_at += 70.0;
        palm_side = -palm_side;
    }

    // Floating holo crystals above the racing line: landmarks at every corner.
    let crystal_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.25, 1.0),
        emissive: LinearRgba::new(3.6, 0.8, 5.2, 1.0),
        metallic: 0.4,
        ..default()
    });
    let crystal_mesh = meshes.add(Cuboid::new(0.46, 0.46, 0.46));
    let mut crystal_at = 34.0_f32;
    let mut crystal_high = false;
    while crystal_at < track.total_length {
        let (_, bead) = track.sample_at_distance(crystal_at);
        let height = if crystal_high { 5.8 } else { 4.4 };
        commands.spawn((
            Mesh3d(crystal_mesh.clone()),
            MeshMaterial3d(crystal_mat.clone()),
            Transform::from_translation(bead.position + bead.normal * height).with_rotation(
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_4)
                    * Quat::from_rotation_z(std::f32::consts::FRAC_PI_4),
            ),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        crystal_at += 58.0;
        crystal_high = !crystal_high;
    }
}