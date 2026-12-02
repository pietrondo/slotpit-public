//! Short synthesised sound effects: tyre squeal, contact thud, start beeps.
//!
//! They are generated at startup like the music, so the exe stays self-contained and
//! there is no folder of WAVs to keep in sync. Everything is tonal on purpose: noise
//! sources are what made the soundtrack read as hiss.

use bevy::audio::{AudioPlayer, PlaybackMode, PlaybackSettings, Volume};
use bevy::prelude::*;

use crate::car::{CarPhysics, DeslotedState, DistanceOnTrack, PlayerCar, SlotCar};
use crate::{GameState, RaceConfig, RaceStartCountdown};

const SR: f32 = 48_000.0;

#[derive(Resource)]
pub struct SfxAssets {
    pub squeal: Handle<AudioSource>,
    pub thud: Handle<AudioSource>,
    pub beep: Handle<AudioSource>,
    pub go: Handle<AudioSource>,
    pub whoosh: Handle<AudioSource>,
    pub chime: Handle<AudioSource>,
}

/// True when sound must stay off: `--no-audio` explicitly, and every automatic mode
/// (`--shot=...`) so working on the game does not play music at the machine.
pub fn audio_disabled() -> bool {
    std::env::args().any(|a| a == "--no-audio" || a.starts_with("--shot"))
}

fn encode(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes()); // mono
    out.extend_from_slice(&(SR as u32).to_le_bytes());
    out.extend_from_slice(&((SR as u32) * 2).to_le_bytes());
    out.extend_from_slice(&2_u16.to_le_bytes());
    out.extend_from_slice(&16_u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// A tone with an exponential decay; `bend` slides the pitch over the sound.
fn tone(freq: f32, dur: f32, bend: f32, decay: f32, amp: f32) -> Vec<u8> {
    let n = (dur * SR) as usize;
    let mut phase = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SR;
        let p = t / dur;
        let f = freq + bend * p;
        phase += f / SR;
        let env = (-decay * p).exp() * (t / 0.004).min(1.0);
        let s = (phase * std::f32::consts::TAU).sin()
            + 0.35 * (phase * 2.0 * std::f32::consts::TAU).sin();
        out.push(s * 0.6 * env * amp);
    }
    encode(&out)
}

/// Tyre scrub: a wavering tone, close to a real squeal, with no noise at all.
fn squeal() -> Vec<u8> {
    let dur = 0.55_f32;
    let n = (dur * SR) as usize;
    let mut phase = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SR;
        let p = t / dur;
        let wobble = 1.0 + 0.06 * (t * 7.5 * std::f32::consts::TAU).sin();
        phase += (820.0 * wobble) / SR;
        let env = (t / 0.02).min(1.0) * (1.0 - p).powf(1.4);
        let s = (phase * std::f32::consts::TAU).sin()
            + 0.40 * (phase * 1.5 * std::f32::consts::TAU).sin()
            + 0.18 * (phase * 2.02 * std::f32::consts::TAU).sin();
        out.push(s * 0.42 * env);
    }
    encode(&out)
}

pub fn setup_sfx(
    mut commands: Commands,
    audio: Option<ResMut<Assets<AudioSource>>>,
) {
    // Optional, not required: with AudioPlugin disabled there is no asset collection and
    // a required parameter would panic before this body ever ran.
    let Some(mut audio) = audio else {
        return;
    };
    if audio_disabled() {
        return;
    }
    commands.insert_resource(SfxAssets {
        squeal: audio.add(AudioSource { bytes: squeal().into() }),
        thud: audio.add(AudioSource {
            bytes: tone(90.0, 0.28, -50.0, 9.0, 0.9).into(),
        }),
        beep: audio.add(AudioSource {
            bytes: tone(880.0, 0.14, 0.0, 3.0, 0.5).into(),
        }),
        go: audio.add(AudioSource {
            bytes: tone(1320.0, 0.35, 40.0, 3.5, 0.6).into(),
        }),
        // Lane change: a short air sweep, like the flipper moving the guide flag.
        whoosh: audio.add(AudioSource {
            bytes: tone(320.0, 0.16, 420.0, 7.0, 0.30).into(),
        }),
        // Lap chime: a clean bell over the engine.
        chime: audio.add(AudioSource {
            bytes: tone(1046.5, 0.24, 0.0, 5.0, 0.45).into(),
        }),
    });
}

fn play(commands: &mut Commands, handle: &Handle<AudioSource>, volume: f32) {
    if volume <= 0.01 {
        return;
    }
    commands.spawn((
        AudioPlayer::new(handle.clone()),
        PlaybackSettings {
            mode: PlaybackMode::Despawn,
            volume: Volume::Linear(volume.clamp(0.0, 1.0)),
            ..default()
        },
        DespawnOnExit(GameState::Racing),
    ));
}

/// Start gantry: one beep per light, a higher tone when the lights go out.
pub fn countdown_sfx_system(
    mut commands: Commands,
    assets: Option<Res<SfxAssets>>,
    countdown: Res<RaceStartCountdown>,
    config: Res<RaceConfig>,
    mut last: Local<i32>,
) {
    let Some(assets) = assets else { return };
    let step = countdown.remaining.ceil() as i32;
    if step < *last {
        if step > 0 {
            play(&mut commands, &assets.beep, 0.5 * config.sfx_volume);
        } else if *last > 0 {
            play(&mut commands, &assets.go, 0.8 * config.sfx_volume);
        }
    }
    *last = step;
}

/// Tyre scrub while the guide flag is being pushed, contact thuds on collisions.
pub fn car_sfx_system(
    mut commands: Commands,
    time: Res<Time>,
    assets: Option<Res<SfxAssets>>,
    config: Res<RaceConfig>,
    mut cooldown: Local<f32>,
    mut last_collisions: Local<u32>,
    mut last_deslots: Local<u32>,
    mut last_lane: Local<usize>,
    mut last_lap: Local<u32>,
    player: Query<(&SlotCar, &CarPhysics, &DistanceOnTrack, &DeslotedState), With<PlayerCar>>,
) {
    let Some(assets) = assets else { return };
    *cooldown = (*cooldown - time.delta_secs()).max(0.0);

    let Ok((car, phys, dist, deslot)) = player.single() else {
        return;
    };

    // Scrub: enough slip and enough speed to be audible over the music.
    let slipping = car.slip_angle_deg.abs() > 9.0 || phys.risk_ratio > 0.92;
    if slipping && phys.speed > 7.0 && *cooldown <= 0.0 {
        let intensity = (car.slip_angle_deg.abs() / 30.0).clamp(0.25, 1.0);
        play(
            &mut commands,
            &assets.squeal,
            0.55 * intensity * config.sfx_volume,
        );
        *cooldown = 0.42;
    }

    if car.collision_count > *last_collisions {
        play(&mut commands, &assets.thud, 0.75 * config.sfx_volume);
    }
    *last_collisions = car.collision_count;

    if deslot.deslot_count > *last_deslots {
        play(&mut commands, &assets.thud, 0.9 * config.sfx_volume);
    }
    *last_deslots = deslot.deslot_count;

    if car.lane != *last_lane {
        play(&mut commands, &assets.whoosh, 0.55 * config.sfx_volume);
        *last_lane = car.lane;
    }
    if dist.lap > *last_lap {
        play(&mut commands, &assets.chime, 0.65 * config.sfx_volume);
        *last_lap = dist.lap;
    }
}
