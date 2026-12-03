//! Per-family finishing kits: mirrors, exhausts and one signature detail each.
//!
//! The body builder makes the shell; this module only adds what belongs to that
//! family, anchored to the same nose/tail coordinates, so nothing floats.

use bevy::prelude::*;

use crate::car::CarClass;
use crate::car::box_part;

pub fn attach(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    kit: CarClass,
    body_mat: &Handle<StandardMaterial>,
    accent_mat: &Handle<StandardMaterial>,
) {
    let chrome = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.69, 0.74),
        metallic: 0.95,
        perceptual_roughness: 0.20,
        ..default()
    });
    let carbon = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.06, 0.08),
        metallic: 0.45,
        perceptual_roughness: 0.45,
        ..default()
    });
    let rubber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.03, 0.03, 0.04),
        perceptual_roughness: 0.95,
        ..default()
    });
    let lamp = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.95, 0.75),
        emissive: LinearRgba::new(6.0, 5.2, 3.2, 1.0),
        ..default()
    });

    let open_wheel = matches!(kit, CarClass::ClassicF1);

    // Mirrors: closed cars carry them on the shoulder, open-wheelers on a stalk.
    if open_wheel {
        for s in [-1.0_f32, 1.0] {
            box_part(
                parent,
                meshes,
                &carbon,
                Vec3::new(0.02, 0.02, 0.12),
                Transform::from_xyz(s * 0.26, 0.055, -0.12),
            );
            box_part(
                parent,
                meshes,
                body_mat,
                Vec3::new(0.07, 0.04, 0.04),
                Transform::from_xyz(s * 0.30, 0.065, -0.12),
            );
        }
    } else {
        for s in [-1.0_f32, 1.0] {
            box_part(
                parent,
                meshes,
                body_mat,
                Vec3::new(0.09, 0.045, 0.05),
                Transform::from_xyz(s * 0.35, 0.10, -0.14),
            );
        }
    }

    // Exhausts belong to closed bodies only.
    if !open_wheel {
        for s in [-0.14_f32, 0.14] {
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.020, 0.09))),
                MeshMaterial3d(chrome.clone()),
                Transform::from_xyz(s, -0.02, 0.70)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
        }
    }

    // One signature kit per family, instead of the same random parts on every car.
    match kit {
        CarClass::Gt3Pro | CarClass::SuperGt => {
            // Side skirts and a real grille in the nose.
            for s in [-1.0_f32, 1.0] {
                box_part(
                    parent,
                    meshes,
                    &carbon,
                    Vec3::new(0.035, 0.05, 0.62),
                    Transform::from_xyz(s * 0.31, -0.055, 0.02),
                );
            }
            box_part(
                parent,
                meshes,
                &carbon,
                Vec3::new(0.30, 0.06, 0.04),
                Transform::from_xyz(0.0, -0.01, -0.66),
            );
            for s in [-1.0_f32, 1.0] {
                box_part(
                    parent,
                    meshes,
                    accent_mat,
                    Vec3::new(0.02, 0.11, 0.16),
                    Transform::from_xyz(s * 0.33, 0.07, 0.60),
                );
            }
        }
        CarClass::Lmp1Prototype | CarClass::Lmp2 | CarClass::GroupCLegend
        | CarClass::HypercarConcept => {
            // Roof scoop, shark fin and dive planes: the prototype signature.
            box_part(
                parent,
                meshes,
                &carbon,
                Vec3::new(0.16, 0.05, 0.20),
                Transform::from_xyz(0.0, 0.15, 0.10),
            );
            box_part(
                parent,
                meshes,
                accent_mat,
                Vec3::new(0.02, 0.12, 0.34),
                Transform::from_xyz(0.0, 0.18, 0.34),
            );
            for s in [-1.0_f32, 1.0] {
                box_part(
                    parent,
                    meshes,
                    accent_mat,
                    Vec3::new(0.12, 0.012, 0.08),
                    Transform::from_xyz(s * 0.30, -0.03, -0.62),
                );
            }
        }
        CarClass::RallyRaid | CarClass::GroupBRally | CarClass::Rally4Wd => {
            // Roof light bar and mud flaps.
            box_part(
                parent,
                meshes,
                &carbon,
                Vec3::new(0.38, 0.04, 0.06),
                Transform::from_xyz(0.0, 0.16, -0.05),
            );
            for x in [-0.22_f32, 0.0, 0.22] {
                box_part(
                    parent,
                    meshes,
                    &lamp,
                    Vec3::new(0.06, 0.06, 0.04),
                    Transform::from_xyz(x, 0.19, -0.05),
                );
            }
            for s in [-1.0_f32, 1.0] {
                box_part(
                    parent,
                    meshes,
                    &rubber,
                    Vec3::new(0.02, 0.10, 0.10),
                    Transform::from_xyz(s * 0.34, -0.08, 0.48),
                );
            }
        }
        CarClass::StockCar | CarClass::TransAm | CarClass::Group5 => {
            // Hood scoop and side exhausts: American muscle and silhouette racers.
            box_part(
                parent,
                meshes,
                &carbon,
                Vec3::new(0.20, 0.05, 0.22),
                Transform::from_xyz(0.0, 0.13, -0.30),
            );
            for s in [-1.0_f32, 1.0] {
                box_part(
                    parent,
                    meshes,
                    &chrome,
                    Vec3::new(0.03, 0.03, 0.46),
                    Transform::from_xyz(s * 0.36, -0.04, 0.05),
                );
            }
        }
        CarClass::HotRod => {
            // Vertical chrome stacks beside the cabin.
            for s in [-0.20_f32, 0.20] {
                parent.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.028, 0.28))),
                    MeshMaterial3d(chrome.clone()),
                    Transform::from_xyz(s, 0.16, -0.02),
                ));
            }
        }
        CarClass::ClassicF1 => {
            // Front wing endplates and exposed suspension rods.
            for s in [-1.0_f32, 1.0] {
                box_part(
                    parent,
                    meshes,
                    accent_mat,
                    Vec3::new(0.02, 0.10, 0.24),
                    Transform::from_xyz(s * 0.36, 0.02, -0.58),
                );
                for z in [-0.44_f32, 0.44] {
                    parent.spawn((
                        Mesh3d(meshes.add(Cylinder::new(0.008, 0.30))),
                        MeshMaterial3d(carbon.clone()),
                        Transform::from_xyz(s * 0.20, -0.045, z)
                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                    ));
                }
            }
        }
        CarClass::CanAm => {
            // Big rear wing struts and a low nose splitter.
            for s in [-1.0_f32, 1.0] {
                box_part(
                    parent,
                    meshes,
                    &carbon,
                    Vec3::new(0.03, 0.22, 0.05),
                    Transform::from_xyz(s * 0.22, 0.14, 0.58),
                );
            }
            box_part(
                parent,
                meshes,
                &carbon,
                Vec3::new(0.62, 0.02, 0.10),
                Transform::from_xyz(0.0, -0.075, -0.66),
            );
        }
        CarClass::Custom => {}
    }
}
