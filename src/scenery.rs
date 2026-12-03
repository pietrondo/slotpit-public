//! Trackside synthwave scenery that moves: spinning neon rings, pulsing pylons and
//! rotating light panels.
//!
//! Everything is procedural and shares a handful of meshes and materials, so a full
//! circuit costs a few dozen entities and two material updates per frame.

use bevy::prelude::*;

use crate::track::TrackSpline;
use crate::GameState;

/// One prop every this many metres, alternating sides.
const SPACING: f32 = 48.0;

/// Rotates a prop around its own up axis.
#[derive(Component)]
pub struct Spin {
    pub speed: f32,
    pub phase: f32,
}

/// Bobs up and down, in metres per second of phase.
#[derive(Component)]
pub struct Bob {
    pub base_y: f32,
    pub amplitude: f32,
    pub phase: f32,
}

#[derive(Resource, Clone)]
pub struct PropAssets {
    ring: Handle<Mesh>,
    pylon: Handle<Mesh>,
    panel: Handle<Mesh>,
    bar: Handle<Mesh>,
    neon: Handle<StandardMaterial>,
    pylon_mat: Handle<StandardMaterial>,
    panel_mat: Handle<StandardMaterial>,
    frame_mat: Handle<StandardMaterial>,
}

fn make_assets(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> PropAssets {
    let neon = |c: Color, k: f32| StandardMaterial {
        base_color: c,
        emissive: LinearRgba::from(c) * k,
        metallic: 0.25,
        perceptual_roughness: 0.30,
        ..default()
    };

    PropAssets {
        // Torus with a thin tube: a neon ring, not a doughnut.
        ring: meshes.add(Torus::new(1.55, 1.75)),
        pylon: meshes.add(Cuboid::new(0.30, 4.6, 0.30)),
        panel: meshes.add(Cuboid::new(2.6, 1.4, 0.06)),
        bar: meshes.add(Cuboid::new(0.10, 0.10, 3.4)),
        neon: materials.add(neon(Color::srgb(1.0, 0.35, 0.85), 9.0)),
        pylon_mat: materials.add(neon(Color::srgb(0.35, 0.85, 1.0), 4.0)),
        panel_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.18),
            emissive: LinearRgba::from(Color::srgb(0.55, 0.25, 0.95)) * 2.5,
            metallic: 0.60,
            perceptual_roughness: 0.25,
            ..default()
        }),
        frame_mat: materials.add(neon(Color::srgb(0.90, 0.95, 1.0), 6.0)),
    }
}

/// A torus is authored lying in XZ; a quarter turn about X stands it up, and the yaw
/// makes each ring face a different way. Without the X turn the "standing" ring lies flat.
fn neon_ring_rotation(phase: f32) -> Quat {
    Quat::from_rotation_y(phase) * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)
}

/// Places the scenery when a race starts.
pub fn spawn_scenery_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    track: Res<TrackSpline>,
    assets: Option<Res<PropAssets>>,
) {
    // Built and used in the same run, so the first race of a session has scenery too.
    let built;
    let a: &PropAssets = match assets.as_deref() {
        Some(existing) => existing,
        None => {
            built = make_assets(&mut meshes, &mut materials);
            commands.insert_resource(built.clone());
            &built
        }
    };

    let mut distance = 26.0_f32;
    let mut side = 1.0_f32;
    let mut kind = 0usize;
    while distance < track.total_length {
        let (_, bead) = track.sample_at_distance(distance);
        let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
        let outward = bead.width * 0.5 + 5.0;
        let base = bead.position + binormal * side * outward;
        let phase = distance * 0.013;

        match kind % 3 {
            // Neon ring, standing and slowly turning.
            0 => {
                commands.spawn((
                    Mesh3d(a.ring.clone()),
                    MeshMaterial3d(a.neon.clone()),
                    Transform::from_translation(base + bead.normal * 2.2)
                        .with_rotation(neon_ring_rotation(phase)),
                    Spin {
                        speed: 0.55,
                        phase,
                    },
                    DespawnOnExit(GameState::Racing),
                ));
            }
            // Tall pylon that breathes light, with a lit bar on top.
            1 => {
                commands
                    .spawn((
                        Mesh3d(a.pylon.clone()),
                        MeshMaterial3d(a.pylon_mat.clone()),
                        Transform::from_translation(base + bead.normal * 2.3),
                        Bob {
                            base_y: 2.3,
                            amplitude: 0.35,
                            phase,
                        },
                        DespawnOnExit(GameState::Racing),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(a.bar.clone()),
                            MeshMaterial3d(a.frame_mat.clone()),
                            Transform::from_xyz(0.0, 2.4, 0.0),
                        ));
                    });
            }
            // Light panel on a post, turning like a billboard.
            _ => {
                commands.spawn((
                    Mesh3d(a.panel.clone()),
                    MeshMaterial3d(a.panel_mat.clone()),
                    Transform::from_translation(base + bead.normal * 3.0)
                        .with_rotation(Quat::from_rotation_y(phase)),
                    Spin {
                        speed: -0.35,
                        phase,
                    },
                    DespawnOnExit(GameState::Racing),
                ));
            }
        }

        side = -side;
        kind += 1;
        distance += SPACING;
    }
}

/// Turns the rings and the billboards.
pub fn spin_scenery_system(
    time: Res<Time>,
    mut props: Query<(&mut Transform, &Spin)>,
) {
    let dt = time.delta_secs();
    for (mut transform, spin) in &mut props {
        transform.rotate_y((spin.speed + spin.phase * 0.0) * dt);
    }
}

/// Bobs the pylons and pushes the neon brightness around, so the trackside breathes.
pub fn animate_scenery_system(
    time: Res<Time>,
    assets: Option<Res<PropAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut bobbers: Query<(&mut Transform, &Bob)>,
) {
    let t = time.elapsed_secs();
    for (mut transform, bob) in &mut bobbers {
        transform.translation.y = bob.base_y + (t * 1.1 + bob.phase).sin() * bob.amplitude;
    }

    let Some(a) = assets else { return };
    // One shared material per prop family: a single write pulses them all together,
    // which reads as a system rather than as thousands of independent lights.
    let pulse = 0.5 + 0.5 * (t * 1.7).sin();
    if let Some(mut mat) = materials.get_mut(&a.neon) {
        mat.emissive = LinearRgba::from(Color::srgb(1.0, 0.35, 0.85)) * (5.0 + 7.0 * pulse);
    }
    if let Some(mut mat) = materials.get_mut(&a.pylon_mat) {
        let swing = 0.5 + 0.5 * (t * 2.3 + 1.1).sin();
        mat.emissive = LinearRgba::from(Color::srgb(0.35, 0.85, 1.0)) * (1.5 + 5.0 * swing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neon_ring_stands_upright() {
        let axis = neon_ring_rotation(0.7) * Vec3::Y;
        assert!(
            axis.y.abs() < 0.001,
            "the ring axis must stay horizontal, got {axis:?}"
        );
    }
}
