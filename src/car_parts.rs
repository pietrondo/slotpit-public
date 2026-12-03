//! Reusable car parts: primitive spawners, the aero flap, rim styles and paint materials.

use bevy::prelude::*;

use crate::car::{CarClass, Livery};
use crate::RaceConfig;
use crate::UiLanguage;

pub fn box_part(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    mat: &Handle<StandardMaterial>,
    size: Vec3,
    transform: Transform,
) {
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
        MeshMaterial3d(mat.clone()),
        transform,
    ));
}

/// Spawns a capsule aligned with the car's Z axis: rounded bodywork instead of boxes.
pub fn capsule_part(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    mat: &Handle<StandardMaterial>,
    radius: f32,
    length: f32,
    transform: Transform,
) {
    let transform = transform
        .with_rotation(transform.rotation * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
    parent.spawn((
        Mesh3d(meshes.add(Capsule3d::new(radius, length))),
        MeshMaterial3d(mat.clone()),
        transform,
    ));
}

/// Spawns a sphere; scale it into an ellipsoid for canopies and fenders.
pub fn sphere_part(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    mat: &Handle<StandardMaterial>,
    radius: f32,
    transform: Transform,
) {
    parent.spawn((
        Mesh3d(meshes.add(Sphere::new(radius))),
        MeshMaterial3d(mat.clone()),
        transform,
    ));
}

/// Rear or front wing element that can follow the setup slider in the studio.
#[derive(Component, Clone, Copy)]
pub struct AeroFlap {
    pub class: CarClass,
    pub front: bool,
    pub base: Quat,
    pub live: bool,
}

/// A wing that moves as one piece: the plate and its endplates share the flap
/// rotation, so nothing is left hanging in the air when the angle changes.
#[allow(clippy::too_many_arguments)]
pub fn wing_assembly(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    mat: &Handle<StandardMaterial>,
    span: f32,
    chord: f32,
    thickness: f32,
    position: Vec3,
    base: Quat,
    spawn_rot: Quat,
    class: CarClass,
    front: bool,
    live: bool,
    endplates: bool,
) {
    parent
        .spawn((
            Transform::from_translation(position).with_rotation(spawn_rot),
            Visibility::default(),
            AeroFlap {
                class,
                front,
                base,
                live,
            },
        ))
        .with_children(|w| {
            w.spawn((
                Mesh3d(meshes.add(Cuboid::new(span, thickness, chord))),
                MeshMaterial3d(mat.clone()),
                Transform::IDENTITY,
            ));
            if endplates {
                for side in [-1.0_f32, 1.0] {
                    w.spawn((
                        Mesh3d(meshes.add(Cuboid::new(
                            thickness.max(0.014),
                            thickness * 4.5,
                            chord * 1.3,
                        ))),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(side * (span * 0.5 - thickness * 0.5), thickness, 0.0),
                    ));
                }
            }
        });
}

/// Spawns a movable wing element. `base` is the fixed mounting rotation and
/// `spawn_rot` already includes the flap angle for race cars.
#[allow(clippy::too_many_arguments)]
pub fn flap_part(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    mat: &Handle<StandardMaterial>,
    size: Vec3,
    position: Vec3,
    base: Quat,
    spawn_rot: Quat,
    class: CarClass,
    front: bool,
    live: bool,
) {
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(position).with_rotation(spawn_rot),
        AeroFlap {
            class,
            front,
            base,
            live,
        },
    ));
}


