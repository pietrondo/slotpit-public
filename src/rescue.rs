//! Helicopter recovery for a car that leaves the track over a jump.
//!
//! A car that deslots on the flat just skids and slides back into the lane. One that
//! deslots in mid-air falls off the circuit, lands on the ground, and is then picked up
//! by a marshal helicopter that puts it back on the slot. This module drives that
//! sequence; `physics` leaves crashed cars alone so the two do not fight.

use bevy::prelude::*;

use crate::car::{DeslotedState, DistanceOnTrack, SlotCar};
use crate::track::TrackSpline;
use crate::GameState;

/// Phases of the recovery, in seconds.
const FALL: f32 = 0.55;
const HOVER: f32 = 0.45;
const LIFT: f32 = 1.15;

/// Marks the helicopter root so the rescue can move it.
#[derive(Component)]
pub struct HeliRoot;

/// Spins the main rotor and the tail rotor.
#[derive(Component, Default)]
pub struct RotorSpin;

fn build_heli(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let body_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.94, 0.98),
        metallic: 0.35,
        perceptual_roughness: 0.35,
        ..default()
    });
    let dark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.11, 0.14),
        metallic: 0.55,
        perceptual_roughness: 0.40,
        ..default()
    });
    let glow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.35, 0.30),
        emissive: LinearRgba::from(Color::srgb(1.0, 0.35, 0.30)) * 6.0,
        ..default()
    });

    let body = meshes.add(Cuboid::new(1.05, 0.42, 0.46));
    let cabin = meshes.add(Sphere::new(0.30));
    let boom = meshes.add(Cuboid::new(0.95, 0.10, 0.12));
    let rotor = meshes.add(Cuboid::new(2.1, 0.035, 0.16));
    let skid = meshes.add(Cylinder::new(0.035, 1.0));

    commands
        .spawn((
            Transform::from_xyz(0.0, -60.0, 0.0).with_scale(Vec3::splat(0.5)),
            Visibility::Hidden,
            HeliRoot,
            RotorSpin,
            DespawnOnExit(GameState::Racing),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(body.clone()),
                MeshMaterial3d(body_mat.clone()),
                Transform::default(),
            ));
            p.spawn((
                Mesh3d(cabin.clone()),
                MeshMaterial3d(body_mat.clone()),
                Transform::from_xyz(0.42, 0.06, 0.0).with_scale(Vec3::new(1.2, 0.8, 0.9)),
            ));
            p.spawn((
                Mesh3d(boom.clone()),
                MeshMaterial3d(body_mat.clone()),
                Transform::from_xyz(-0.85, 0.10, 0.0),
            ));
            // Main rotor on top, tail rotor on the boom.
            for yaw in [0.0_f32, std::f32::consts::FRAC_PI_2] {
                p.spawn((
                    Mesh3d(rotor.clone()),
                    MeshMaterial3d(dark_mat.clone()),
                    Transform::from_xyz(0.0, 0.30, 0.0).with_rotation(Quat::from_rotation_y(yaw)),
                ));
            }
            p.spawn((
                Mesh3d(rotor.clone()),
                MeshMaterial3d(dark_mat.clone()),
                Transform::from_xyz(-1.30, 0.10, 0.0)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.25, 1.0, 1.0)),
            ));
            // Sling: a cable from the belly and two straps that reach the car. Without
            // them the car looked like it was floating under the helicopter.
            p.spawn((
                Mesh3d(skid.clone()),
                MeshMaterial3d(dark_mat.clone()),
                Transform::from_xyz(0.0, -0.72, 0.0).with_scale(Vec3::new(0.6, 0.9, 0.6)),
            ));
            for side in [-1.0_f32, 1.0] {
                p.spawn((
                    Mesh3d(boom.clone()),
                    MeshMaterial3d(dark_mat.clone()),
                    Transform::from_xyz(0.0, -1.28, side * 0.22)
                        .with_rotation(Quat::from_rotation_x(0.5))
                        .with_scale(Vec3::new(0.28, 0.28, 0.9)),
                ));
            }
            // Red beacon: the thing that reads as "rescue" at a glance.
            p.spawn((
                Mesh3d(cabin.clone()),
                MeshMaterial3d(glow_mat.clone()),
                Transform::from_xyz(-0.10, 0.22, 0.0).with_scale(Vec3::splat(0.16)),
            ));
            for side in [-1.0_f32, 1.0] {
                p.spawn((
                    Mesh3d(skid.clone()),
                    MeshMaterial3d(dark_mat.clone()),
                    Transform::from_xyz(0.0, -0.28, side * 0.22)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ));
            }
        });
}

