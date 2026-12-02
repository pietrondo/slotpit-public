//! Live showroom behind the car picker: the selected car sits on a turntable at the
//! origin while the setup flow is open, and the camera frames it on the car page.

use bevy::prelude::*;

use crate::car::{aero_setup, build_car_visuals, livery_materials, CarClass};
use crate::{GameState, MenuPage, RaceConfig};

/// The car on the showroom turntable; `class` tells the sync system when to rebuild.
#[derive(Component)]
pub(crate) struct ShowroomCar {
    class: CarClass,
}

/// Floor, turntable and first car when the setup flow opens.
pub(crate) fn setup_showroom_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<RaceConfig>,
) {
    crate::garage::spawn_turntable(&mut commands, &mut meshes, &mut materials, GameState::SetupMenu);
    spawn_car(&mut commands, &mut meshes, &mut materials, &config);
}

fn spawn_car(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    config: &RaceConfig,
) {
    let class = config.player_car_class;
    // Browse a class in its own paint; the studio keeps the player's livery.
    let livery = if class == CarClass::Custom {
        config.livery
    } else {
        class.signature_livery()
    };
    let (body_mat, accent_mat, rim_mat) = livery_materials(materials, livery);
    let (flap_rot, front_flap) = aero_setup(config);
    commands
        .spawn((
            // Platform top is 0.33; wheels sit 0.18 below the car root.
            Transform::from_xyz(0.0, 0.51, 0.0)
                .with_rotation(Quat::from_rotation_y(2.55)),
            Visibility::default(),
            ShowroomCar { class },
            DespawnOnExit(GameState::SetupMenu),
        ))
        .with_children(|parent| {
            build_car_visuals(
                parent,
                meshes,
                materials,
                class,
                &body_mat,
                &accent_mat,
                &rim_mat,
                flap_rot,
                front_flap,
                true,
                config.rim_style,
                config.custom_body,
            );
        });
}

/// Rebuilds the car when the player picks another class.
pub(crate) fn sync_showroom_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<RaceConfig>,
    cars: Query<(Entity, &ShowroomCar)>,
) {
    match cars.single() {
        Ok((entity, car)) if car.class != config.player_car_class => {
            commands.entity(entity).despawn();
            spawn_car(&mut commands, &mut meshes, &mut materials, &config);
        }
        Ok(_) => {}
        Err(_) => spawn_car(&mut commands, &mut meshes, &mut materials, &config),
    }
}

/// Slowly turns the car while the player is choosing.
pub(crate) fn spin_showroom_system(
    time: Res<Time>,
    page: Res<MenuPage>,
    mut cars: Query<&mut Transform, With<ShowroomCar>>,
) {
    if *page != MenuPage::Car {
        return;
    }
    for mut transform in &mut cars {
        transform.rotate_y(time.delta_secs() * 0.15);
    }
}

/// The studio sun and horizon would sit behind the showroom; hide them on the car page.
pub(crate) fn hide_studio_backdrop(
    page: Res<MenuPage>,
    mut backdrop: Query<&mut Visibility, With<crate::world::StudioBackdrop>>,
) {
    let wanted = if *page == MenuPage::Car {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut visibility in &mut backdrop {
        *visibility = wanted;
    }
}
