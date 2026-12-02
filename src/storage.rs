//! Per-user paths, the campaign progress file, atomic writes and the saved car setup.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use bevy::prelude::*;

use crate::car::{BodyKit, CarClass, MotorPreset, RimStyle, TireCompound};
use crate::{RaceConfig, TournamentDriverEntry, TournamentState, UiLanguage};

/// Per-user data folder. Windows uses `LOCALAPPDATA`; Linux/macOS follow the XDG
/// convention instead of dropping saves in whatever directory the game was started from.
pub fn app_data_dir() -> PathBuf {
    pick_data_dir(
        std::env::var_os("LOCALAPPDATA").as_deref(),
        std::env::var_os("XDG_DATA_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

fn pick_data_dir(local: Option<&OsStr>, xdg: Option<&OsStr>, home: Option<&OsStr>) -> PathBuf {
    if let Some(dir) = local {
        return PathBuf::from(dir).join("SlotPit");
    }
    if let Some(dir) = xdg {
        return PathBuf::from(dir).join("SlotPit");
    }
    if let Some(dir) = home {
        return PathBuf::from(dir).join(".local").join("share").join("SlotPit");
    }
    PathBuf::from(".")
}

pub(crate) fn telemetry_log_path() -> PathBuf {
    let dir = app_data_dir();
    let _ = std::fs::create_dir_all(&dir);
    dir.join("race_telemetry.log")
}

fn progress_file_path() -> PathBuf {
    app_data_dir().join("progress.txt")
}

fn setup_file_path() -> PathBuf {
    app_data_dir().join("setup.txt")
}

/// Writes through a temporary file, then renames: a crash never leaves a truncated save.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) {
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, bytes).is_ok() && std::fs::rename(&tmp, path).is_ok() {
        return;
    }
    let _ = std::fs::remove_file(&tmp);
    warn!("cannot write {}", path.display());
}

/// Loads `current_stage` and `unlocked_stage` saved by `save_campaign_progress`.
pub fn load_campaign_progress() -> Option<(usize, usize)> {
    let text = std::fs::read_to_string(progress_file_path()).ok()?;
    let mut parts = text.split_whitespace();
    let current = parts.next()?.parse::<usize>().ok()?;
    let unlocked = parts.next()?.parse::<usize>().ok()?;
    Some((current, unlocked))
}

/// Persists career progress so it survives a restart. Failures are silent:
/// losing a save is bad, crashing the game over it is worse.
#[cfg(not(test))]
pub fn save_campaign_progress(current_stage: usize, unlocked_stage: usize) {
    let dir = app_data_dir();
    let _ = std::fs::create_dir_all(&dir);
    write_atomic(
        &progress_file_path(),
        format!("{current_stage} {unlocked_stage}\n").as_bytes(),
    );
}

/// Test builds must never overwrite the real player's progress file.
#[cfg(test)]
pub fn save_campaign_progress(_current_stage: usize, _unlocked_stage: usize) {}

/// Loads the saved car setup at startup; missing or corrupt values keep the defaults.
pub fn load_setup_system(mut config: ResMut<RaceConfig>) {
    apply_setup_from(&setup_file_path(), &mut config);
}

/// Saves the car setup when the player leaves the menu or the studio.
pub fn save_setup_system(config: Res<RaceConfig>, shot: Option<Res<crate::shots::ShotMode>>) {
    if shot.is_some() {
        return;
    }
    save_setup_to(&setup_file_path(), &config);
}

/// Quitting from the menu never fires a state exit, so catch the exit request too.
pub fn save_setup_on_exit_system(
    mut exits: MessageReader<AppExit>,
    config: Res<RaceConfig>,
    shot: Option<Res<crate::shots::ShotMode>>,
) {
    if shot.is_none() && exits.read().next().is_some() {
        save_setup_to(&setup_file_path(), &config);
    }
}

fn save_setup_to(path: &Path, config: &RaceConfig) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let list = |values: &[f32]| {
        values
            .iter()
            .map(|v| format!("{v:.4}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let color = |c: [u8; 3]| format!("{},{},{}", c[0], c[1], c[2]);
    let text = format!(
        "# SlotPit setup v1\nlanguage={}\ncar={}\nbody={}\nmotor={}\ntyre={}\nrim={}\n\
         ballast={:.2}\ngear={:.4}\nmagnet={:.4}\nmusic={:.4}\nsfx={:.4}\n\
         livery_body={}\nlivery_accent={}\nlivery_rim={}\nwing={}\nfront={}\n",
        u8::from(config.language == UiLanguage::English),
        config.player_car_class.index(),
        index_of(&BodyKit::ALL, config.custom_body),
        index_of(&MotorPreset::ALL, config.motor),
        index_of(&TireCompound::ALL, config.player_tire_compound),
        index_of(&RimStyle::ALL, config.rim_style),
        config.ballast_g,
        config.gear_ratio,
        config.magnet_strength,
        config.music_volume,
        config.sfx_volume,
        color(config.livery.body),
        color(config.livery.accent),
        color(config.livery.rim),
        list(&config.wing_flap),
        list(&config.front_flap),
    );
    write_atomic(path, text.as_bytes());
}

fn index_of<T: PartialEq>(all: &[T], value: T) -> usize {
    all.iter().position(|v| *v == value).unwrap_or(0)
}

fn apply_setup_from(path: &Path, config: &mut RaceConfig) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "language" => {
                if let Ok(v) = value.trim().parse::<u8>() {
                    config.language = if v == 1 {
                        UiLanguage::English
                    } else {
                        UiLanguage::Italian
                    };
                }
            }
            "car" => {
                if let Some(class) = parse_index(value).and_then(|i| CarClass::ALL.get(i)) {
                    config.player_car_class = *class;
                }
            }
            "body" => {
                if let Some(kit) = parse_index(value).and_then(|i| BodyKit::ALL.get(i)) {
                    config.custom_body = *kit;
                }
            }
            "motor" => {
                if let Some(m) = parse_index(value).and_then(|i| MotorPreset::ALL.get(i)) {
                    config.motor = *m;
                }
            }
            "tyre" => {
                if let Some(t) = parse_index(value).and_then(|i| TireCompound::ALL.get(i)) {
                    config.player_tire_compound = *t;
                }
            }
            "rim" => {
                if let Some(r) = parse_index(value).and_then(|i| RimStyle::ALL.get(i)) {
                    config.rim_style = *r;
                }
            }
            "ballast" => config.ballast_g = parse_unit(value, 0.0, 30.0).unwrap_or(0.0),
            "gear" => config.gear_ratio = parse_unit(value, 0.8, 1.2).unwrap_or(1.0),
            "magnet" => config.magnet_strength = parse_unit(value, 0.0, 1.0).unwrap_or(0.5),
            "music" => config.music_volume = parse_unit(value, 0.0, 1.0).unwrap_or(0.5),
            "sfx" => config.sfx_volume = parse_unit(value, 0.0, 1.0).unwrap_or(0.7),
            "livery_body" => config.livery.body = parse_color(value).unwrap_or(config.livery.body),
            "livery_accent" => {
                config.livery.accent = parse_color(value).unwrap_or(config.livery.accent)
            }
            "livery_rim" => config.livery.rim = parse_color(value).unwrap_or(config.livery.rim),
            "wing" => parse_list(value, &mut config.wing_flap, 0.0, 1.0),
            "front" => parse_list(value, &mut config.front_flap, 0.0, 1.0),
            _ => {}
        }
    }
}

