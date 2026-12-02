//! `--music-out=<file>`: renders one track, writes it and returns true so `main` exits.

use super::{clock_seed, generate_synthwave_seeded};

/// Optional: `--music-seconds=<n>` (default 240) and `--music-seed=<u64>`; without a
/// seed the clock supplies one, so every run is a different track.
pub fn export_from_args() -> bool {
    let mut out: Option<String> = None;
    let mut seconds: f32 = 240.0;
    let mut seed: Option<u64> = None;

    for arg in std::env::args().skip(1) {
        if let Some(v) = arg.strip_prefix("--music-out=") {
            out = Some(v.trim_matches('"').to_string());
        } else if let Some(v) = arg.strip_prefix("--music-seconds=") {
            if let Ok(n) = v.parse() {
                seconds = n;
            }
        } else if let Some(v) = arg.strip_prefix("--music-seed=") {
            seed = v.parse().ok();
        }
    }

    let Some(path) = out else {
        return false;
    };
    let used_seed = seed.unwrap_or_else(clock_seed);
    let start = std::time::Instant::now();
    let bytes = generate_synthwave_seeded(seconds, used_seed);

    if let Some(dir) = std::path::Path::new(&path).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match std::fs::write(&path, &bytes) {
        Ok(()) => println!(
            "wrote {path} ({:.1} s, {:.1} MB, seed {used_seed}, {:?})",
            seconds,
            bytes.len() as f32 / 1_048_576.0,
            start.elapsed()
        ),
        Err(e) => eprintln!("cannot write {path}: {e}"),
    }
    true
}