pub fn spin_rotors(time: Res<Time>, mut q: Query<&mut Transform, With<RotorSpin>>) {
    for mut t in &mut q {
        t.rotate_y(time.delta_secs() * 22.0);
    }
}

/// Advances the recovery: fall to the ground, hover, then fly the car back onto the slot.
pub fn rescue_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    time: Res<Time>,
    track: Res<TrackSpline>,
    mut helis: Query<(&mut Transform, &mut Visibility), With<HeliRoot>>,
    mut cars: Query<(&mut Transform, &mut DeslotedState, &mut DistanceOnTrack, &SlotCar), Without<HeliRoot>>,
) {
    if helis.is_empty() {
        build_heli(&mut commands, &mut meshes, &mut materials);
    }

    let dt = time.delta_secs();
    let mut heli_target: Option<Vec3> = None;

    for (mut transform, mut deslot, mut dist, _car) in &mut cars {
        if !deslot.crashed || !deslot.is_desloted {
            continue;
        }

        // The helicopter puts the car back on the straight before the corner it fell
        // off, so the next attempt starts with a run-up instead of at zero speed.
        dist.distance = deslot.recover_distance;
        let (_, bead) = track.sample_at_distance(dist.distance);
        let lane = track.lane_world_position(&bead, deslot.lateral_offset) + bead.normal * 0.16;
        let ground = Vec3::new(deslot.crash_from.x, 0.08, deslot.crash_from.z);

        deslot.rescue_t += dt;
        let t = deslot.rescue_t;

        if t < FALL {
            // Free fall: it drops off the circuit and stops on the ground.
            let k = (t / FALL).clamp(0.0, 1.0);
            transform.translation = deslot.crash_from.lerp(ground, k * k);
        } else if t < FALL + HOVER {
            transform.translation = ground;
            heli_target = Some(ground + Vec3::new(0.0, 1.95, 0.0));
        } else {
            let k = ((t - FALL - HOVER) / LIFT).clamp(0.0, 1.0);
            let ease = k * k * (3.0 - 2.0 * k);
            let mut pos = ground.lerp(lane, ease);
            // Rise before settling: the arc is what reads as a lift.
            pos.y += (std::f32::consts::PI * k).sin() * 1.7;
            transform.translation = pos;
            heli_target = Some(pos + Vec3::new(0.0, 1.45, 0.0));

            if k >= 1.0 {
                transform.translation = lane;
                transform.rotation = Transform::from_translation(lane)
                    .looking_to(bead.tangent, bead.normal)
                    .rotation;
                deslot.crashed = false;
                deslot.is_desloted = false;
                deslot.timer = 0.0;
                deslot.rescue_t = 0.0;
                deslot.forward_speed = 0.0;
                deslot.lateral_speed = 0.0;
                deslot.yaw_angle = 0.0;
                deslot.yaw_rate = 0.0;
            }
        }
    }

    for (mut transform, mut visibility) in &mut helis {
        match heli_target {
            Some(target) => {
                // Bank slightly towards the target: a hovering brick looks wrong.
                transform.translation = target;
                transform.rotation = Quat::from_rotation_z(-0.06);
                *visibility = Visibility::Visible;
            }
            None => *visibility = Visibility::Hidden,
        }
    }
}

/// `--rescue-demo`: forces a jump crash shortly after the race starts, so the sequence
/// can be checked on a screenshot instead of waiting for one to happen.
pub fn rescue_demo_system(
    countdown: Res<crate::RaceStartCountdown>,
    mut done: Local<bool>,
    mut cars: Query<(&Transform, &mut DeslotedState), With<SlotCar>>,
) {
    if *done || !std::env::args().any(|a| a == "--rescue-demo") {
        return;
    }
    // Only once the lights are out, so the fall and the lift are visible.
    if countdown.remaining > 0.0 {
        return;
    }
    for (transform, mut deslot) in &mut cars {
        if deslot.is_desloted {
            continue;
        }
        deslot.is_desloted = true;
        deslot.crashed = true;
        deslot.timer = 0.0;
        deslot.rescue_t = 0.0;
        deslot.crash_from = transform.translation + Vec3::new(0.0, 1.6, 0.6);
        *done = true;
        break;
    }
}