fn parse_index(value: &str) -> Option<usize> {
    value.trim().parse().ok()
}

fn parse_unit(value: &str, min: f32, max: f32) -> Option<f32> {
    value.trim().parse::<f32>().ok().map(|v| v.clamp(min, max))
}

fn parse_color(value: &str) -> Option<[u8; 3]> {
    let mut out = [0_u8; 3];
    let parts: Vec<_> = value.split(',').map(|p| p.trim().parse::<u8>()).collect();
    if parts.len() != 3 {
        return None;
    }
    for (slot, part) in out.iter_mut().zip(parts) {
        *slot = part.ok()?;
    }
    Some(out)
}

fn parse_list(value: &str, out: &mut [f32], min: f32, max: f32) {
    let parts: Vec<_> = value.split(',').map(|p| p.trim().parse::<f32>()).collect();
    if parts.len() != out.len() {
        return;
    }
    for (slot, part) in out.iter_mut().zip(parts) {
        if let Ok(v) = part {
            *slot = v.clamp(min, max);
        }
    }
}

fn tournament_file_path() -> PathBuf {
    app_data_dir().join("tournament.txt")
}

/// Loads the Grand Prix championship saved after its last completed round.
pub fn load_tournament_system(mut tournament: ResMut<TournamentState>) {
    load_tournament_from(&tournament_file_path(), &mut tournament);
}

pub(crate) fn save_tournament_now(tournament: &TournamentState) {
    save_tournament_to(&tournament_file_path(), tournament);
}

fn clean(text: &str) -> String {
    text.replace('\n', " ").replace('|', "/")
}

fn save_tournament_to(path: &Path, tournament: &TournamentState) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut text = format!(
        "# SlotPit tournament v1\nactive={}\nround={}\ncompleted={}\n",
        u8::from(tournament.active),
        tournament.current_round,
        u8::from(tournament.completed),
    );
    for entry in &tournament.standings {
        text.push_str(&format!(
            "driver={}|{}|{}|{}|{}|{}|{}\n",
            entry.id,
            clean(&entry.name),
            clean(entry.car_class),
            entry.total_points,
            entry.last_round_points,
            clean(&entry.last_bonus_note),
            entry.clean_rounds,
        ));
    }
    write_atomic(path, text.as_bytes());
}

