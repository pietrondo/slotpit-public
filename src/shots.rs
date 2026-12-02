//! Headless-ish screenshot mode for reviewing car models:
//! `slotpit.exe --shot=<class-index>` opens the studio, saves `dist/shots/<class>.png`
//! and exits. No effect in normal play.

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use crate::car::CarClass;
use crate::{GameState, RaceConfig};

#[derive(Resource)]
pub struct ShotMode {
    pub class: CarClass,
    pub frames: u32,
    pub saved: bool,
    /// `--shot=menu` photographs the title screen instead of the studio.
    pub menu: bool,
    /// `--shot=race` photographs a live race.
    pub race: bool,
    /// Frame at which the PNG is taken; a race needs longer to build and move.
    pub save_at: u32,
}

/// Reads `--shot=N` at startup and jumps straight into the studio.
pub fn parse_shot_mode(
    mut commands: Commands,
    mut config: ResMut<RaceConfig>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let Some(arg) = std::env::args().find(|a| a.starts_with("--shot=")) else {
        return;
    };
    let value = arg.trim_start_matches("--shot=");
    if value == "rescue" {
        commands.insert_resource(ShotMode {
            class: config.player_car_class,
            frames: 0,
            saved: false,
            menu: false,
            race: true,
            save_at: 420,
        });
        next_state.set(GameState::Racing);
        return;
    }
    if value == "menu" || value == "race" {
        commands.insert_resource(ShotMode {
            class: config.player_car_class,
            frames: 0,
            saved: false,
            menu: value == "menu",
            race: value == "race",
            save_at: if value == "race" { 260 } else { 90 },
        });
        next_state.set(if value == "race" {
            GameState::Racing
        } else {
            GameState::SetupMenu
        });
        return;
    }
    let index: usize = value.parse().unwrap_or(0);
    let class = CarClass::ALL.get(index).copied().unwrap_or_default();
    config.player_car_class = class;
    commands.insert_resource(ShotMode {
        class,
        frames: 0,
        saved: false,
        menu: false,
        race: false,
        save_at: 90,
    });
    next_state.set(GameState::Garage);
}

/// Waits for the studio to settle, saves one PNG, then exits.
pub fn shot_system(
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
    shot: Option<ResMut<ShotMode>>,
) {
    let Some(mut shot) = shot else {
        return;
    };
    shot.frames += 1;
    if shot.frames == shot.save_at && !shot.saved {
        shot.saved = true;
        let name = if shot.race {
            "dist/shots/race.png".to_string()
        } else if shot.menu {
            "dist/shots/menu.png".to_string()
        } else {
            format!(
                "dist/shots/{}.png",
                shot.class.label().replace(' ', "_").to_lowercase()
            )
        };
        if let Some(dir) = std::path::Path::new(&name).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(name));
    }
    if shot.frames > shot.save_at + 25 {
        exit.write(AppExit::Success);
    }
}
