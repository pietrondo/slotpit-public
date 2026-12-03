//! 3D livery studio: the selected car spins on a turntable while the player
//! repaints body, details and rims with live material updates.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::assembly::{natural_body, Assembly};
use crate::car::{livery_materials, BodyKit, CarClass, MotorPreset, RimStyle, TireCompound};
use crate::car::{aero_setup, build_car_visuals};
use crate::shots::ShotMode;
use crate::video::VideoSettings;
use crate::{GameState, RaceConfig};

/// Turntable car and the three paint materials that get updated live.
#[derive(Component)]
pub struct GarageCar {
    class: CarClass,
    body: BodyKit,
    rim_style: RimStyle,
    body_mat: Handle<StandardMaterial>,
    accent_mat: Handle<StandardMaterial>,
    rim_mat: Handle<StandardMaterial>,
}

/// Floor, platform and neon rim of a turntable room, removed with `exit`.
pub(crate) fn spawn_turntable(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    exit: GameState,
) {
    // Floor far below the platform, so the car sits in a room instead of in a void.
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(14.0, 0.05))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.02, 0.025, 0.045),
            metallic: 0.9,
            perceptual_roughness: 0.18,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.05, 0.0),
        DespawnOnExit(exit),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(1.55, 0.14))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.15),
            metallic: 0.72,
            perceptual_roughness: 0.32,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.26, 0.0),
        DespawnOnExit(exit),
    ));
    // Neon rim: a torus, not a filled disc (a disc hid the whole platform).
    commands.spawn((
        Mesh3d(meshes.add(Torus::new(1.52, 1.56))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.15, 0.72, 0.95),
            emissive: LinearRgba::new(1.2, 4.0, 6.0, 1.0),
            ..default()
        })),
        Transform::from_xyz(0.0, 0.34, 0.0),
        DespawnOnExit(exit),
    ));
}

/// Builds the platform plus the current car when the garage opens.
pub fn setup_garage_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<RaceConfig>,
) {
    spawn_turntable(&mut commands, &mut meshes, &mut materials, GameState::Garage);
    spawn_garage_car(&mut commands, &mut meshes, &mut materials, &config);
}

fn spawn_garage_car(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    config: &RaceConfig,
) {
    let class = config.player_car_class;
    let shell = config.custom_body.as_class();
    let (body_mat, accent_mat, rim_mat) = livery_materials(materials, config.livery);
    let (flap_rot, front_flap) = aero_setup(config);
    let (body_vis, accent_vis, rim_vis) = (body_mat.clone(), accent_mat.clone(), rim_mat.clone());
    commands
        .spawn((
            // Platform top is 0.33; wheels sit 0.18 below the car root.
            Transform::from_xyz(0.0, 0.51, 0.0),
            Visibility::default(),
            GarageCar {
                class,
                body: config.custom_body,
                rim_style: config.rim_style,
                body_mat,
                accent_mat,
                rim_mat,
            },
            DespawnOnExit(GameState::Garage),
        ))
        .with_children(|parent| {
            build_car_visuals(
                parent,
                meshes,
                materials,
                shell,
                &body_vis,
                &accent_vis,
                &rim_vis,
                flap_rot,
                front_flap,
                true,
                config.rim_style,
                config.custom_body,
            );
        });
}

/// Slowly rotates the car so every panel catches the studio light.
pub fn garage_spin_system(
    time: Res<Time>,
    shot: Option<Res<ShotMode>>,
    mut cars: Query<&mut Transform, With<GarageCar>>,
) {
    for mut transform in &mut cars {
        if shot.is_some() {
            // Front three-quarter: the wing no longer hides the whole body.
            transform.rotation = Quat::from_rotation_y(2.55);
        } else {
            transform.rotate_y(time.delta_secs() * 0.55);
        }
    }
}

/// Pushes livery edits into the live materials, and rebuilds when the model changes.
pub fn garage_sync_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<RaceConfig>,
    cars: Query<(Entity, &GarageCar)>,
) {
    let Ok((entity, car)) = cars.single() else {
        return;
    };
    // A new rim is new geometry, not a new colour: rebuild the mesh.
    if car.class != config.player_car_class
        || car.body != config.custom_body
        || car.rim_style != config.rim_style
    {
        commands.entity(entity).despawn();
        spawn_garage_car(&mut commands, &mut meshes, &mut materials, &config);
        return;
    }
    if let Some(mut mat) = materials.get_mut(&car.body_mat) {
        mat.base_color = config.livery.body_color();
    }
    if let Some(mut mat) = materials.get_mut(&car.accent_mat) {
        mat.base_color = config.livery.accent_color();
        mat.emissive = LinearRgba::from(config.livery.accent_color()) * 1.25;
    }
    if let Some(mut mat) = materials.get_mut(&car.rim_mat) {
        mat.base_color = config.livery.rim_color();
    }
}

