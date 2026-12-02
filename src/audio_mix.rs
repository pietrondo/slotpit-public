//! Soundtrack wiring: render the loop off the main thread, then start it when it exists.
//! Each circuit has its own mood, so changing track swaps the loop once the new one is ready.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};

use bevy::audio::{AudioSinkPlayback, PlaybackMode, Volume};
use bevy::prelude::*;

use crate::{music, sfx, RaceConfig};

/// Marks the entity that plays the soundtrack, so a mood change can replace only it.
#[derive(Component)]
pub(crate) struct MusicPlayer;

/// The synthwave render takes seconds; a worker thread keeps the first frame alive.
#[derive(Resource, Default)]
pub(crate) struct MusicState {
    playing: Option<music::Mood>,
    pending: Option<music::Mood>,
    rx: Option<Arc<Mutex<Receiver<Vec<u8>>>>>,
}

fn spawn_render(state: &mut MusicState, mood: music::Mood) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(music::generate_synthwave_mood(160.0, mood));
    });
    state.pending = Some(mood);
    state.rx = Some(Arc::new(Mutex::new(rx)));
}

pub(crate) fn setup_music(
    mut commands: Commands,
    audio: Option<Res<Assets<AudioSource>>>,
    config: Res<RaceConfig>,
) {
    // `--shot` and `--no-audio` disable AudioPlugin, so the asset collection is absent.
    if audio.is_none() || sfx::audio_disabled() {
        return;
    }
    let mut state = MusicState::default();
    spawn_render(&mut state, music::Mood::for_track(config.track_preset));
    commands.insert_resource(state);
}

/// Polls the worker once per frame, swaps the loop, and re-renders when the circuit changes.
pub(crate) fn start_music_system(
    mut commands: Commands,
    state: Option<ResMut<MusicState>>,
    mut audio: Option<ResMut<Assets<AudioSource>>>,
    config: Res<RaceConfig>,
    players: Query<Entity, With<MusicPlayer>>,
) {
    // `--shot` and `--no-audio` never insert the state: nothing to do.
    let Some(mut state) = state else {
        return;
    };
    // Nothing in flight: start the mood this circuit asks for.
    if state.rx.is_none() {
        let wanted = music::Mood::for_track(config.track_preset);
        if state.playing == Some(wanted) {
            return;
        }
        spawn_render(&mut state, wanted);
    }
    let received = {
        let Some(receiver) = state.rx.as_ref() else {
            return;
        };
        let Ok(receiver) = receiver.lock() else {
            state.rx = None;
            state.pending = None;
            return;
        };
        match receiver.try_recv() {
            Ok(bytes) => Ok(bytes),
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(()),
        }
    };
    state.rx = None;
    let Ok(bytes) = received else {
        state.pending = None;
        return;
    };

    // The old loop keeps playing until the new bytes exist, so there is no silence gap.
    let Some(audio) = audio.as_mut() else {
        state.pending = None;
        return;
    };
    for entity in &players {
        commands.entity(entity).despawn();
    }
    commands.spawn((
        MusicPlayer,
        AudioPlayer::new(audio.add(AudioSource { bytes: bytes.into() })),
        PlaybackSettings {
            mode: PlaybackMode::Loop,
            volume: Volume::Linear(config.music_volume),
            ..default()
        },
    ));
    state.playing = state.pending.take();
}

/// Follows the volume slider in the studio.
pub(crate) fn music_volume_system(config: Res<RaceConfig>, mut sinks: Query<&mut AudioSink>) {
    for mut sink in &mut sinks {
        sink.set_volume(Volume::Linear(config.music_volume.clamp(0.0, 1.0)));
    }
}

/// M toggles the soundtrack without touching the race sounds.
pub(crate) fn music_toggle_system(keys: Res<ButtonInput<KeyCode>>, mut sinks: Query<&mut AudioSink>) {
    if keys.just_pressed(KeyCode::KeyM) {
        for mut sink in &mut sinks {
            sink.toggle_mute();
        }
    }
}
