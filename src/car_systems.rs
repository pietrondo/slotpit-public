//! Building the grid, tilting the wings and spinning the wheels.


use crate::ai::{AiDriver, AiPersonality};
use crate::input_settings::Action;
use crate::track::TrackSpline;
use crate::{GameState, RaceConfig, RaceLogger};
use crate::car::*;

/// Spawns one box-shaped body part under the car root.
/// Spawns the player car and three AI opponents with distinct competition classes and personalities.
pub fn spawn_cars_system(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    track: Res<TrackSpline>,
    config: Res<RaceConfig>,
) {
    struct CarSpec {
        id: u8,
        name: String,
        livery: Livery,
        car_class: CarClass,
        tire_compound: TireCompound,
        wing_flap: f32,
        front_flap: f32,
        lane: usize,
        start_offset: f32,
        is_player: bool,
        personality: Option<AiPersonality>,
    }

    let player_name = if config.player_name.trim().is_empty() {
        "Player".to_string()
    } else {
        config.player_name.trim().to_string()
    };
    let ai_classes: Vec<CarClass> = CarClass::ALL
        .into_iter()
        .filter(|&c| c != config.player_car_class && c != CarClass::Custom)
        .collect();
    let ai_last = ai_classes.len().saturating_sub(1);
    let ai_picks = [
        ai_classes[0],
        ai_classes[ai_last / 2],
        ai_classes[ai_last],
    ];
    let ai_livery = |body: [u8; 3], class: CarClass| Livery {
        body,
        accent: body,
        rim: if class == CarClass::GroupCLegend {
            [235, 184, 61]
        } else {
            [204, 214, 230]
        },
    };

    let specs = [
        CarSpec {
            id: 0,
            name: player_name,
            livery: config.livery,
            car_class: config.player_car_class,
            tire_compound: config.player_tire_compound,
            wing_flap: config.wing_flap[config.player_car_class.index()],
            front_flap: config.front_flap[config.player_car_class.index()],
            lane: 0,
            start_offset: 0.0,
            is_player: true,
            personality: None,
        },
        CarSpec {
            id: 1,
            name: format!("Apex {} (AI)", ai_picks[0].label()),
            livery: ai_livery([26, 158, 250], ai_picks[0]),
            car_class: ai_picks[0],
            tire_compound: TireCompound::NsrUltragripSoft,
            wing_flap: 0.65,
            front_flap: 0.55,
            lane: 1,
            start_offset: 0.0,
            is_player: false,
            personality: Some(AiPersonality::Aggressive),
        },
        CarSpec {
            id: 2,
            name: format!("Precision {} (AI)", ai_picks[1].label()),
            livery: ai_livery([36, 219, 117], ai_picks[1]),
            car_class: ai_picks[1],
            tire_compound: TireCompound::SlotItF22Medium,
            wing_flap: 0.55,
            front_flap: 0.50,
            lane: 0,
            start_offset: 2.8,
            is_player: false,
            personality: Some(AiPersonality::Conservative),
        },
        CarSpec {
            id: 3,
            name: format!("Phantom {} (AI)", ai_picks[2].label()),
            livery: ai_livery([250, 184, 26], ai_picks[2]),
            car_class: ai_picks[2],
            tire_compound: TireCompound::ScaleautoProCompFoam,
            wing_flap: 0.60,
            front_flap: 0.60,
            lane: 1,
            start_offset: 2.8,
            is_player: false,
            personality: Some(AiPersonality::Adaptive),
        },
    ];

    for spec in specs {
        let start_d = (track.total_length - spec.start_offset - 1.5).rem_euclid(track.total_length);
        let (_, bead) = track.sample_at_distance(start_d);
        let lane_offset = track.lane_offsets[spec.lane];
        let world_pos = track.lane_world_position(&bead, lane_offset) + bead.normal * 0.16;
        let rot = Transform::from_translation(world_pos)
            .looking_to(bead.tangent, bead.normal)
            .rotation;

        let (body_mat, accent_mat, rim_mat) = livery_materials(&mut materials, spec.livery);


        let mut physics = spec.car_class.physics_preset();
        spec.tire_compound.apply_to(&mut physics);
        physics.wing_flap = spec.wing_flap.clamp(0.0, 1.0);
        physics.front_flap = if spec.car_class.has_front_wing() { spec.front_flap.clamp(0.0, 1.0) } else { 0.0 };
        if spec.is_player {
            config.motor.apply_to(&mut physics);
            physics.mass += config.ballast_g.clamp(0.0, 40.0) / 1000.0;
            // Shorter final drive: more force, more drag (lower top speed).
            let gear = config.gear_ratio.clamp(0.8, 1.2);
            physics.max_motor_force *= gear;
            physics.drag_coeff *= gear * gear;
            // Stronger magnet: more grip, more rolling drag.
            let magnet = config.magnet_strength.clamp(0.0, 1.0);
            physics.magnet_downforce *= 0.75 + 0.5 * magnet;
            physics.rolling_resistance += 0.02 * magnet;
        }
        // Ground under the car: gravel, damp and ice change every car, not just the player.
        physics.grip_coeff *= track.surface.grip();
        physics.rolling_resistance += track.surface.rolling_drag();
        let flap_rot = Quat::from_rotation_x((spec.wing_flap - 0.5) * 0.7);
        let mut dist = DistanceOnTrack::new(start_d);
        dist.total_distance = -(spec.start_offset + 1.5);

        let mut entity_cmd = commands.spawn((
            Transform::from_translation(world_pos).with_rotation(rot),
            Visibility::default(),
            SlotCar {
                id: spec.id,
                name: spec.name,
                color: spec.livery.body_color(),
                car_class: spec.car_class,
                tire_compound: spec.tire_compound,
                is_player: spec.is_player,
                lane: spec.lane,
                target_lane: spec.lane,
                pending_lane_switch: None,
                lane_offset,
                lane_switch_cooldown: 0.0,
                slip_angle_deg: 0.0,
                collision_cooldown: 0.0,
                collision_count: 0,
            },
            physics,
            dist,
            DeslotedState::default(),
            SpeedTrail::default(),
            DespawnOnExit(GameState::Racing),
        ));


        entity_cmd.with_children(|parent| {
            // A short-range neon glow that travels with the car: the synthwave signature.
            parent.spawn((
                PointLight {
                    color: spec.livery.accent_color(),
                    intensity: 12_000.0,
                    range: 10.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, 0.5, 0.0),
            ));
            let shell = if spec.is_player {
                config.custom_body.as_class()
            } else {
                spec.car_class
            };
            build_car_visuals(
                parent,
                &mut meshes,
                &mut materials,
                shell,
                &body_mat,
                &accent_mat,
                &rim_mat,
                flap_rot,
                spec.front_flap,
                false,
                config.rim_style,
                config.custom_body,
            );
        });

        if spec.is_player {
            entity_cmd.insert(PlayerCar);
        } else if let Some(personality) = spec.personality {
            entity_cmd.insert(AiDriver::new(personality));
        }
    }
}


