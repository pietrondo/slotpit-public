//! Trackside clowns with balloons.
//!
//! They are pure decoration: low-poly, emissive, placed on the outside of the barriers
//! at a fixed interval, alternating sides. No gameplay effect, no collision.

use bevy::prelude::*;

use crate::track::TrackSpline;
use crate::GameState;

/// One clown every this many metres of track.
const SPACING: f32 = 42.0;

#[derive(Resource, Clone)]
pub struct ClownMeshes {
    torso: Handle<Mesh>,
    hips: Handle<Mesh>,
    head: Handle<Mesh>,
    hat: Handle<Mesh>,
    brim: Handle<Mesh>,
    ruff: Handle<Mesh>,
    nose: Handle<Mesh>,
    limb: Handle<Mesh>,
    shoe: Handle<Mesh>,
    balloon: Handle<Mesh>,
    knot: Handle<Mesh>,
    string: Handle<Mesh>,
    suit: Handle<StandardMaterial>,
    cream: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    balloons: [Handle<StandardMaterial>; 3],
}

fn build_meshes(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> ClownMeshes {
    let emissive = |c: Color, k: f32| StandardMaterial {
        base_color: c,
        emissive: LinearRgba::from(c) * k,
        ..default()
    };

    ClownMeshes {
        // Torso as a barrel, legs and arms as real limbs: the silhouette has to read as
        // a person in a costume, not as a cone with a head on top.
        torso: meshes.add(Cylinder::new(0.26, 0.74)),
        hips: meshes.add(Cylinder::new(0.26, 0.24)),
        head: meshes.add(Sphere::new(0.21)),
        hat: meshes.add(Cone {
            radius: 0.14,
            height: 0.40,
        }),
        brim: meshes.add(Torus::new(0.14, 0.22)),
        ruff: meshes.add(Torus::new(0.22, 0.31)),
        nose: meshes.add(Sphere::new(0.07)),
        limb: meshes.add(Cuboid::new(0.10, 0.40, 0.10)),
        shoe: meshes.add(Cuboid::new(0.15, 0.08, 0.28)),
        balloon: meshes.add(Sphere::new(0.20)),
        knot: meshes.add(Cone {
            radius: 0.04,
            height: 0.08,
        }),
        string: meshes.add(Cylinder::new(0.007, 0.85)),
        suit: materials.add(emissive(Color::srgb(0.95, 0.20, 0.36), 0.45)),
        cream: materials.add(emissive(Color::srgb(0.96, 0.92, 0.86), 0.30)),
        hair: materials.add(emissive(Color::srgb(0.98, 0.62, 0.20), 0.35)),
        dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.08, 0.14),
            ..default()
        }),
        balloons: [
            materials.add(emissive(Color::srgb(1.0, 0.30, 0.85), 1.3)),
            materials.add(emissive(Color::srgb(0.25, 0.90, 1.0), 1.3)),
            materials.add(emissive(Color::srgb(1.0, 0.85, 0.25), 1.3)),
        ],
    }
}

