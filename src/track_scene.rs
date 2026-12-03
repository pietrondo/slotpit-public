//! The circuit as scenery: deck, curbs, barriers, lights and the scenery around it.

use bevy::prelude::*;

use crate::track::{TrackEntity, TrackSpline, build_checkered_curb_meshes, build_ribbon_mesh,
    build_strip_mesh, build_switch_zone_strip_mesh, build_x_crossover_rails_mesh};
use crate::{GameState, RaceConfig};
use crate::track_gantry::spawn_start_gantry;
use crate::track_scenery::spawn_trackside_scenery;

/// Builds the procedural 3D meshes, slot rail strips, gantry, and Rapier track colliders.
pub fn spawn_track_environment(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<RaceConfig>,
    mut track_res: ResMut<TrackSpline>,
) {
    let track = TrackSpline::from_preset(config.track_preset);
    *track_res = track.clone();

    // Tabletop / studio arena floor with Rapier collision for desloted cars.
    crate::track_arena::spawn_arena(&mut commands, &mut meshes, &mut materials, &track);


    // Procedural dark asphalt track deck mesh.
    let deck_mesh = build_ribbon_mesh(&track, 0.0, 1.0, 0.0, 0.09);
    let (deck_color, deck_roughness) = track.surface.deck();
    let deck_mat = materials.add(StandardMaterial {
        base_color: deck_color,
        metallic: 0.22,
        perceptual_roughness: deck_roughness,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(deck_mesh)),
        MeshMaterial3d(deck_mat),
        Transform::IDENTITY,
        TrackEntity,
        DespawnOnExit(GameState::Racing),
    ));

    // Center lane divider & glowing emerald lane-switch crossover zones.
    let divider_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.45, 0.50, 0.60),
        metallic: 0.4,
        perceptual_roughness: 0.5,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(build_strip_mesh(&track, 0.0, 0.018, 0.009))),
        MeshMaterial3d(divider_mat),
        Transform::IDENTITY,
        TrackEntity,
        DespawnOnExit(GameState::Racing),
    ));

    let switch_mesh = build_switch_zone_strip_mesh(&track, 0.0, 0.045, 0.011);
    let switch_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.95, 0.55),
        emissive: LinearRgba::new(0.15, 1.4, 0.65, 1.0),
        metallic: 0.5,
        perceptual_roughness: 0.25,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(switch_mesh)),
        MeshMaterial3d(switch_mat),
        Transform::IDENTITY,
        TrackEntity,
        DespawnOnExit(GameState::Racing),
    ));

    // Recessed slot grooves, twin metallic power braids, and glowing guide rails per lane.
    let groove_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.02, 0.03),
        perceptual_roughness: 0.9,
        ..default()
    });
    let braid_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.78, 0.68),
        metallic: 0.96,
        perceptual_roughness: 0.16,
        ..default()
    });
    let rail_colors = [
        Color::srgb(0.15, 0.85, 1.0),
        Color::srgb(1.0, 0.55, 0.15),
    ];
    for (lane_idx, &offset) in track.lane_offsets.iter().enumerate() {
        commands.spawn((
            Mesh3d(meshes.add(build_strip_mesh(&track, offset, 0.030, 0.008))),
            MeshMaterial3d(groove_mat.clone()),
            Transform::IDENTITY,
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));

        for braid_dx in [-0.038_f32, 0.038_f32] {
            commands.spawn((
                Mesh3d(meshes.add(build_strip_mesh(&track, offset + braid_dx, 0.011, 0.010))),
                MeshMaterial3d(braid_mat.clone()),
                Transform::IDENTITY,
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }

        let rail_mat = materials.add(StandardMaterial {
            base_color: rail_colors[lane_idx],
            emissive: LinearRgba::from(rail_colors[lane_idx]) * 1.45,
            metallic: 0.85,
            perceptual_roughness: 0.18,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(build_strip_mesh(&track, offset, 0.014, 0.012))),
            MeshMaterial3d(rail_mat),
            Transform::IDENTITY,
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
    }

    // Digital X-Crossover diagonal slot grooves, copper braids & solenoid gate transceivers.
    commands.spawn((
        Mesh3d(meshes.add(build_x_crossover_rails_mesh(&track, 0.028, 0.009))),
        MeshMaterial3d(groove_mat),
        Transform::IDENTITY,
        TrackEntity,
        DespawnOnExit(GameState::Racing),
    ));
    commands.spawn((
        Mesh3d(meshes.add(build_x_crossover_rails_mesh(&track, 0.012, 0.0115))),
        MeshMaterial3d(braid_mat),
        Transform::IDENTITY,
        TrackEntity,
        DespawnOnExit(GameState::Racing),
    ));

    let gate_box_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.14, 0.20),
        metallic: 0.7,
        perceptual_roughness: 0.3,
        ..default()
    });
    let gate_led_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 1.0, 0.65),
        emissive: LinearRgba::new(0.25, 2.6, 1.2, 1.0),
        ..default()
    });
    let gate_box_mesh = meshes.add(Cuboid::new(0.18, 0.10, 0.32));
    let gate_led_mesh = meshes.add(Cuboid::new(0.12, 0.03, 0.22));
    let n_beads = track.beads.len();
    for i in 0..n_beads {
        let prev = &track.beads[(i + n_beads - 1) % n_beads];
        let curr = &track.beads[i];
        if curr.can_switch_lane && !prev.can_switch_lane {
            let binormal = curr.tangent.cross(curr.normal).normalize_or_zero();
            let rot = Transform::from_translation(curr.position)
                .looking_to(curr.tangent, curr.normal)
                .rotation;
            for side in [-1.06_f32, 1.06_f32] {
                let box_pos = curr.position + binormal * side + curr.normal * 0.05;
                commands.spawn((
                    Mesh3d(gate_box_mesh.clone()),
                    MeshMaterial3d(gate_box_mat.clone()),
                    Transform::from_translation(box_pos).with_rotation(rot),
                    TrackEntity,
                    DespawnOnExit(GameState::Racing),
                ));
                commands.spawn((
                    Mesh3d(gate_led_mesh.clone()),
                    MeshMaterial3d(gate_led_mat.clone()),
                    Transform::from_translation(box_pos + curr.normal * 0.06).with_rotation(rot),
                    TrackEntity,
                    DespawnOnExit(GameState::Racing),
                ));
            }
        }
    }

    // Alternating red-and-white checkered FIA curbs + outer metallic safety guardrails & neon trim.
    let curb_red_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.14, 0.16),
        metallic: 0.2,
        perceptual_roughness: 0.42,
        ..default()
    });
    let curb_white_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.93, 0.94, 0.96),
        metallic: 0.15,
        perceptual_roughness: 0.45,
        ..default()
    });
    let barrier_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.21, 0.27),
        metallic: 0.78,
        perceptual_roughness: 0.32,
        ..default()
    });

    for (side_idx, side) in [-1.0_f32, 1.0_f32].iter().enumerate() {
        let (red_curb_mesh, white_curb_mesh) =
            build_checkered_curb_meshes(&track, side * 1.24, 0.11, 0.025);
        commands.spawn((
            Mesh3d(meshes.add(red_curb_mesh)),
            MeshMaterial3d(curb_red_mat.clone()),
            Transform::IDENTITY,
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        commands.spawn((
            Mesh3d(meshes.add(white_curb_mesh)),
            MeshMaterial3d(curb_white_mat.clone()),
            Transform::IDENTITY,
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));

        // Outer drift shoulder outside curbs + guardrail wall & glowing LED rim strip
        let shoulder_mat = materials.add(StandardMaterial {
            base_color: Color::srgb(0.085, 0.095, 0.125),
            metallic: 0.18,
            perceptual_roughness: 0.72,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(build_strip_mesh(&track, side * 1.35, 0.11, 0.005))),
            MeshMaterial3d(shoulder_mat),
            Transform::IDENTITY,
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));

        let wall_mesh = build_ribbon_mesh(&track, side * 1.46, 0.038, 0.22, 0.22);
        commands.spawn((
            Mesh3d(meshes.add(wall_mesh)),
            MeshMaterial3d(barrier_mat.clone()),
            Transform::IDENTITY,
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));

        let rim_color = rail_colors[side_idx];
        let rim_mat = materials.add(StandardMaterial {
            base_color: rim_color,
            emissive: LinearRgba::from(rim_color) * 1.15,
            metallic: 0.6,
            perceptual_roughness: 0.2,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(build_strip_mesh(&track, side * 1.46, 0.022, 0.226))),
            MeshMaterial3d(rim_mat),
            Transform::IDENTITY,
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
    }

    // Stacked red-and-white corner tire barriers on sharp outer apexes.
    let tire_mesh = meshes.add(Cylinder::new(0.12, 0.14));
    for i in (0..track.beads.len()).step_by(3) {
        let bead = &track.beads[i];
        if bead.curvature <= 0.088 {
            continue;
        }
        let next_bead = &track.beads[(i + 2) % track.beads.len()];
        let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
        let turn_dot = (next_bead.tangent - bead.tangent).dot(binormal);
        if turn_dot.abs() < 1e-4 {
            continue;
        }
        let outward_side = -turn_dot.signum();
        let base_pos = bead.position + binormal * (outward_side * 1.32);
        let tire_mat = if (i / 3) % 2 == 0 {
            curb_red_mat.clone()
        } else {
            curb_white_mat.clone()
        };
        for tier in [0.07_f32, 0.21_f32] {
            commands.spawn((
                Mesh3d(tire_mesh.clone()),
                MeshMaterial3d(tire_mat.clone()),
                Transform::from_translation(base_pos + bead.normal * tier),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
    }

    // Structural support columns and crossbeams on elevated bridge sections.
    let step = 2;
    let pillar_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.33, 0.42),
        metallic: 0.85,
        perceptual_roughness: 0.26,
        ..default()
    });
    for (i, a) in track.beads.iter().enumerate().step_by(step) {
        let b = &track.beads[(i + step) % track.beads.len()];
        let mid = (a.position + b.position) * 0.5;
        let seg_vec = b.position - a.position;
        let dir = seg_vec.normalize_or_zero();
        let binormal = dir.cross(a.normal).normalize_or_zero();

        // Add twin support columns + crossbeam on elevated bridge sections.
        if mid.y > 0.75 && i % 12 == 0 {
            let pillar_h = mid.y;
            for side in [-0.95_f32, 0.95_f32] {
                let col_pos = Vec3::new(
                    mid.x + binormal.x * side,
                    pillar_h * 0.5 - 0.08,
                    mid.z + binormal.z * side,
                );
                commands.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.11, pillar_h))),
                    MeshMaterial3d(pillar_mat.clone()),
                    Transform::from_translation(col_pos),
                    TrackEntity,
                    DespawnOnExit(GameState::Racing),
                ));
            }
            let beam_rot = Transform::from_translation(mid).looking_to(dir, Vec3::Y).rotation;
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.25, 0.14, 0.18))),
                MeshMaterial3d(pillar_mat.clone()),
                Transform::from_xyz(mid.x, pillar_h - 0.14, mid.z).with_rotation(beam_rot),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
    }

    spawn_start_gantry(&mut commands, &mut meshes, &mut materials, &track, &curb_red_mat);


    // 4 Tall Stadium LED Floodlight Towers framing the circuit
    let flood_mast_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.36, 0.44),
        metallic: 0.85,
        perceptual_roughness: 0.25,
        ..default()
    });
    let flood_led_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.98, 1.0),
        emissive: LinearRgba::new(3.8, 3.9, 4.2, 1.0),
        ..default()
    });
    for (fx, fz) in [
        (-28.0_f32, 20.0_f32),
        (28.0_f32, 20.0_f32),
        (-28.0_f32, -22.0_f32),
        (28.0_f32, -22.0_f32),
    ] {
        let tower_rot = Transform::from_xyz(fx, 11.2, fz)
            .looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y)
            .rotation;
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.18, 11.5))),
            MeshMaterial3d(flood_mast_mat.clone()),
            Transform::from_xyz(fx, 5.75, fz),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.2, 0.65, 0.32))),
            MeshMaterial3d(flood_led_mat.clone()),
            Transform::from_xyz(fx, 11.4, fz).with_rotation(tower_rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
    }

    // 2 Intermediate Illuminated Sector Timing Gantries (S1 & S2)
    let sector_colors = [
        Color::srgb(0.15, 0.88, 1.0),
        Color::srgb(1.0, 0.52, 0.16),
    ];
    for (s_idx, sec_col) in sector_colors.iter().enumerate() {
        let b_idx = (track.beads.len() * (s_idx + 1) / 3).min(track.beads.len().saturating_sub(1));
        let bead = &track.beads[b_idx];
        let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
        let rot = Transform::from_translation(bead.position)
            .looking_to(bead.tangent, bead.normal)
            .rotation;
        let sec_mat = materials.add(StandardMaterial {
            base_color: *sec_col,
            emissive: LinearRgba::from(*sec_col) * 1.9,
            ..default()
        });
        for side in [-1.48_f32, 1.48_f32] {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.11, 1.45, 0.14))),
                MeshMaterial3d(flood_mast_mat.clone()),
                Transform::from_translation(bead.position + binormal * side + bead.normal * 0.72)
                    .with_rotation(rot),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(3.15, 0.16, 0.22))),
            MeshMaterial3d(sec_mat),
            Transform::from_translation(bead.position + bead.normal * 1.48).with_rotation(rot),
            TrackEntity,
            DespawnOnExit(GameState::Racing),
        ));
    }

    // Corner entry chevron warning boards + elevated bridge viaduct safety rails
    let chevron_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.72, 0.12),
        emissive: LinearRgba::new(1.8, 1.1, 0.1, 1.0),
        ..default()
    });
    let rail_post_mesh = meshes.add(Cuboid::new(0.05, 0.34, 0.06));
    let n_b = track.beads.len();
    for i in 0..n_b {
        let prev = &track.beads[(i + n_b - 1) % n_b];
        let curr = &track.beads[i];
        let binormal = curr.tangent.cross(curr.normal).normalize_or_zero();

        if curr.curvature > 0.072 && prev.curvature <= 0.072 {
            let next_b = &track.beads[(i + 3) % n_b];
            let turn_dot = (next_b.tangent - curr.tangent).dot(binormal);
            let out_side = if turn_dot.abs() > 1e-4 { -turn_dot.signum() } else { 1.0 };
            let board_pos = curr.position + binormal * (out_side * 1.62) + curr.normal * 0.42;
            let rot = Transform::from_translation(board_pos)
                .looking_to(curr.tangent, curr.normal)
                .rotation;
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.06, 0.36, 0.78))),
                MeshMaterial3d(chevron_mat.clone()),
                Transform::from_translation(board_pos).with_rotation(rot),
                TrackEntity,
                DespawnOnExit(GameState::Racing),
            ));
        }

        if curr.position.y > 1.45 && i % 4 == 0 {
            let rot = Transform::from_translation(curr.position)
                .looking_to(curr.tangent, curr.normal)
                .rotation;
            for side in [-1.47_f32, 1.47_f32] {
                commands.spawn((
                    Mesh3d(rail_post_mesh.clone()),
                    MeshMaterial3d(flood_mast_mat.clone()),
                    Transform::from_translation(curr.position + binormal * side + curr.normal * 0.32)
                        .with_rotation(rot),
                    TrackEntity,
                    DespawnOnExit(GameState::Racing),
                ));
            }
        }
    }

    spawn_trackside_scenery(&mut commands, &mut meshes, &mut materials, &track, &flood_mast_mat);
    crate::track_ufo::spawn_ufos(&mut commands, &mut meshes, &mut materials, &track);
}
