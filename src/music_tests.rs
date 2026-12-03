//! Soundtrack tests, kept out of `music.rs` so the generator stays under the size cap.

use super::*;

#[test]
fn generated_wav_is_bounded_and_written_for_analysis() {
    let t0 = std::time::Instant::now();
    let bytes = generate_synthwave(3.0);
    println!("3 s of synthwave in {:?}", t0.elapsed());
    assert!(bytes.len() > 44 + 48_000);
    let path = std::env::temp_dir().join("slotpit_synthwave_test.wav");
    std::fs::write(&path, &bytes).unwrap();
    // Peak must leave headroom in 16-bit PCM.
    let peak = bytes[44..]
        .windows(2)
        .step_by(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
        .max()
        .unwrap();
    assert!(peak < 32_000, "peak too hot: {peak}");
}

#[test]
fn same_seed_gives_the_same_bytes() {
    let a = generate_synthwave_seeded(1.5, 42);
    let b = generate_synthwave_seeded(1.5, 42);
    assert_eq!(a, b);
}

#[test]
fn different_seeds_give_different_tracks() {
    let a = generate_synthwave_seeded(1.5, 1);
    let b = generate_synthwave_seeded(1.5, 2);
    assert_ne!(a, b);
}

#[test]
fn every_mood_renders_its_own_arrangement() {
    let night = generate_synthwave_with_mood(1.5, 7, Mood::NightDrive);
    let outrun = generate_synthwave_with_mood(1.5, 7, Mood::Outrun);
    let chill = generate_synthwave_with_mood(1.5, 7, Mood::Chill);
    assert_ne!(night, outrun);
    assert_ne!(night, chill);
    assert_ne!(outrun, chill);
    // The default entry point keeps rendering the original night drive.
    assert_eq!(night, generate_synthwave_seeded(1.5, 7));
}

#[test]
fn every_circuit_picks_a_mood_deterministically() {
    for preset in crate::track::TrackPreset::ALL {
        assert_eq!(Mood::for_track(preset), Mood::for_track(preset));
    }
    assert_eq!(
        Mood::for_track(crate::track::TrackPreset::FigureEightOverpass),
        Mood::NightDrive
    );
}