/// Tilts the wing elements that belong to the studio preview, live from the sliders.
pub fn animate_aero_flaps_system(config: Res<RaceConfig>, mut flaps: Query<(&mut Transform, &AeroFlap)>) {
    for (mut transform, flap) in &mut flaps {
        if !flap.live {
            continue;
        }
        let idx = flap.class.index();
        let angle = if flap.front {
            (config.front_flap[idx] - 0.5) * 0.5
        } else {
            (config.wing_flap[idx] - 0.5) * 0.7
        };
        transform.rotation = flap.base * Quat::from_rotation_x(angle);
    }
}

/// Spins each wheel mesh around its axle using the parent car's speed.
pub fn spin_wheels_system(
    time: Res<Time>,
    cars: Query<&CarPhysics>,
    mut wheels: Query<(&mut Transform, &mut WheelSpin, &ChildOf)>,
) {
    let dt = time.delta_secs();
    for (mut transform, mut wheel, child) in &mut wheels {
        let Ok(physics) = cars.get(child.parent()) else {
            continue;
        };
        // One radius for the whole wheel, or rim and tyre would desync.
        wheel.angle =
            (wheel.angle + physics.speed / WHEEL_RADIUS * dt).rem_euclid(std::f32::consts::TAU);
        // Spin around the part's own axis: a cylinder rolls around its local Y, a spoke
        // lies in the wheel plane and turns around local X. Using one axis for both made
        // the tyre tumble like a coin.
        transform.rotation = wheel.base * Quat::from_axis_angle(wheel.axis, wheel.angle);
    }
}

