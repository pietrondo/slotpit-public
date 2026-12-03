//! Everything that puts a car on screen: bodywork, wheels and paint.

use bevy::prelude::*;

use crate::car::{BodyKit, CarClass, WheelSpin};

#[path = "car_parts.rs"]
mod car_parts;
pub use car_parts::*;

/// Builds every visible part of a car: chassis, aero bodywork, lights and spinning
/// wheels. Used both by the race spawner and by the garage turntable.
pub fn build_car_visuals(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    class: CarClass,
    body_mat: &Handle<StandardMaterial>,
    accent_mat: &Handle<StandardMaterial>,
    rim_mat: &Handle<StandardMaterial>,
    flap_rot: Quat,
    front_flap: f32,
    live_flaps: bool,
    rim_style: RimStyle,
    body_kit: BodyKit,
) {
    // The assembled car borrows a whole existing kit: the block the player picked.
    let kit = if class == CarClass::Custom {
        body_kit.as_class()
    } else {
        class
    };
    let carbon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.07, 0.08, 0.10),
        metallic: 0.35,
        perceptual_roughness: 0.45,
        ..default()
    });
    let cabin_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.07, 0.11),
        metallic: 0.92,
        perceptual_roughness: 0.08,
        clearcoat: 1.0,
        clearcoat_perceptual_roughness: 0.05,
        ..default()
    });
    let stripe_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.96, 0.99),
        metallic: 0.55,
        perceptual_roughness: 0.18,
        ..default()
    });
    let wheel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.04, 0.04, 0.05),
        perceptual_roughness: 0.85,
        ..default()
    });
    let alloy_rim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.84, 0.90),
        metallic: 0.95,
        perceptual_roughness: 0.18,
        ..default()
    });
    let headlight_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.98, 0.88),
        emissive: LinearRgba::new(3.2, 3.0, 2.4, 1.0),
        ..default()
    });
    let yellow_endurance_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.88, 0.25),
        emissive: LinearRgba::new(3.0, 2.5, 0.4, 1.0),
        ..default()
    });
    let taillight_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.12, 0.10),
        emissive: LinearRgba::new(2.8, 0.18, 0.12, 1.0),
        ..default()
    });
    let guide_flag_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.12, 0.12),
        perceptual_roughness: 0.45,
        ..default()
    });
    let braid_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.62, 0.30),
        metallic: 0.95,
        perceptual_roughness: 0.20,
        ..default()
    });
    let helmet_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.94, 0.96),
        metallic: 0.45,
        perceptual_roughness: 0.15,
        ..default()
    });

    let guide_blade_mesh = meshes.add(Cuboid::new(0.025, 0.09, 0.16));
    let braid_mesh = meshes.add(Cuboid::new(0.018, 0.015, 0.14));
    // Torus, not a cylinder: a solid tyre had no face to show the rim through.
    // Hole 0.070, outer 0.135; the tube is stretched along the axle at spawn.
    // Spokes run from the hub to the edge of the wheel face (hole radius 0.070).
    const SPOKE_LENGTH: f32 = 0.068;
    const SPOKE_REACH: f32 = SPOKE_LENGTH * 0.5;
    let wheel_mesh = meshes.add(Torus::new(0.070, 0.135));
    let rim_mesh = meshes.add(Cylinder::new(0.080, 0.024));
    // A bright disc behind the spokes made every design look identical. The face is a
    // dark recess now: the rim-colour spokes and lip are what the eye reads.
    let rim_lip_mesh = meshes.add(Torus::new(0.062, 0.080));
    // Matte and dark: the gaps between the spokes are what make a design readable, and a
    // shiny steel disc behind them reflected the rim colour instead of contrasting with it.
    let rim_back_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.045, 0.048, 0.060),
        metallic: 0.10,
        perceptual_roughness: 0.75,
        ..default()
    });
    let hub_mesh = meshes.add(Cylinder::new(0.030, 0.124));
    let mirror_stalk_mesh = meshes.add(Cuboid::new(0.08, 0.02, 0.02));
    let mirror_housing_mesh = meshes.add(Cuboid::new(0.065, 0.038, 0.055));
    let number_plate_mesh = meshes.add(Cuboid::new(0.016, 0.10, 0.22));
    let exhaust_mesh = meshes.add(Cylinder::new(0.035, 0.08));
    let rain_light_mesh = meshes.add(Cuboid::new(0.055, 0.035, 0.035));
    let visor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.07, 0.10, 0.17),
        metallic: 0.72,
        perceptual_roughness: 0.20,
        ..default()
    });

    // The main mass is a rounded capsule, never a plain box.
    let (radius, length, scale) = match kit {
        CarClass::Gt3Pro | CarClass::SuperGt => (0.12, 1.05, Vec3::new(2.6, 1.0, 0.78)),
        CarClass::Lmp1Prototype | CarClass::Lmp2 => (0.10, 1.15, Vec3::new(2.9, 1.0, 0.62)),
        CarClass::GroupCLegend => (0.11, 1.15, Vec3::new(2.8, 1.0, 0.70)),
        CarClass::HypercarConcept => (0.12, 1.05, Vec3::new(2.7, 1.0, 0.72)),
        CarClass::RallyRaid => (0.16, 0.95, Vec3::new(2.0, 1.0, 1.05)),
        CarClass::ClassicF1 => (0.085, 1.20, Vec3::new(2.5, 1.0, 0.62)),
        CarClass::StockCar => (0.14, 1.05, Vec3::new(2.35, 1.0, 0.95)),
        CarClass::CanAm => (0.09, 1.15, Vec3::new(3.2, 1.0, 0.62)),
        CarClass::HotRod => (0.10, 1.20, Vec3::new(2.0, 1.0, 0.60)),
        CarClass::GroupBRally | CarClass::Rally4Wd => (0.13, 1.00, Vec3::new(2.3, 1.0, 0.98)),
        CarClass::TransAm => (0.13, 1.10, Vec3::new(2.5, 1.0, 0.86)),
        CarClass::Group5 => (0.11, 1.05, Vec3::new(2.9, 1.0, 0.72)),
        CarClass::Custom => unreachable!("remapped to a body kit"),
    };
    capsule_part(
        parent,
        meshes,
        body_mat,
        radius,
        length,
        Transform::from_scale(scale),
    );

    // Shared 1:32 slot car guide flag blade & twin copper pickup braids under the nose.
    parent.spawn((
        Mesh3d(guide_blade_mesh.clone()),
        MeshMaterial3d(guide_flag_mat.clone()),
        Transform::from_xyz(0.0, -0.11, -0.46),
    ));
    for bx in [-0.032_f32, 0.032_f32] {
        parent.spawn((
            Mesh3d(braid_mesh.clone()),
            MeshMaterial3d(braid_mat.clone()),
            Transform::from_xyz(bx, -0.095, -0.45),
        ));
    }

    // Shared carbon splitter & rear diffuser
    box_part(parent, meshes, &carbon_mat, Vec3::new(0.72, 0.03, 0.22), Transform::from_xyz(0.0, -0.075, -0.68));
    box_part(parent, meshes, &carbon_mat, Vec3::new(0.68, 0.05, 0.18), Transform::from_xyz(0.0, -0.065, 0.66));

    // Neon underglow plate; bloom makes it read as a glowing chassis.
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.46, 0.012, 1.05))),
        MeshMaterial3d(accent_mat.clone()),
        Transform::from_xyz(0.0, -0.105, 0.02),
    ));

    // Class-specific aerodynamic bodywork, cockpit, wings & lighting
    let front_rot = Quat::from_rotation_x((front_flap.clamp(0.0, 1.0) - 0.5) * 0.5);
    match kit {
        CarClass::Gt3Pro | CarClass::SuperGt => {
            box_part(parent, meshes, body_mat, Vec3::new(0.54, 0.11, 0.42), Transform::from_xyz(0.0, -0.01, -0.48).with_rotation(Quat::from_rotation_x(0.11)));
            for sx in [-0.32_f32, 0.32_f32] {
                box_part(parent, meshes, body_mat, Vec3::new(0.11, 0.13, 0.72), Transform::from_xyz(sx, -0.02, 0.06));
            }
            for cx in [-0.35_f32, 0.35_f32] {
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.08, 0.02, 0.14), Transform::from_xyz(cx, -0.03, -0.58));
            }
            box_part(parent, meshes, &stripe_mat, Vec3::new(0.13, 0.018, 1.30), Transform::from_xyz(0.0, 0.082, 0.0));
            sphere_part(parent, meshes, &cabin_mat, 0.24, Transform::from_xyz(0.0, 0.10, 0.03).with_scale(Vec3::new(1.02, 0.46, 1.22)));
            box_part(parent, meshes, body_mat, Vec3::new(0.14, 0.06, 0.28), Transform::from_xyz(0.0, 0.22, 0.14));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.085))),
                MeshMaterial3d(helmet_mat.clone()),
                Transform::from_xyz(0.0, 0.16, 0.0),
            ));
            box_part(parent, meshes, &visor_mat, Vec3::new(0.13, 0.04, 0.06), Transform::from_xyz(0.0, 0.17, -0.065));
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.34, 0.055, 0.03), Transform::from_xyz(0.0, -0.035, -0.70));
            // Front canards: they load the nose when the front flap goes up.
            for cx in [-0.27_f32, 0.27_f32] {
                flap_part(parent, meshes, &carbon_mat, Vec3::new(0.11, 0.016, 0.16), Vec3::new(cx, 0.045, -0.62), Quat::IDENTITY, front_rot, class, true, live_flaps);
            }
            for lx in [-0.27_f32, 0.27_f32] {
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.10, 0.018, 0.16), Transform::from_xyz(lx, 0.055, -0.44));
            }
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.72, 0.035, 0.20), Vec3::new(0.0, 0.24, 0.60), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for wx in [-0.21_f32, 0.21_f32] {
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.035, 0.19, 0.10), Transform::from_xyz(wx, 0.145, 0.58));
            }
            for ex in [-0.36_f32, 0.36_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.025, 0.14, 0.22), Transform::from_xyz(ex, 0.22, 0.60));
            }
            for hx in [-0.21_f32, 0.21_f32] {
                box_part(parent, meshes, &yellow_endurance_mat, Vec3::new(0.13, 0.04, 0.04), Transform::from_xyz(hx, 0.015, -0.68));
            }
            box_part(parent, meshes, &taillight_mat, Vec3::new(0.58, 0.04, 0.04), Transform::from_xyz(0.0, 0.035, 0.67));
        }
        CarClass::Lmp1Prototype | CarClass::Lmp2 => {
            box_part(parent, meshes, body_mat, Vec3::new(0.38, 0.075, 0.52), Transform::from_xyz(0.0, -0.02, -0.52).with_rotation(Quat::from_rotation_x(0.08)));
            for fx in [-0.27_f32, 0.27_f32] {
                box_part(parent, meshes, body_mat, Vec3::new(0.18, 0.11, 0.52), Transform::from_xyz(fx, 0.03, -0.42));
                box_part(parent, meshes, body_mat, Vec3::new(0.18, 0.11, 0.56), Transform::from_xyz(fx, 0.03, 0.36));
            }
            sphere_part(parent, meshes, &cabin_mat, 0.19, Transform::from_xyz(0.0, 0.11, -0.04).with_scale(Vec3::new(1.0, 0.62, 1.55)));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.08))),
                MeshMaterial3d(helmet_mat.clone()),
                Transform::from_xyz(0.0, 0.19, -0.14),
            ));
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.84, 0.022, 0.20), Vec3::new(0.0, -0.035, -0.70), Quat::IDENTITY, front_rot, class, true, live_flaps);
            for ex in [-0.42_f32, 0.42_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.02, 0.09, 0.20), Transform::from_xyz(ex, 0.0, -0.70));
            }
            box_part(parent, meshes, &stripe_mat, Vec3::new(0.03, 0.17, 0.64), Transform::from_xyz(0.0, 0.14, 0.38));
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.11, 0.035, 0.07), Transform::from_xyz(0.0, 0.21, -0.05));
            for sx in [-0.24_f32, 0.24_f32] {
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.025, 0.055, 0.18), Transform::from_xyz(sx, -0.04, -0.68));
            }
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.76, 0.03, 0.22), Vec3::new(0.0, 0.18, 0.68), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for ex in [-0.38_f32, 0.38_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.025, 0.18, 0.28), Transform::from_xyz(ex, 0.12, 0.64));
            }
            for hx in [-0.27_f32, 0.27_f32] {
                box_part(parent, meshes, &headlight_mat, Vec3::new(0.05, 0.07, 0.04), Transform::from_xyz(hx, 0.03, -0.68));
                box_part(parent, meshes, &taillight_mat, Vec3::new(0.16, 0.03, 0.04), Transform::from_xyz(hx, 0.03, 0.72));
            }
        }
        CarClass::GroupCLegend => {
            box_part(parent, meshes, body_mat, Vec3::new(0.62, 0.08, 0.44), Transform::from_xyz(0.0, -0.02, -0.50).with_rotation(Quat::from_rotation_x(0.14)));
            sphere_part(parent, meshes, &cabin_mat, 0.24, Transform::from_xyz(0.0, 0.11, -0.10).with_scale(Vec3::new(1.0, 0.58, 1.05)));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.075))),
                MeshMaterial3d(helmet_mat.clone()),
                Transform::from_xyz(0.0, 0.19, -0.12),
            ));
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.66, 0.02, 0.10), Vec3::new(0.0, -0.03, -0.70), Quat::IDENTITY, front_rot, class, true, live_flaps);
            box_part(parent, meshes, body_mat, Vec3::new(0.56, 0.09, 0.60), Transform::from_xyz(0.0, 0.07, 0.36));
            box_part(parent, meshes, &stripe_mat, Vec3::new(0.18, 0.02, 1.38), Transform::from_xyz(0.0, 0.12, 0.02));
            for dx in [-0.18_f32, 0.18_f32] {
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.11, 0.035, 0.24), Transform::from_xyz(dx, 0.12, 0.24));
            }
            flap_part(parent, meshes, body_mat, Vec3::new(0.68, 0.03, 0.18), Vec3::new(0.0, 0.16, 0.68), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for ex in [-0.34_f32, 0.34_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.03, 0.12, 0.22), Transform::from_xyz(ex, 0.11, 0.66));
            }
            for hx in [-0.21_f32, 0.21_f32] {
                box_part(parent, meshes, &headlight_mat, Vec3::new(0.14, 0.035, 0.04), Transform::from_xyz(hx, 0.0, -0.71));
            }
            for tx in [-0.18_f32, 0.18_f32] {
                box_part(parent, meshes, &taillight_mat, Vec3::new(0.14, 0.045, 0.04), Transform::from_xyz(tx, 0.03, 0.72));
            }
        }
        CarClass::HypercarConcept => {
            box_part(parent, meshes, body_mat, Vec3::new(0.46, 0.09, 0.46), Transform::from_xyz(0.0, -0.01, -0.48).with_rotation(Quat::from_rotation_x(0.12)));
            for sx in [-0.33_f32, 0.33_f32] {
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.08, 0.12, 0.86), Transform::from_xyz(sx, 0.0, 0.04));
            }
            sphere_part(parent, meshes, &cabin_mat, 0.21, Transform::from_xyz(0.0, 0.12, -0.02).with_scale(Vec3::new(1.0, 0.60, 1.35)));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.078))),
                MeshMaterial3d(helmet_mat.clone()),
                Transform::from_xyz(0.0, 0.20, -0.06),
            ));
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.80, 0.022, 0.18), Vec3::new(0.0, -0.02, -0.68), Quat::IDENTITY, front_rot, class, true, live_flaps);
            for ex in [-0.40_f32, 0.40_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.02, 0.08, 0.18), Transform::from_xyz(ex, 0.02, -0.68));
            }
            box_part(parent, meshes, accent_mat, Vec3::new(0.09, 0.02, 1.32), Transform::from_xyz(0.0, 0.075, 0.0));
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.11, 0.06, 0.34), Transform::from_xyz(0.0, 0.21, 0.10));
            for (fx, tilt) in [(-0.24_f32, 0.28_f32), (0.24_f32, -0.28_f32)] {
                flap_part(parent, meshes, accent_mat, Vec3::new(0.03, 0.18, 0.42), Vec3::new(fx, 0.14, 0.50), Quat::from_rotation_z(tilt), Quat::from_rotation_z(tilt) * flap_rot, class, false, live_flaps);
            }
            for hx in [-0.23_f32, 0.23_f32] {
                box_part(parent, meshes, &headlight_mat, Vec3::new(0.12, 0.025, 0.05), Transform::from_xyz(hx, 0.015, -0.69));
            }
            box_part(parent, meshes, &taillight_mat, Vec3::new(0.62, 0.03, 0.04), Transform::from_xyz(0.0, 0.04, 0.69));
        }
        CarClass::RallyRaid => {
            // Tall raid truck: wide canopy, roof light bar, flared arches, mud flaps.
            sphere_part(parent, meshes, &cabin_mat, 0.19, Transform::from_xyz(0.0, 0.15, 0.10).with_scale(Vec3::new(1.15, 0.55, 0.95)));
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.22, 0.05, 0.18), Transform::from_xyz(0.0, 0.26, 0.14));
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.50, 0.03, 0.06), Transform::from_xyz(0.0, 0.27, -0.12));
            for lx in [-0.18_f32, -0.06, 0.06, 0.18] {
                box_part(parent, meshes, &yellow_endurance_mat, Vec3::new(0.07, 0.05, 0.04), Transform::from_xyz(lx, 0.27, -0.14));
            }
            for side in [-1.0_f32, 1.0_f32] {
                for z in [-0.44_f32, 0.44_f32] {
                    sphere_part(parent, meshes, body_mat, 0.15, Transform::from_xyz(side * 0.31, -0.02, z).with_scale(Vec3::new(0.55, 0.45, 1.15)));
                }
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.13, 0.13, 0.02), Transform::from_xyz(side * 0.33, -0.10, 0.56));
                box_part(parent, meshes, accent_mat, Vec3::new(0.04, 0.02, 1.05), Transform::from_xyz(side * 0.33, 0.05, 0.0));
            }
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.64, 0.035, 0.16), Vec3::new(0.0, 0.27, 0.56), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for ex in [-0.32_f32, 0.32_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.02, 0.10, 0.16), Transform::from_xyz(ex, 0.24, 0.56));
            }
            for hx in [-0.22_f32, 0.22_f32] {
                box_part(parent, meshes, &headlight_mat, Vec3::new(0.14, 0.06, 0.04), Transform::from_xyz(hx, 0.06, -0.64));
            }
            box_part(parent, meshes, &taillight_mat, Vec3::new(0.50, 0.05, 0.04), Transform::from_xyz(0.0, 0.08, 0.64));
        }
        CarClass::ClassicF1 => {
            box_part(parent, meshes, body_mat, Vec3::new(0.28, 0.07, 0.55), Transform::from_xyz(0.0, -0.01, -0.60));
            capsule_part(parent, meshes, &cabin_mat, 0.075, 0.20, Transform::from_xyz(0.0, 0.10, -0.02).with_scale(Vec3::new(1.6, 1.0, 1.0)));
            box_part(parent, meshes, body_mat, Vec3::new(0.34, 0.12, 0.45), Transform::from_xyz(0.0, 0.06, 0.36));
            for side in [-1.0_f32, 1.0_f32] {
                box_part(parent, meshes, body_mat, Vec3::new(0.12, 0.08, 0.35), Transform::from_xyz(side * 0.28, -0.01, 0.12));
            }
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.10, 0.10, 0.12), Transform::from_xyz(0.0, 0.20, 0.10));
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.55, 0.02, 0.14), Vec3::new(0.0, -0.04, -0.76), Quat::IDENTITY, front_rot, class, true, live_flaps);
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.55, 0.03, 0.16), Vec3::new(0.0, 0.20, 0.64), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for ex in [-0.27_f32, 0.27_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.02, 0.12, 0.18), Transform::from_xyz(ex, 0.14, 0.64));
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.02, 0.10, 0.06), Transform::from_xyz(ex, 0.12, 0.60));
            }
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.075))),
                MeshMaterial3d(helmet_mat.clone()),
                Transform::from_xyz(0.0, 0.19, -0.04),
            ));
            box_part(parent, meshes, &stripe_mat, Vec3::new(0.06, 0.018, 1.10), Transform::from_xyz(0.0, 0.035, 0.02));
        }
        CarClass::StockCar => {
            // Long low stocker: wide greenhouse, splitter, ducktail, lights in the nose.
            sphere_part(parent, meshes, &cabin_mat, 0.21, Transform::from_xyz(0.0, 0.12, 0.10).with_scale(Vec3::new(1.05, 0.52, 1.25)));
            box_part(parent, meshes, &visor_mat, Vec3::new(0.40, 0.05, 0.05), Transform::from_xyz(0.0, 0.175, -0.03).with_rotation(Quat::from_rotation_x(0.5)));
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.62, 0.02, 0.12), Transform::from_xyz(0.0, -0.06, -0.62));
            for side in [-1.0_f32, 1.0_f32] {
                sphere_part(parent, meshes, body_mat, 0.14, Transform::from_xyz(side * 0.31, -0.02, 0.0).with_scale(Vec3::new(0.55, 0.55, 1.8)));
            }
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.58, 0.03, 0.14), Vec3::new(0.0, 0.17, 0.60), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for hx in [-0.22_f32, 0.22_f32] {
                box_part(parent, meshes, &headlight_mat, Vec3::new(0.16, 0.05, 0.03), Transform::from_xyz(hx, 0.05, -0.635));
            }
            box_part(parent, meshes, &taillight_mat, Vec3::new(0.55, 0.05, 0.03), Transform::from_xyz(0.0, 0.08, 0.635));
        }
        CarClass::CanAm => {
            // Low open Can-Am: huge wing on tall struts and bulbous fenders.
            sphere_part(parent, meshes, &cabin_mat, 0.17, Transform::from_xyz(0.0, 0.13, -0.05).with_scale(Vec3::new(0.85, 0.55, 1.45)));
            for side in [-1.0_f32, 1.0_f32] {
                sphere_part(parent, meshes, body_mat, 0.15, Transform::from_xyz(side * 0.30, -0.03, -0.28).with_scale(Vec3::new(0.5, 0.5, 2.1)));
                sphere_part(parent, meshes, body_mat, 0.15, Transform::from_xyz(side * 0.30, -0.03, 0.42).with_scale(Vec3::new(0.5, 0.5, 1.8)));
            }
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.90, 0.03, 0.22), Vec3::new(0.0, 0.36, 0.62), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for wx in [-0.31_f32, 0.31_f32] {
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.03, 0.30, 0.08), Transform::from_xyz(wx, 0.20, 0.60));
            }
            for ex in [-0.45_f32, 0.45_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.025, 0.22, 0.24), Transform::from_xyz(ex, 0.31, 0.62));
            }
            for cx in [-0.28_f32, 0.28_f32] {
                flap_part(parent, meshes, &carbon_mat, Vec3::new(0.12, 0.016, 0.18), Vec3::new(cx, 0.02, -0.62), Quat::IDENTITY, front_rot, class, true, live_flaps);
            }
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.075))),
                MeshMaterial3d(helmet_mat.clone()),
                Transform::from_xyz(0.0, 0.20, -0.06),
            ));
            for hx in [-0.26_f32, 0.26_f32] {
                box_part(parent, meshes, &headlight_mat, Vec3::new(0.10, 0.04, 0.04), Transform::from_xyz(hx, 0.0, -0.66));
            }
        }
        CarClass::HotRod => {
            // Fenderless hot rod: exposed engine, open cockpit, small ducktail.
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.30, 0.13, 0.34), Transform::from_xyz(0.0, 0.15, -0.30));
            box_part(parent, meshes, accent_mat, Vec3::new(0.22, 0.05, 0.22), Transform::from_xyz(0.0, 0.23, -0.30));
            for sx in [-0.09_f32, -0.03, 0.03, 0.09] {
                box_part(parent, meshes, &stripe_mat, Vec3::new(0.03, 0.10, 0.03), Transform::from_xyz(sx, 0.28, -0.34));
            }
            box_part(parent, meshes, &visor_mat, Vec3::new(0.30, 0.07, 0.04), Transform::from_xyz(0.0, 0.16, 0.06).with_rotation(Quat::from_rotation_x(0.35)));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.075))),
                MeshMaterial3d(helmet_mat.clone()),
                Transform::from_xyz(0.0, 0.18, 0.18),
            ));
            for side in [-1.0_f32, 1.0_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.03, 0.02, 1.10), Transform::from_xyz(side * 0.24, 0.06, 0.0));
            }
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.44, 0.03, 0.12), Vec3::new(0.0, 0.14, 0.60), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for hx in [-0.14_f32, 0.14_f32] {
                box_part(parent, meshes, &headlight_mat, Vec3::new(0.10, 0.06, 0.04), Transform::from_xyz(hx, 0.06, -0.64));
            }
            box_part(parent, meshes, &taillight_mat, Vec3::new(0.34, 0.05, 0.04), Transform::from_xyz(0.0, 0.07, 0.64));
        }
        CarClass::GroupBRally | CarClass::Rally4Wd => {
            // Group B hatch: wide arches, roof spoiler, big light pod.
            sphere_part(parent, meshes, &cabin_mat, 0.20, Transform::from_xyz(0.0, 0.15, 0.14).with_scale(Vec3::new(1.10, 0.60, 1.05)));
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.44, 0.03, 0.18), Transform::from_xyz(0.0, 0.28, 0.30));
            for side in [-1.0_f32, 1.0_f32] {
                for z in [-0.42_f32, 0.42_f32] {
                    sphere_part(parent, meshes, body_mat, 0.15, Transform::from_xyz(side * 0.32, -0.02, z).with_scale(Vec3::new(0.55, 0.50, 1.10)));
                }
                box_part(parent, meshes, accent_mat, Vec3::new(0.04, 0.02, 1.00), Transform::from_xyz(side * 0.33, 0.06, 0.0));
            }
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.46, 0.04, 0.05), Transform::from_xyz(0.0, 0.16, -0.58));
            for lx in [-0.17_f32, -0.05, 0.05, 0.17] {
                box_part(parent, meshes, &yellow_endurance_mat, Vec3::new(0.07, 0.05, 0.04), Transform::from_xyz(lx, 0.16, -0.60));
            }
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.66, 0.035, 0.16), Vec3::new(0.0, 0.24, 0.56), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for ex in [-0.33_f32, 0.33_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.02, 0.10, 0.16), Transform::from_xyz(ex, 0.21, 0.56));
            }
            box_part(parent, meshes, &taillight_mat, Vec3::new(0.50, 0.05, 0.04), Transform::from_xyz(0.0, 0.08, 0.63));
        }
        CarClass::TransAm => {
            // Wide muscle car: long hood, hood scoop, ducktail, fat arches.
            sphere_part(parent, meshes, &cabin_mat, 0.20, Transform::from_xyz(0.0, 0.13, 0.16).with_scale(Vec3::new(1.15, 0.55, 1.15)));
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.26, 0.06, 0.16), Transform::from_xyz(0.0, 0.18, -0.26));
            box_part(parent, meshes, &visor_mat, Vec3::new(0.42, 0.05, 0.05), Transform::from_xyz(0.0, 0.19, -0.02).with_rotation(Quat::from_rotation_x(0.45)));
            for side in [-1.0_f32, 1.0_f32] {
                for z in [-0.44_f32, 0.44_f32] {
                    sphere_part(parent, meshes, body_mat, 0.15, Transform::from_xyz(side * 0.33, -0.02, z).with_scale(Vec3::new(0.55, 0.50, 1.10)));
                }
                box_part(parent, meshes, accent_mat, Vec3::new(0.04, 0.02, 1.05), Transform::from_xyz(side * 0.33, 0.05, 0.0));
            }
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.64, 0.02, 0.12), Transform::from_xyz(0.0, -0.06, -0.62));
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.56, 0.03, 0.12), Vec3::new(0.0, 0.18, 0.62), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for hx in [-0.22_f32, 0.22_f32] {
                box_part(parent, meshes, &headlight_mat, Vec3::new(0.16, 0.05, 0.03), Transform::from_xyz(hx, 0.06, -0.64));
            }
            box_part(parent, meshes, &taillight_mat, Vec3::new(0.54, 0.05, 0.03), Transform::from_xyz(0.0, 0.08, 0.64));
        }
        CarClass::Group5 => {
            // Turbo wedge: flat nose, massive rear arches, huge wing on struts.
            sphere_part(parent, meshes, &cabin_mat, 0.17, Transform::from_xyz(0.0, 0.13, -0.08).with_scale(Vec3::new(0.95, 0.50, 1.25)));
            for side in [-1.0_f32, 1.0_f32] {
                sphere_part(parent, meshes, body_mat, 0.17, Transform::from_xyz(side * 0.31, -0.02, 0.38).with_scale(Vec3::new(0.55, 0.55, 1.35)));
            }
            box_part(parent, meshes, &carbon_mat, Vec3::new(0.66, 0.02, 0.10), Transform::from_xyz(0.0, -0.05, -0.62));
            flap_part(parent, meshes, &carbon_mat, Vec3::new(0.86, 0.03, 0.22), Vec3::new(0.0, 0.32, 0.60), Quat::IDENTITY, flap_rot, class, false, live_flaps);
            for wx in [-0.30_f32, 0.30_f32] {
                box_part(parent, meshes, &carbon_mat, Vec3::new(0.03, 0.26, 0.08), Transform::from_xyz(wx, 0.18, 0.58));
            }
            for ex in [-0.43_f32, 0.43_f32] {
                box_part(parent, meshes, accent_mat, Vec3::new(0.02, 0.20, 0.22), Transform::from_xyz(ex, 0.29, 0.60));
            }
            box_part(parent, meshes, &headlight_mat, Vec3::new(0.50, 0.04, 0.03), Transform::from_xyz(0.0, 0.02, -0.66));
            box_part(parent, meshes, &taillight_mat, Vec3::new(0.48, 0.05, 0.04), Transform::from_xyz(0.0, 0.07, 0.64));
        }
        CarClass::Custom => unreachable!("remapped to a body kit"),
    }

    signature_parts(parent, meshes, class, &carbon_mat, accent_mat);


    // Aero wing mirrors + side racing number plates
    for side in [-1.0_f32, 1.0_f32] {
        parent.spawn((
            Mesh3d(mirror_stalk_mesh.clone()),
            MeshMaterial3d(carbon_mat.clone()),
            Transform::from_xyz(side * 0.31, 0.085, -0.22),
        ));
        parent.spawn((
            Mesh3d(mirror_housing_mesh.clone()),
            MeshMaterial3d(body_mat.clone()),
            Transform::from_xyz(side * 0.36, 0.095, -0.22),
        ));
        parent.spawn((
            Mesh3d(number_plate_mesh.clone()),
            MeshMaterial3d(stripe_mat.clone()),
            Transform::from_xyz(side * 0.36, 0.015, 0.05),
        ));
    }

    // Central FIA flashing rain light + twin exhaust tips
    parent.spawn((
        Mesh3d(rain_light_mesh.clone()),
        MeshMaterial3d(taillight_mat.clone()),
        Transform::from_xyz(0.0, -0.025, 0.71),
    ));
    for tx in [-0.14_f32, 0.14_f32] {
        parent.spawn((
            Mesh3d(exhaust_mesh.clone()),
            MeshMaterial3d(alloy_rim_mat.clone()),
            Transform::from_xyz(tx, -0.05, 0.69)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
    }

    // Four detailed racing wheels: tire, ventilated brake rotor, painted caliper, crossed spokes & center lock
    let wheel_rot = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    for (wx, wz) in [
        (-0.35_f32, -0.44_f32),
        (0.35, -0.44),
        (-0.35, 0.44),
        (0.35, 0.44),
    ] {
        let side_sign = wx.signum();
        // The tyre: a torus widened along its own axle so it still reads as a fat
        // racing tyre, with the hole left open for the wheel face.
        parent.spawn((
            Mesh3d(wheel_mesh.clone()),
            MeshMaterial3d(wheel_mat.clone()),
            Transform::from_xyz(wx, -0.045, wz)
                .with_rotation(wheel_rot)
                .with_scale(Vec3::new(1.0, 1.6, 1.0)),
            WheelSpin { base: wheel_rot, angle: 0.0, axis: Vec3::Y },
        ));
        // Ventilated steel disc in the hole: the background every design is read against.
        parent.spawn((
            Mesh3d(rim_mesh.clone()),
            MeshMaterial3d(rim_back_mat.clone()),
            Transform::from_xyz(wx + side_sign * 0.012, -0.045, wz).with_rotation(wheel_rot),
            WheelSpin { base: wheel_rot, angle: 0.0, axis: Vec3::Y },
        ));
        // Painted caliper, seen through the spokes.
        box_part(
            parent,
            meshes,
            accent_mat,
            Vec3::new(0.030, 0.048, 0.042),
            Transform::from_xyz(wx + side_sign * 0.026, -0.045, wz - 0.035),
        );
        // Outer lip in the chosen rim colour, on every design.
        parent.spawn((
            Mesh3d(rim_lip_mesh.clone()),
            MeshMaterial3d(rim_mat.clone()),
            Transform::from_xyz(wx + side_sign * 0.036, -0.045, wz).with_rotation(wheel_rot),
            WheelSpin { base: wheel_rot, angle: 0.0, axis: Vec3::Y },
        ));
        // Spokes are diameter bars in the wheel plane, rotated about the axle. They sit
        // proud of the tyre, so the count and the thickness are what the eye reads.
        let (blades, width) = match rim_style {
            RimStyle::TurboFan => (14_usize, 0.012),
            RimStyle::FiveSpoke => (5, 0.017),
            RimStyle::Mesh => (20, 0.006),
            RimStyle::Dish => (0, 0.0),
            RimStyle::Star => (5, 0.019),
        };
        for k in 0..blades {
            let angle = k as f32 * std::f32::consts::TAU / blades as f32;
            let spoke_rot = Quat::from_rotation_x(angle);
            let out = spoke_rot * Vec3::Y * SPOKE_REACH;
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.014, SPOKE_LENGTH, width))),
                MeshMaterial3d(rim_mat.clone()),
                Transform::from_xyz(wx + side_sign * 0.042, -0.045 + out.y, wz + out.z)
                    .with_rotation(spoke_rot),
                WheelSpin { base: spoke_rot, angle: 0.0, axis: Vec3::X },
            ));
        }
        // Star: a second, shorter set between the first, forming points.
        if rim_style == RimStyle::Star {
            for k in 0..5 {
                let angle = k as f32 * std::f32::consts::TAU / 5.0
                    + std::f32::consts::TAU / 10.0;
                let spoke_rot = Quat::from_rotation_x(angle);
                let out = spoke_rot * Vec3::Y * SPOKE_REACH;
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.012, SPOKE_LENGTH, 0.010))),
                    MeshMaterial3d(rim_mat.clone()),
                    Transform::from_xyz(wx + side_sign * 0.046, -0.045 + out.y, wz + out.z)
                        .with_rotation(spoke_rot),
                    WheelSpin { base: spoke_rot, angle: 0.0, axis: Vec3::X },
                ));
            }
        }
        // Dish: one flat coloured face filling the hole, only a centre cap stands out.
        if rim_style == RimStyle::Dish {
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.074, 0.012))),
                MeshMaterial3d(rim_mat.clone()),
                Transform::from_xyz(wx + side_sign * 0.040, -0.045, wz)
                    .with_rotation(wheel_rot),
                WheelSpin { base: wheel_rot, angle: 0.0, axis: Vec3::Y },
            ));
        }
        parent.spawn((
            Mesh3d(hub_mesh.clone()),
            MeshMaterial3d(rim_mat.clone()),
            Transform::from_xyz(wx, -0.045, wz).with_rotation(wheel_rot),
            WheelSpin { base: wheel_rot, angle: 0.0, axis: Vec3::Y },
        ));
    }

    crate::car_finish::attach(parent, meshes, materials, kit, body_mat, accent_mat);
}