/// Wing angles for the chosen class: the two numbers `build_car_visuals` needs.
pub fn aero_setup(config: &RaceConfig) -> (Quat, f32) {
    let class = config.player_car_class;
    (
        Quat::from_rotation_x((config.wing_flap[class.index()] - 0.5) * 0.7),
        if class.has_front_wing() {
            config.front_flap[class.index()]
        } else {
            0.0
        },
    )
}
/// One signature block per newer class, so a borrowed kit does not read as a clone.
pub fn signature_parts(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    class: CarClass,
    carbon_mat: &Handle<StandardMaterial>,
    accent_mat: &Handle<StandardMaterial>,
) {
    match class {
        CarClass::SuperGt => {
            // The base GT3 shell already carries the wing: two stacked wings read
            // as parts flying above the car.
        }
        CarClass::Lmp2 => {
            box_part(parent, meshes, carbon_mat, Vec3::new(0.025, 0.18, 0.80), Transform::from_xyz(0.0, 0.19, 0.24));
        }
        CarClass::Rally4Wd => {
            for side in [-1.0_f32, 1.0_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.10, 0.12, 0.18), Transform::from_xyz(side * 0.34, -0.09, -0.52));
            }
        }
        _ => {}
    }
}
/// Rim design chosen in the studio; it changes the spokes on every wheel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RimStyle {
    #[default]
    TurboFan,
    FiveSpoke,
    Mesh,
    Dish,
    Star,
}

impl RimStyle {
    pub const ALL: [RimStyle; 5] = [
        RimStyle::TurboFan,
        RimStyle::FiveSpoke,
        RimStyle::Mesh,
        RimStyle::Dish,
        RimStyle::Star,
    ];

    pub fn label(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (RimStyle::TurboFan, UiLanguage::Italian) => "Turbofan",
            (RimStyle::TurboFan, UiLanguage::English) => "Turbofan",
            (RimStyle::FiveSpoke, UiLanguage::Italian) => "5 Razze",
            (RimStyle::FiveSpoke, UiLanguage::English) => "5 Spoke",
            (RimStyle::Mesh, UiLanguage::Italian) => "Rete",
            (RimStyle::Mesh, UiLanguage::English) => "Mesh",
            (RimStyle::Dish, UiLanguage::Italian) => "Disco",
            (RimStyle::Dish, UiLanguage::English) => "Dish",
            (RimStyle::Star, UiLanguage::Italian) => "Stella",
            (RimStyle::Star, UiLanguage::English) => "Star",
        }
    }

    /// One line for the tooltip: what the wheel looks like, not where it sits.
    pub fn hint(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (RimStyle::TurboFan, UiLanguage::Italian) => "Ventola piena, stile anni Ottanta.",
            (RimStyle::TurboFan, UiLanguage::English) => "Closed fan, Eighties style.",
            (RimStyle::FiveSpoke, UiLanguage::Italian) => "Cinque razze larghe, disegno pulito.",
            (RimStyle::FiveSpoke, UiLanguage::English) => "Five wide spokes, clean look.",
            (RimStyle::Mesh, UiLanguage::Italian) => "Rete fitta multisposta.",
            (RimStyle::Mesh, UiLanguage::English) => "Dense multi-spoke mesh.",
            (RimStyle::Dish, UiLanguage::Italian) => "Disco liscio, aerodinamico.",
            (RimStyle::Dish, UiLanguage::English) => "Smooth aero dish.",
            (RimStyle::Star, UiLanguage::Italian) => "Razze a stella, molto aperto.",
            (RimStyle::Star, UiLanguage::English) => "Star spokes, very open.",
        }
    }
}

/// Creates the three per-car paint materials from a livery.
pub fn livery_materials(
    materials: &mut Assets<StandardMaterial>,
    livery: Livery,
) -> (
    Handle<StandardMaterial>,
    Handle<StandardMaterial>,
    Handle<StandardMaterial>,
) {
    let body = materials.add(StandardMaterial {
        base_color: livery.body_color(),
        // A mirror finish reflects the magenta key light and flattens the shape.
        // Real car paint is a dielectric with a clearcoat, not a chrome.
        metallic: 0.35,
        perceptual_roughness: 0.30,
        clearcoat: 1.0,
        clearcoat_perceptual_roughness: 0.10,
        ..default()
    });
    let accent = materials.add(StandardMaterial {
        base_color: livery.accent_color(),
        emissive: LinearRgba::from(livery.accent_color()) * 1.1,
        metallic: 0.40,
        perceptual_roughness: 0.32,
        ..default()
    });
    let rim = materials.add(StandardMaterial {
        base_color: livery.rim_color(),
        metallic: 0.70,
        perceptual_roughness: 0.34,
        ..default()
    });
    (body, accent, rim)
}