/// Reads keyboard and analog gamepad trigger/button inputs for the player slot car.
pub fn player_input_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    time: Res<Time>,
    track: Res<TrackSpline>,
    calibration: Res<crate::input_settings::InputSettings>,
    logger: Option<Res<RaceLogger>>,
    mut cars: Query<(
        &mut SlotCar,
        &mut CarPhysics,
        &DistanceOnTrack,
        &mut DeslotedState,
        Option<&PlayerCar>,
    )>,
) {
    let dt = time.delta_secs();
    let opponent_positions: Vec<(usize, f32)> = cars
        .iter()
        .filter(|(_, _, _, deslot, is_player)| is_player.is_none() && !deslot.is_desloted)
        .map(|(c, _, d, _, _)| (c.lane, d.distance))
        .collect();

    let Some((mut car, mut physics, dist, mut deslot, _)) = cars
        .iter_mut()
        .find(|(_, _, _, _, is_player)| is_player.is_some())
    else {
        return;
    };

    car.lane_switch_cooldown = (car.lane_switch_cooldown - dt).max(0.0);

    // Manual track recovery shortcut (keyboard R or gamepad D-pad down).
    let pad_reset = gamepads
        .iter()
        .any(|g| g.just_pressed(GamepadButton::DPadDown));
    let bindings = &calibration.bindings;
    if (bindings.just_pressed(&keyboard, Action::Reset) || pad_reset) && deslot.is_desloted {
        deslot.timer = 0.0;
    }

    // Analog throttle & brake from keyboard or gamepad triggers.
    let mut throttle_target: f32 = if bindings.pressed(&keyboard, Action::Throttle) {
        1.0
    } else {
        0.0
    };

    let mut brake_target: f32 = if bindings.pressed(&keyboard, Action::Brake) {
        1.0
    } else {
        0.0
    };

    let mut want_lane_left = bindings.just_pressed(&keyboard, Action::LaneLeft);
    let mut want_lane_right = bindings.just_pressed(&keyboard, Action::LaneRight);
    let mut want_lane_toggle = bindings.just_pressed(&keyboard, Action::Swap);

    for gamepad in &gamepads {
        // The trigger is an axis: its travel (calibrated in the settings page) sets the
        // throttle, so half a squeeze is half throttle instead of on/off.
        let rt = calibration.shape(gamepad.get(GamepadButton::RightTrigger2).unwrap_or(0.0));
        let lt = calibration.shape(gamepad.get(GamepadButton::LeftTrigger2).unwrap_or(0.0));
        let (gas, brake) = if calibration.swap_triggers {
            (lt, rt)
        } else {
            (rt, lt)
        };
        if gas > 0.0 {
            throttle_target = throttle_target.max(gas);
        }
        if gamepad.pressed(GamepadButton::South) {
            throttle_target = 1.0;
        }
        if brake > 0.0 {
            brake_target = brake_target.max(brake);
        }
        if gamepad.just_pressed(GamepadButton::DPadLeft)
            || gamepad.just_pressed(GamepadButton::West)
        {
            want_lane_left = true;
        }
        if gamepad.just_pressed(GamepadButton::DPadRight)
            || gamepad.just_pressed(GamepadButton::East)
        {
            want_lane_right = true;
        }
        if gamepad.just_pressed(GamepadButton::North) {
            want_lane_toggle = true;
        }
    }

    // Fast off-throttle lift response so players can save corner drifts immediately.
    let throttle_ramp = if throttle_target < physics.throttle {
        (dt * 24.0).min(1.0)
    } else {
        (dt * 11.0).min(1.0)
    };
    let brake_ramp = (dt * 16.0).min(1.0);
    physics.throttle += (throttle_target - physics.throttle) * throttle_ramp;
    physics.brake += (brake_target - physics.brake) * brake_ramp;

    // Digital slot car lane-change pre-arming (Carrera/Scalextric/oXigen style):
    // the button only works when a crossover gate is close ahead.
    if !deslot.is_desloted {
        let gate_in_reach = track.next_gate_ahead(dist.distance, 16.0).is_some();
        let prev_armed = car.pending_lane_switch;
        if !gate_in_reach {
            car.pending_lane_switch = None;
        } else if want_lane_left {
            car.pending_lane_switch = if car.target_lane != 0 { Some(0) } else { None };
        } else if want_lane_right {
            car.pending_lane_switch = if car.target_lane != 1 { Some(1) } else { None };
        } else if want_lane_toggle {
            car.pending_lane_switch = if car.pending_lane_switch.is_some() {
                None
            } else {
                Some(1 - car.target_lane)
            };
        }

        if car.pending_lane_switch != prev_armed
            && let Some(target) = car.pending_lane_switch
                && let Some(log) = &logger {
                    log.log(format!(
                        "[LC_ARMED] {}({}) armed switch -> lane {} at dist={:.1}m spd={:.1}m/s",
                        car.name,
                        car.car_class.label(),
                        target + 1,
                        dist.distance,
                        physics.speed
                    ));
                }

        let (bead_idx, current_bead) = track.sample_at_distance(dist.distance);
        let track_len = track.total_length.max(1.0);
        let target_lane_clear = car.pending_lane_switch.is_none_or(|desired_lane| {
            !opponent_positions.iter().any(|&(opp_lane, opp_dist)| {
                if opp_lane != desired_lane {
                    return false;
                }
                let raw_gap = (opp_dist - dist.distance).rem_euclid(track_len);
                let signed_gap = if raw_gap > track_len * 0.5 {
                    raw_gap - track_len
                } else {
                    raw_gap
                };
                signed_gap.abs() < 1.45
            })
        });
        if target_lane_clear
            && let Some((from_lane, to_lane)) =
                try_actuate_digital_lane_switch(&mut car, &current_bead)
                && let Some(log) = &logger {
                    log.log(format!(
                        "[LC_SWITCH] {}({}) solenoid flipped lane {} -> {} at dist={:.1}m (bead {}) spd={:.1}m/s curv={:.4}",
                        car.name,
                        car.car_class.label(),
                        from_lane + 1,
                        to_lane + 1,
                        dist.distance,
                        bead_idx,
                        physics.speed,
                        current_bead.curvature
                    ));
                }
    }
}

