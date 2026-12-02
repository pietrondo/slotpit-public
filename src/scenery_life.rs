//! Life outside the barriers: a turning ferris wheel, traffic on a parallel road and
//! small crowds that sway. Synthwave palette, procedural, no assets.

use bevy::prelude::*;

use crate::track::TrackSpline;
use crate::GameState;

/// Distance between two "life" clusters.
const SPACING: f32 = 130.0;

#[derive(Resource, Clone)]
pub struct LifeAssets {
    ring: Handle<Mesh>,
    spoke: Handle<Mesh>,
    pod: Handle<Mesh>,
    car: Handle<Mesh>,
    lamp: Handle<Mesh>,
    person: Handle<Mesh>,
    neon: Handle<StandardMaterial>,
    metal: Handle<StandardMaterial>,
    body: Handle<StandardMaterial>,
    head: Handle<StandardMaterial>,
    clothes: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct FerrisSpin {
    pub speed: f32,
}

/// A pod riding the wheel: it orbits the hub instead of turning on the spot.
#[derive(Component)]
pub struct FerrisOrbit {
    pub radius: f32,
    pub angle: f32,
    pub speed: f32,
}

/// A car on the service road beside the circuit.
#[derive(Component)]
pub struct Traffic {
    pub distance: f32,
    pub speed: f32,
    pub offset: f32,
}

/// A figure in the crowd, leaning from side to side.
#[derive(Component)]
pub struct Sway {
    pub phase: f32,
    pub height: f32,
}

fn make_assets(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> LifeAssets {
    let neon = |c: Color, k: f32| StandardMaterial {
        base_color: c,
        emissive: LinearRgba::from(c) * k,
        metallic: 0.30,
        perceptual_roughness: 0.35,
        ..default()
    };
    LifeAssets {
        ring: meshes.add(Torus::new(3.4, 3.9)),
        spoke: meshes.add(Cuboid::new(0.12, 6.6, 0.12)),
        pod: meshes.add(Cuboid::new(0.55, 0.7, 0.55)),
        car: meshes.add(Cuboid::new(2.6, 0.85, 1.15)),
        lamp: meshes.add(Cuboid::new(0.28, 0.20, 0.9)),
        person: meshes.add(Capsule3d::new(0.12, 0.42)),
        neon: materials.add(neon(Color::srgb(1.0, 0.35, 0.85), 7.0)),
        metal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.34, 0.42),
            metallic: 0.80,
            perceptual_roughness: 0.35,
            ..default()
        }),
        body: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.14, 0.22),
            metallic: 0.60,
            perceptual_roughness: 0.30,
            ..default()
        }),
        head: materials.add(neon(Color::srgb(0.95, 0.95, 1.0), 9.0)),
        clothes: materials.add(neon(Color::srgb(0.35, 0.85, 1.0), 1.6)),
    }
}

/// A torus is authored lying in XZ; the spokes and pods turn in XY, so the rim needs a
/// quarter turn about X or it renders edge-on from the track and reads as invisible.
fn ferris_rim_transform() -> Transform {
    Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
}

fn spawn_ferris(p: &mut ChildSpawnerCommands, a: &LifeAssets) {
    p.spawn((
        Mesh3d(a.ring.clone()),
        MeshMaterial3d(a.neon.clone()),
        ferris_rim_transform(),
        FerrisSpin { speed: 0.10 },
    ));
    for k in 0..8 {
        let angle = k as f32 * std::f32::consts::TAU / 8.0;
        p.spawn((
            Mesh3d(a.spoke.clone()),
            MeshMaterial3d(a.metal.clone()),
            Transform::from_rotation(Quat::from_rotation_z(angle)),
            FerrisSpin { speed: 0.10 },
        ));
        let arm = Vec3::new(angle.cos(), angle.sin(), 0.0) * 3.3;
        p.spawn((
            Mesh3d(a.pod.clone()),
            MeshMaterial3d(a.neon.clone()),
            Transform::from_translation(arm),
            FerrisOrbit {
                radius: 3.3,
                angle,
                speed: 0.10,
            },
        ));
    }
}