fn load_tournament_from(path: &Path, tournament: &mut TournamentState) {
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let mut loaded = TournamentState::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key.trim() {
            "active" => loaded.active = value.trim() == "1",
            "round" => loaded.current_round = parse_index(value).unwrap_or(0),
            "completed" => loaded.completed = value.trim() == "1",
            "driver" => {
                let fields: Vec<&str> = value.split('|').collect();
                if fields.len() != 7 {
                    continue;
                }
                let (Ok(id), Ok(total), Ok(last), Ok(clean_rounds)) = (
                    fields[0].parse::<u8>(),
                    fields[3].parse::<u32>(),
                    fields[4].parse::<u32>(),
                    fields[6].parse::<u32>(),
                ) else {
                    continue;
                };
                let class = CarClass::ALL
                    .iter()
                    .map(|c| c.label())
                    .find(|label| *label == fields[2])
                    .unwrap_or_else(|| CarClass::Gt3Pro.label());
                loaded.standings.push(TournamentDriverEntry {
                    id,
                    name: fields[1].to_string(),
                    car_class: class,
                    total_points: total,
                    last_round_points: last,
                    last_bonus_note: fields[5].to_string(),
                    clean_rounds,
                });
            }
            _ => {}
        }
    }
    loaded.current_round = loaded
        .current_round
        .min(crate::track::TrackPreset::GP_TRACKS.len().saturating_sub(1));
    *tournament = loaded;
}

#[cfg(test)]
mod tests {
    #![allow(clippy::field_reassign_with_default)]
    use super::*;

    #[test]
    fn data_dir_prefers_local_appdata_then_xdg_then_home() {
        assert_eq!(
            pick_data_dir(Some(OsStr::new("C:/Users/x/AppData/Local")), None, None),
            PathBuf::from("C:/Users/x/AppData/Local/SlotPit")
        );
        assert_eq!(
            pick_data_dir(None, Some(OsStr::new("/home/x/.local/share")), Some(OsStr::new("/home/x"))),
            PathBuf::from("/home/x/.local/share/SlotPit")
        );
        assert_eq!(
            pick_data_dir(None, None, Some(OsStr::new("/home/x"))),
            PathBuf::from("/home/x/.local/share/SlotPit")
        );
        assert_eq!(
            pick_data_dir(None, None, None),
            PathBuf::from(".")
        );
    }

    #[test]
    fn setup_round_trips_and_ignores_corrupt_values() {
        let path = std::env::temp_dir().join("slotpit_setup_roundtrip.txt");
        let mut source = RaceConfig::default();
        source.language = UiLanguage::English;
        source.player_car_class = CarClass::Custom;
        source.custom_body = BodyKit::Prototype;
        source.motor = MotorPreset::Screamer;
        source.ballast_g = 12.0;
        source.livery.body = [1, 2, 3];
        source.wing_flap[CarClass::Custom.index()] = 0.87;
        save_setup_to(&path, &source);

        let mut loaded = RaceConfig::default();
        apply_setup_from(&path, &mut loaded);
        assert_eq!(loaded.language, UiLanguage::English);
        assert_eq!(loaded.player_car_class, CarClass::Custom);
        assert_eq!(loaded.custom_body, BodyKit::Prototype);
        assert_eq!(loaded.motor, MotorPreset::Screamer);
        assert!((loaded.ballast_g - 12.0).abs() < 1e-3);
        assert_eq!(loaded.livery.body, [1, 2, 3]);
        assert!((loaded.wing_flap[CarClass::Custom.index()] - 0.87).abs() < 1e-3);

        // Out-of-range values are clamped, unknown keys are ignored.
        let mut broken = RaceConfig::default();
        std::fs::write(&path, "ballast=999\nwing=1,2,3\ncar=999\nmusic=nope\n").unwrap();
        apply_setup_from(&path, &mut broken);
        assert!((broken.ballast_g - 30.0).abs() < 1e-3);
        assert_eq!(broken.player_car_class, RaceConfig::default().player_car_class);

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn tournament_round_trips() {
        let path = std::env::temp_dir().join("slotpit_tournament_roundtrip.txt");
        let mut saved = TournamentState { active: true, current_round: 2, ..TournamentState::default() };
        saved.standings.push(TournamentDriverEntry {
            id: 7,
            name: "Pietro".to_string(),
            car_class: CarClass::Custom.label(),
            total_points: 25,
            last_round_points: 18,
            last_bonus_note: "+2 FL".to_string(),
            clean_rounds: 1,
        });
        save_tournament_to(&path, &saved);

        let mut loaded = TournamentState::default();
        load_tournament_from(&path, &mut loaded);
        assert!(loaded.active);
        assert_eq!(loaded.current_round, 2);
        assert!(!loaded.completed);
        assert_eq!(loaded.standings.len(), 1);
        assert_eq!(loaded.standings[0].name, "Pietro");
        assert_eq!(loaded.standings[0].car_class, CarClass::Custom.label());
        assert_eq!(loaded.standings[0].total_points, 25);
        assert_eq!(loaded.standings[0].clean_rounds, 1);

        let _ = std::fs::remove_file(&path);
    }
}
