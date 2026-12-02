//! Headless track/car harness: `slotpit.exe --track-test[=quick|full]`.
//!
//! Runs the real AI and physics in a minimal Bevy app — no window, no audio, no
//! renderer — over every track, and optionally every car class. It writes a CSV
//! and prints the combinations that deslot, which is what "does this track work"
//! actually means.

use std::time::Duration;

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;

use crate::ai::{ai_lookahead_system, AiDriver, AiPersonality};
use crate::car::{CarClass, CarPhysics, DeslotedState, DistanceOnTrack, SlotCar, TireCompound};
use crate::physics::{deslot_recovery_system, slot_physics_system};
use crate::track::{TrackPreset, TrackSpline};
use crate::RaceConfig;

/// One simulated combination.
struct Combo {
    track: TrackPreset,
    class: CarClass,
}

struct Outcome {
    track: &'static str,
    class: &'static str,
    laps: u32,
    distance: f32,
    best_lap: Option<f32>,
    deslots: u32,
    collisions: u32,
    top_speed: f32,
}

fn args() -> (bool, bool, u32, String) {
    // (enabled, full_matrix, frames, out_path)
    let mut enabled = false;
    let mut full = false;
    let mut frames = 1800; // 30 s at 60 Hz: enough for ~4 laps on every track
    let mut out = "dist/tests/track-matrix.csv".to_string();

    for arg in std::env::args().skip(1) {
        if arg == "--track-test" {
            enabled = true;
        } else if let Some(v) = arg.strip_prefix("--track-test=") {
            enabled = true;
            full = v == "full";
        } else if let Some(v) = arg.strip_prefix("--test-frames=") {
            frames = v.parse().unwrap_or(frames);
        } else if let Some(v) = arg.strip_prefix("--test-out=") {
            out = v.trim_matches('"').to_string();
        }
    }
    (enabled, full, frames, out)
}

/// True when the process should run the harness instead of the game.
pub fn run_from_args() -> bool {
    let (enabled, full, frames, out) = args();
    if !enabled {
        return false;
    }

    let combos: Vec<Combo> = if full {
        TrackPreset::ALL
            .iter()
            .flat_map(|t| {
                CarClass::ALL.iter().map(move |c| Combo {
                    track: *t,
                    class: *c,
                })
            })
            .collect()
    } else {
        TrackPreset::ALL
            .iter()
            .map(|t| Combo {
                track: *t,
                class: CarClass::Gt3Pro,
            })
            .collect()
    };

    println!(
        "track-test: {} combinations, {:.0} s simulated each, no audio, no window",
        combos.len(),
        frames as f32 / 60.0
    );

    let mut outcomes = Vec::with_capacity(combos.len());
    for combo in &combos {
        outcomes.push(simulate(combo, frames));
    }

    // ---- CSV -----------------------------------------------------------------
    if let Some(dir) = std::path::Path::new(&out).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut csv = String::from(
        "track,class,laps,distance_m,best_lap_s,deslots,collisions,top_speed_m_s\n",
    );
    for o in &outcomes {
        csv.push_str(&format!(
            "{},{},{},{:.1},{},{},{},{:.1}\n",
            o.track,
            o.class,
            o.laps,
            o.distance,
            o.best_lap.map(|b| format!("{b:.3}")).unwrap_or_default(),
            o.deslots,
            o.collisions,
            o.top_speed
        ));
    }
    match std::fs::write(&out, csv) {
        Ok(()) => println!("wrote {out}"),
        Err(e) => eprintln!("cannot write {out}: {e}"),
    }

    // ---- summary --------------------------------------------------------------
    let failing: Vec<&Outcome> = outcomes.iter().filter(|o| o.deslots > 0).collect();
    let stalled: Vec<&Outcome> = outcomes.iter().filter(|o| o.distance < 40.0).collect();
    let total = outcomes.len();

    println!("\n{:<28} {:>14} {:>10} {:>7} {:>6}", "track", "class", "distance", "laps", "off");
    for o in outcomes.iter().take(12) {
        println!(
            "{:<28} {:>14} {:>9.0}m {:>7} {:>6}",
            o.track, o.class, o.distance, o.laps, o.deslots
        );
    }
    if total > 12 {
        println!("... {} more in the CSV", total - 12);
    }

    println!("\n{} / {} combinations clean", total - failing.len(), total);
    if !failing.is_empty() {
        println!("deslots:");
        for o in &failing {
            println!(
                "  {:<26} {:<13} {} off, {:.0} m, best {:?}",
                o.track, o.class, o.deslots, o.distance, o.best_lap
            );
        }
    }
    if !stalled.is_empty() {
        println!("did not move (<40 m):");
        for o in &stalled {
            println!("  {:<26} {:<13} {:.0} m", o.track, o.class, o.distance);
        }
    }

    // Non-zero exit when something is wrong, so CI or a wrapper script can see it.
    if failing.is_empty() && stalled.is_empty() {
        std::process::exit(0);
    }
    std::process::exit(1);
}