/// Places the life clusters when a race starts.
pub fn spawn_life_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    track: Res<TrackSpline>,
    assets: Option<Res<LifeAssets>>,
) {
    let built;
    let a: &LifeAssets = match assets.as_deref() {
        Some(existing) => existing,
        None => {
            built = make_assets(&mut meshes, &mut materials);
            commands.insert_resource(built.clone());
            &built
        }
    };

    let mut distance = 60.0_f32;
    let mut side = 1.0_f32;
    while distance < track.total_length {
        let (_, bead) = track.sample_at_distance(distance);
        let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
        let base = bead.position + binormal * side * (bead.width * 0.5 + 14.0);

        // Ferris wheel, standing on the ground.
        commands
            .spawn((
                Transform::from_translation(base + bead.normal * 5.0)
                    .with_rotation(Quat::from_axis_angle(
                        Vec3::Y,
                        binormal.z.atan2(binormal.x) + std::f32::consts::FRAC_PI_2,
                    )),
                Visibility::default(),
                DespawnOnExit(GameState::Racing),
            ))
            .with_children(|p| spawn_ferris(p, a));

        // A crowd along the fence, between the wheel and the track.
        for k in 0..6 {
            let along = binormal * (k as f32 - 2.5) * 1.1;
            commands.spawn((
                Mesh3d(a.person.clone()),
                MeshMaterial3d(a.clothes.clone()),
                Transform::from_translation(
                    base + bead.normal * 0.9 + bead.tangent * 0.0 + along,
                ),
                Sway {
                    phase: distance * 0.05 + k as f32 * 1.3,
                    height: 0.9,
                },
                DespawnOnExit(GameState::Racing),
            ));
        }

        // Traffic: two cars running the service road on the opposite side.
        for k in 0..2 {
            let lane = -side * (bead.width * 0.5 + 11.0 + k as f32 * 3.2);
            commands
                .spawn((
                    Mesh3d(a.car.clone()),
                    MeshMaterial3d(a.body.clone()),
                    Transform::from_translation(base),
                    Traffic {
                        distance: distance + k as f32 * 40.0,
                        speed: 3.5 + k as f32 * 2.0,
                        offset: lane,
                    },
                    DespawnOnExit(GameState::Racing),
                ))
                .with_children(|p| {
                    // Cabin on top and headlights in front: without them the box reads
                    // as a flying cube from the grandstand.
                    p.spawn((
                        Mesh3d(a.pod.clone()),
                        MeshMaterial3d(a.body.clone()),
                        Transform::from_xyz(-0.15, 0.62, 0.0).with_scale(Vec3::new(2.1, 0.9, 1.5)),
                    ));
                    p.spawn((
                        Mesh3d(a.lamp.clone()),
                        MeshMaterial3d(a.head.clone()),
                        Transform::from_xyz(1.34, 0.0, 0.30),
                    ));
                    p.spawn((
                        Mesh3d(a.lamp.clone()),
                        MeshMaterial3d(a.head.clone()),
                        Transform::from_xyz(1.34, 0.0, -0.30),
                    ));
                });
        }

        side = -side;
        distance += SPACING;
    }
}

/// Turns the wheels.
pub fn ferris_orbit_system(time: Res<Time>, mut pods: Query<(&mut Transform, &mut FerrisOrbit)>) {
    for (mut transform, mut orbit) in &mut pods {
        orbit.angle += orbit.speed * time.delta_secs();
        transform.translation =
            Vec3::new(orbit.angle.cos(), orbit.angle.sin(), 0.0) * orbit.radius;
    }
}

pub fn ferris_spin_system(time: Res<Time>, mut wheels: Query<(&mut Transform, &FerrisSpin)>) {
    for (mut transform, spin) in &mut wheels {
        transform.rotate_z(spin.speed * time.delta_secs());
    }
}

/// Sways the crowd: a still crowd reads as scenery, a moving one reads as people.
pub fn crowd_sway_system(time: Res<Time>, mut crowd: Query<(&mut Transform, &Sway)>) {
    let t = time.elapsed_secs();
    for (mut transform, sway) in &mut crowd {
        let lean = (t * 0.8 + sway.phase).sin() * 0.12;
        transform.rotation = Quat::from_rotation_z(lean);
        transform.translation.y = sway.height * 0.5 + (t * 1.1 + sway.phase).sin() * 0.04;
    }
}

/// Drives the service-road traffic around the circuit, forever.
pub fn traffic_system(time: Res<Time>, track: Res<TrackSpline>, mut traffic: Query<(&mut Transform, &mut Traffic)>) {
    let dt = time.delta_secs();
    let len = track.total_length.max(1.0);
    for (mut transform, mut car) in &mut traffic {
        car.distance = (car.distance + car.speed * dt) % len;
        let (_, bead) = track.sample_at_distance(car.distance);
        let pos = track.lane_world_position(&bead, car.offset) + bead.normal * 0.1;
        transform.translation = pos;
        // Face the way it drives, not sideways.
        transform.rotation = Transform::from_translation(pos)
            .looking_to(bead.tangent, bead.normal)
            .rotation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ferris_rim_lies_in_the_spoke_plane() {
        let axis = ferris_rim_transform().rotation * Vec3::Y;
        assert!(
            axis.dot(Vec3::Z).abs() > 0.999,
            "the rim's own axis must be the wheel's spin axis (Z), got {axis:?}"
        );
    }
}