fn add_clown(parent: &mut ChildSpawnerCommands, a: &ClownMeshes, side: f32) {
    // Legs and shoes.
    for leg in [-1.0_f32, 1.0] {
        parent.spawn((
            Mesh3d(a.limb.clone()),
            MeshMaterial3d(a.suit.clone()),
            Transform::from_xyz(leg * 0.12, 0.30, 0.0),
        ));
        parent.spawn((
            Mesh3d(a.shoe.clone()),
            MeshMaterial3d(a.dark.clone()),
            Transform::from_xyz(leg * 0.12, 0.06, 0.06),
        ));
    }
    // Hips, torso, collar.
    parent.spawn((
        Mesh3d(a.hips.clone()),
        MeshMaterial3d(a.suit.clone()),
        Transform::from_xyz(0.0, 0.46, 0.0),
    ));
    parent.spawn((
        Mesh3d(a.torso.clone()),
        MeshMaterial3d(a.suit.clone()),
        Transform::from_xyz(0.0, 0.84, 0.0),
    ));
    parent.spawn((
        Mesh3d(a.ruff.clone()),
        MeshMaterial3d(a.cream.clone()),
        Transform::from_xyz(0.0, 1.18, 0.0)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    ));
    // Arms, raised towards the balloons.
    for arm in [-1.0_f32, 1.0] {
        parent.spawn((
            Mesh3d(a.limb.clone()),
            MeshMaterial3d(a.suit.clone()),
            Transform::from_xyz(arm * 0.34, 1.04, 0.02)
                .with_rotation(Quat::from_rotation_z(arm * -0.85)),
        ));
    }
    // Head, hair, nose, hat with a brim.
    parent.spawn((
        Mesh3d(a.head.clone()),
        MeshMaterial3d(a.cream.clone()),
        Transform::from_xyz(0.0, 1.42, 0.0),
    ));
    for tuft in [-1.0_f32, 1.0] {
        parent.spawn((
            Mesh3d(a.head.clone()),
            MeshMaterial3d(a.hair.clone()),
            Transform::from_xyz(tuft * 0.20, 1.46, -0.06).with_scale(Vec3::splat(0.42)),
        ));
    }
    parent.spawn((
        Mesh3d(a.nose.clone()),
        MeshMaterial3d(a.suit.clone()),
        Transform::from_xyz(0.0, 1.40, 0.25),
    ));
    parent.spawn((
        Mesh3d(a.brim.clone()),
        MeshMaterial3d(a.hair.clone()),
        Transform::from_xyz(0.0, 1.62, 0.0)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    ));
    parent.spawn((
        Mesh3d(a.hat.clone()),
        MeshMaterial3d(a.hair.clone()),
        Transform::from_xyz(0.0, 1.82, 0.0),
    ));
    // Three balloons on strings, each in its own colour, fanned out.
    for (k, material) in a.balloons.iter().enumerate() {
        let spread = [-0.52_f32, 0.0, 0.48];
        let x = spread[k] * if side < 0.0 { -1.0 } else { 1.0 };
        let lift = 2.20 + 0.22 * (k % 2) as f32;
        parent.spawn((
            Mesh3d(a.string.clone()),
            MeshMaterial3d(a.dark.clone()),
            Transform::from_xyz(x * 0.5, 1.75, 0.03)
                .with_rotation(Quat::from_rotation_z(x * 0.35)),
        ));
        parent.spawn((
            Mesh3d(a.knot.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(x, lift - 0.20, 0.03),
        ));
        parent.spawn((
            Mesh3d(a.balloon.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(x, lift, 0.03),
        ));
    }
}

/// Places the clowns when a race starts.
pub fn spawn_clowns_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    track: Res<TrackSpline>,
    assets: Option<Res<ClownMeshes>>,
) {
    // Build and use them in the same run: inserting the resource alone would leave the
    // first race of a session with no clowns.
    let built;
    let assets: &ClownMeshes = match assets.as_deref() {
        Some(existing) => existing,
        None => {
            built = build_meshes(&mut meshes, &mut materials);
            commands.insert_resource(built.clone());
            &built
        }
    };

    let mut distance = 18.0_f32;
    let mut side = 1.0_f32;
    while distance < track.total_length {
        let (_, bead) = track.sample_at_distance(distance);
        let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
        let base = bead.position + binormal * side * (bead.width * 0.5 + 5.5);

        commands
            .spawn((
                // Human scale next to a 2-unit car: a marshal, not a monument. A slight
                // lean towards the track keeps it from looking like a display dummy.
                Transform::from_translation(base)
                    .with_rotation(Quat::from_axis_angle(
                        Vec3::Y,
                        binormal.z.atan2(binormal.x) + std::f32::consts::FRAC_PI_2,
                    ))
                    .with_scale(Vec3::splat(0.62)),
                Visibility::default(),
                DespawnOnExit(GameState::Racing),
            ))
            .with_children(|c| add_clown(c, assets, side));

        side = -side;
        distance += SPACING;
    }
}