/// Right-hand panel: model picker, colour pickers and wing flap.
pub fn garage_ui_system(
    mut contexts: EguiContexts,
    mut config: ResMut<RaceConfig>,
    mut video: ResMut<VideoSettings>,
    mut next_state: ResMut<NextState<GameState>>,
    gamepads: Query<&Gamepad>,
    shot: Option<Res<ShotMode>>,
) {
    if shot.is_some() {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let lang = config.language;
    let mut leave = gamepads
        .iter()
        .any(|g| g.just_pressed(GamepadButton::East) || g.just_pressed(GamepadButton::Select));

    let mut root = crate::ui::root_ui(ctx);
    egui::Panel::right("garage_panel")
        .resizable(false)
        .default_size(340.0)
        .show(&mut root, |ui| {
            // The controls are taller than a laptop screen; without this the bottom
            // half (rims, volumes, back button) was simply unreachable.
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
            ui.add_space(10.0);
            ui.heading(
                egui::RichText::new(lang.pick("STUDIO LIVERY", "LIVERY STUDIO"))
                    .size(22.0)
                    .color(egui::Color32::from_rgb(90, 210, 255)),
            );
            ui.label(
                egui::RichText::new(lang.pick(
                    "La macchina gira: scegli i colori e vedi il risultato dal vivo.",
                    "The car is spinning: pick colours and watch it live.",
                ))
                .size(11.5)
                .color(egui::Color32::from_rgb(160, 175, 195)),
            );
            ui.add_space(10.0);

            let mut class = config.player_car_class;
            egui::ComboBox::from_label(lang.pick("Modello", "Model"))
                .selected_text(class.label())
                .show_ui(ui, |ui| {
                    for option in CarClass::ALL {
                        ui.selectable_value(&mut class, option, option.label());
                    }
                });
            if class != config.player_car_class {
                config.player_car_class = class;
                // A new class starts with the shell that belongs to it.
                config.custom_body = natural_body(class);
            }
            ui.label(
                egui::RichText::new(class.summary(lang))
                    .size(11.5)
                    .color(egui::Color32::from_rgb(150, 170, 195)),
            );

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(lang.pick("ASSEMBLAGGIO", "ASSEMBLY"))
                    .strong()
                    .size(14.0)
                    .color(egui::Color32::from_rgb(90, 210, 255)),
            );

            ui.label(
                egui::RichText::new(lang.pick("BLOCCHI CORPO", "BODY BLOCKS"))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(150, 168, 190)),
            );
            ui.horizontal(|ui| {
                for kit in BodyKit::ALL {
                    if ui
                        .selectable_label(config.custom_body == kit, kit.label(lang))
                        .on_hover_text(kit.hint(lang))
                        .clicked()
                    {
                        config.custom_body = kit;
                    }
                }
            });

            let mut motor = config.motor;
            egui::ComboBox::from_label(lang.pick("Motore", "Motor"))
                .selected_text(motor.short_label())
                .show_ui(ui, |ui| {
                    for option in MotorPreset::ALL {
                        ui.selectable_value(&mut motor, option, option.label(lang));
                    }
                });
            config.motor = motor;
            ui.label(
                egui::RichText::new(motor.description(lang))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(150, 170, 195)),
            );

            let mut tyre = config.player_tire_compound;
            egui::ComboBox::from_label(lang.pick("Pneumatici", "Tyres"))
                .selected_text(tyre.short_label())
                .show_ui(ui, |ui| {
                    for option in TireCompound::ALL {
                        ui.selectable_value(&mut tyre, option, option.label(lang));
                    }
                });
            config.player_tire_compound = tyre;
            ui.label(
                egui::RichText::new(tyre.description(lang))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(150, 170, 195)),
            );

            ui.add(
                egui::Slider::new(&mut config.ballast_g, 0.0..=30.0)
                    .step_by(1.0)
                    .suffix(" g")
                    .text(lang.pick("Zavorra", "Ballast")),
            )
            .on_hover_text(lang.pick("Peso extra: più stabile, più lenta.", "Extra weight: more stable, slower."));

            let assembly = Assembly::from_config(&config);
            ui.label(
                egui::RichText::new(format!(
                    "{}: {:.0} g  |  {}: {:.2} N",
                    lang.pick("Peso", "Mass"),
                    assembly.mass_g(config.player_car_class),
                    lang.pick("Spinta", "Drive"),
                    assembly.drive_n(config.player_car_class)
                ))
                .size(11.0)
                .color(egui::Color32::from_rgb(150, 200, 230)),
            );

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(6.0);

            ui.label(
                egui::RichText::new(lang.pick("Carrozzeria", "Body"))
                    .strong()
                    .size(13.0),
            );
            ui.color_edit_button_srgb(&mut config.livery.body)
                .on_hover_text(lang.pick("Colore della carrozzeria.", "Body colour."));
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(lang.pick("Dettagli", "Details"))
                    .strong()
                    .size(13.0),
            );
            ui.color_edit_button_srgb(&mut config.livery.accent)
                .on_hover_text(lang.pick("Colore di dettagli, pinne e strisce.", "Accent colour for details, wings and stripes."));
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(lang.pick("Cerchi", "Rims"))
                    .strong()
                    .size(13.0),
            );
            ui.color_edit_button_srgb(&mut config.livery.rim)
                .on_hover_text(lang.pick("Colore dei cerchi.", "Rim colour."));
            ui.label(
                egui::RichText::new(lang.pick("Disegno cerchi", "Rim design"))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(150, 168, 190)),
            );
            ui.horizontal(|ui| {
                for style in RimStyle::ALL {
                    let selected = config.rim_style == style;
                    let fill = if selected {
                        egui::Color32::from_rgb(22, 146, 220)
                    } else {
                        egui::Color32::from_rgb(20, 27, 42)
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(style.label(lang))
                                    .size(12.0)
                                    .color(egui::Color32::WHITE),
                            )
                            .min_size(egui::vec2(78.0, 26.0))
                            .corner_radius(6.0)
                            .fill(fill),
                        )
                        .on_hover_text(style.hint(lang))
                        .clicked()
                    {
                        config.rim_style = style;
                    }
                }
            });

            ui.add_space(10.0);
            ui.add(
                egui::Slider::new(&mut config.gear_ratio, 0.8..=1.2)
                    .step_by(0.02)
                    .text(lang.pick("Rapporto finale", "Final drive")),
            )
            .on_hover_text(lang.pick("Accorcia o allunga i rapporti: accelerate contro velocità di punta.", "Shortens or lengthens the gearing: acceleration against top speed."));
            ui.add(
                egui::Slider::new(&mut config.magnet_strength, 0.0..=1.0)
                    .step_by(0.05)
                    .text(lang.pick("Magnete", "Magnet")),
            )
            .on_hover_text(lang.pick("Forza che tiene l'auto nello slot.", "How hard the car is held in the slot."));
            ui.add(
                egui::Slider::new(&mut config.sfx_volume, 0.0..=1.0)
                    .text(lang.pick("Volume effetti", "SFX volume")),
            )
            .on_hover_text(lang.pick("Volume di motore e pneumatici.", "Engine and tyre volume."));
            ui.add(
                egui::Slider::new(&mut config.music_volume, 0.0..=1.0)
                    .text(lang.pick("Volume musica", "Music volume")),
            )
            .on_hover_text(lang.pick("Volume della colonna sonora.", "Soundtrack volume."));

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(lang.pick("VIDEO", "VIDEO"))
                    .strong()
                    .size(13.0),
            );
            if crate::ui::video_block(ui, lang, &mut video) {
                video.save();
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(6.0);
            let idx = config.player_car_class.index();
            ui.label(
                egui::RichText::new(lang.pick("Flap Alettone", "Wing Flap"))
                    .strong()
                    .size(13.0),
            );
            ui.add(
                egui::Slider::new(&mut config.wing_flap[idx], 0.0..=1.0)
                    .step_by(0.05)
                    .text(lang.pick("Basso / Alto", "Low / High")),
            );
            let mut preview = config.player_car_class.physics_preset();
            preview.wing_flap = config.wing_flap[idx];
            preview.front_flap = if config.player_car_class.has_front_wing() {
                config.front_flap[idx]
            } else {
                0.0
            };
            ui.label(
                egui::RichText::new(format!(
                    "{} {:.2} N  |  {} {:.2} N @25m/s",
                    lang.pick("Carico", "Downforce"),
                    preview.aero_downforce_at(25.0),
                    lang.pick("Resistenza", "Drag"),
                    preview.aero_drag_at(25.0)
                ))
                .size(11.0)
                .color(egui::Color32::from_rgb(150, 200, 230)),
            );
            if config.player_car_class.has_front_wing() {
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(lang.pick("Flap Anteriore", "Front Flap"))
                        .strong()
                        .size(13.0),
                );
                ui.add(
                    egui::Slider::new(&mut config.front_flap[idx], 0.0..=1.0)
                        .step_by(0.05)
                        .text(lang.pick("Inserimento", "Turn-in")),
                );
            } else {
                ui.label(
                    egui::RichText::new(lang.pick(
                        "Modello senza alettone anteriore.",
                        "This model has no front wing.",
                    ))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(150, 160, 175)),
                );
            }

            ui.add_space(18.0);
            if ui
                .add_sized(
                    [ui.available_width(), 38.0],
                    egui::Button::new(
                        egui::RichText::new(lang.pick("< TORNA AL PADDOCK", "< BACK TO PADDOCK"))
                            .size(14.0)
                            .strong(),
                    ),
                )
                .clicked()
            {
                leave = true;
            }
                });
        });

    if leave || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        next_state.set(GameState::SetupMenu);
    }
}
