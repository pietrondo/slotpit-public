//! Start/finish gantry, start lights and the pit stand.

use bevy::prelude::*;

use crate::track::{TrackEntity, TrackSpline};
use crate::GameState;

pub fn spawn_start_gantry(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    track: &TrackSpline,
    curb_mat: &Handle<StandardMaterial>,
) {
    // Upgraded Start / Finish gantry with truss posts, scoreboard bridge, and race start lights.
    if let Some(start_bead) = track.beads.first() {
        let binormal = start_bead
            .tangent
            .cross(start_bead.normal)
            .normalize_or_zero();
        let gantry_rot = Transform::from_translation(start_bead.position)
            .looking_to(start_bead.tangent, start_bead.normal)
            .rotation;
        let gantry_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.88, 0.94),
            metallic: 0.88,
            perceptual_roughness: 0.22,
            ..default()
        });
        let dark_housing_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.09, 0.12),
            metallic: 0.65,
            perceptual_roughness: 0.35,
            ..default()
        });
        let neon_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.1, 1.0, 0.65),
            emissive: LinearRgba::new(0.2, 2.2, 1.3, 1.0),
            ..default()
        });
        let start_light_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.15, 1.0, 0.45),
            emissive: LinearRgba::new(0.25, 3.0, 0.9, 1.0),
            ..default()
        });

        for side in [-1.52_f32, 1.52_f32] {
            let post_pos =
                start_bead.position + binormal * side + start_bead.normal * 0.95;
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.16, 1.9, 0.22))),
                MeshMaterial3d(gantry_mat.clone()),
                Transform::from_translation(post_pos).with_rotation(gantry_rot),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
            let cap_pos =
                start_bead.position + binormal * side + start_bead.normal * 1.92;
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.24, 0.14, 0.30))),
                MeshMaterial3d(neon_mat.clone()),
                Transform::from_translation(cap_pos).with_rotation(gantry_rot),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }

        let bridge_pos = start_bead.position + start_bead.normal * 1.95;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(3.36, 0.34, 0.42))),
            MeshMaterial3d(dark_housing_mat),
            Transform::from_translation(bridge_pos).with_rotation(gantry_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        let top_bar_pos = start_bead.position + start_bead.normal * 2.15;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(3.40, 0.08, 0.44))),
            MeshMaterial3d(neon_mat),
            Transform::from_translation(top_bar_pos).with_rotation(gantry_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));

        // 5 glowing start-light pods across the front & back faces of the gantry
        let light_mesh = meshes.add(Sphere::new(0.08));
        for pod in -2..=2 {
            let lateral = pod as f32 * 0.42;
            for face_dir in [-0.22_f32, 0.22_f32] {
                let pod_pos = bridge_pos + binormal * lateral + start_bead.tangent * face_dir;
                commands.spawn((
                    Mesh3d(light_mesh.clone()),
                    MeshMaterial3d(start_light_mat.clone()),
                    Transform::from_translation(pod_pos),
                    TrackEntity,
                    DespawnOnExit(GameState::Racing),
                ));
            }
        }

        // Club Scenery: 4-Bay Pit Lane / Boxengasse Garages & Race Control Tower
        let pit_center = start_bead.position + binormal * 3.9;
        let pit_wall_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.15, 0.18, 0.24),
            metallic: 0.45,
            perceptual_roughness: 0.5,
            ..default()
        });
        let pit_roof_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.28, 0.36),
            metallic: 0.75,
            perceptual_roughness: 0.28,
            ..default()
        });
        let glass_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.22, 0.34),
            emissive: LinearRgba::new(0.05, 0.25, 0.45, 1.0),
            metallic: 0.9,
            perceptual_roughness: 0.12,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.2, 1.25, 8.8))),
            MeshMaterial3d(pit_wall_mat.clone()),
            Transform::from_translation(pit_center + Vec3::Y * 0.55).with_rotation(gantry_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.8, 0.12, 9.2))),
            MeshMaterial3d(pit_roof_mat.clone()),
            Transform::from_translation(pit_center - binormal * 0.25 + Vec3::Y * 1.22)
                .with_rotation(gantry_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        let bay_colors = [
            Color::srgb(0.95, 0.18, 0.16),
            Color::srgb(0.12, 0.62, 0.98),
            Color::srgb(0.16, 0.88, 0.46),
            Color::srgb(0.98, 0.72, 0.12),
        ];
        for (idx, bay_col) in bay_colors.iter().enumerate() {
            let z_off = (idx as f32 - 1.5) * 2.1;
            let bay_mat = materials.add(StandardMaterial {
                base_color: *bay_col,
                emissive: LinearRgba::from(*bay_col) * 1.2,
                ..default()
            });
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.08, 0.75, 1.65))),
                MeshMaterial3d(bay_mat),
                Transform::from_translation(
                    pit_center - binormal * 1.12 + start_bead.tangent * z_off + Vec3::Y * 0.45,
                )
                .with_rotation(gantry_rot),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
        // Race Control Tower above the pit complex
        let tower_pos = pit_center + start_bead.tangent * 2.8 + Vec3::Y * 2.05;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.9, 1.6, 2.2))),
            MeshMaterial3d(pit_wall_mat.clone()),
            Transform::from_translation(tower_pos).with_rotation(gantry_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.05, 0.55, 2.35))),
            MeshMaterial3d(glass_mat),
            Transform::from_translation(tower_pos + Vec3::Y * 0.35).with_rotation(gantry_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));

        // 3-Tier Spectator Grandstand opposite the pit complex
        let stand_center = start_bead.position - binormal * 4.4;
        for tier in 0..3 {
            let f = tier as f32;
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.95, 0.45 + f * 0.35, 9.6))),
                MeshMaterial3d(if tier % 2 == 0 {
                    curb_mat.clone()
                } else {
                    pit_roof_mat.clone()
                }),
                Transform::from_translation(
                    stand_center - binormal * (f * 0.85) + Vec3::Y * (0.22 + f * 0.18),
                )
                .with_rotation(gantry_rot),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(3.2, 0.10, 10.0))),
            MeshMaterial3d(pit_roof_mat),
            Transform::from_translation(stand_center - binormal * 0.85 + Vec3::Y * 2.1)
                .with_rotation(gantry_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
    }
}