fn simulate(combo: &Combo, frames: u32) -> Outcome {
    let track = TrackSpline::from_preset(combo.track);
    let mut app = App::new();
    app.add_plugins(bevy::time::TimePlugin)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .insert_resource(track.clone())
        .insert_resource(RaceConfig {
            track_preset: combo.track,
            ai_difficulty: 1.0,
            ..Default::default()
        })
        .add_systems(
            Update,
            (
                ai_lookahead_system,
                slot_physics_system,
                deslot_recovery_system,
            )
                .chain(),
        );

    let personalities = [
        (1u8, "Aggressive", 0usize, AiPersonality::Aggressive),
        (2, "Conservative", 1, AiPersonality::Conservative),
        (3, "Adaptive", 0, AiPersonality::Adaptive),
        (4, "Aggressive 2", 1, AiPersonality::Aggressive),
    ];

    let mut cars = Vec::new();
    for (id, name, lane, personality) in personalities {
        let e = app
            .world_mut()
            .spawn((
                Transform::default(),
                SlotCar {
                    id,
                    name: name.to_string(),
                    color: Color::WHITE,
                    car_class: combo.class,
                    tire_compound: TireCompound::SlotItF22Medium,
                    is_player: false,
                    lane,
                    target_lane: lane,
                    pending_lane_switch: None,
                    lane_offset: track.lane_offsets[lane],
                    lane_switch_cooldown: 0.0,
                    slip_angle_deg: 0.0,
                    collision_cooldown: 0.0,
                    collision_count: 0,
                },
                combo.class.physics_preset(),
                DistanceOnTrack::new(0.0),
                DeslotedState::default(),
                AiDriver::new(personality),
            ))
            .id();
        cars.push(e);
    }

    for _ in 0..=frames {
        app.update();
    }

    let world = app.world_mut();
    let mut best_lap: Option<f32> = None;
    let mut best_distance = 0.0_f32;
    let mut laps = 0;
    let mut deslots = 0;
    let mut collisions = 0;
    let mut top_speed = 0.0_f32;

    for e in cars {
        if let Some(d) = world.get::<DistanceOnTrack>(e) {
            best_distance = best_distance.max(d.total_distance);
            laps = laps.max(d.lap);
            if let Some(b) = d.best_lap_time {
                best_lap = Some(best_lap.map_or(b, |cur| cur.min(b)));
            }
        }
        if let Some(ds) = world.get::<DeslotedState>(e) {
            deslots += ds.deslot_count;
        }
        if let Some(car) = world.get::<SlotCar>(e) {
            collisions += car.collision_count;
        }
        if let Some(p) = world.get::<CarPhysics>(e) {
            top_speed = top_speed.max(p.max_speed_achieved);
        }
    }

    Outcome {
        track: combo.track.display_name(),
        class: combo.class.label(),
        laps,
        distance: best_distance,
        best_lap,
        deslots,
        collisions,
        top_speed,
    }
}
