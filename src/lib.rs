pub mod ai;
pub mod assembly;
pub mod audio_mix;
pub mod camera;
mod cli;
pub mod race_flow;
pub mod world;
pub mod telemetry;
pub mod car;
pub mod car_finish;
pub mod clowns;
pub mod garage;
pub mod input_settings;
#[cfg(feature = "devtools")]
pub mod harness;
pub mod music;
pub mod rescue;
pub mod scenery;
pub mod scenery_life;
pub mod physics;
pub mod shots;
pub mod showroom;
pub mod storage;
pub mod surface;
pub mod sfx;
pub mod specs;
pub mod trails;
pub mod video;
pub mod track;
pub mod track_arena;
pub mod track_gantry;
pub mod track_scenery;
pub mod track_ufo;
pub mod ui;

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::Mutex;
use std::time::Instant;

use bevy::prelude::*;
use bevy_egui::{EguiPlugin, EguiPrimaryContextPass};

use crate::car::{BodyKit, CarClass, Livery, MotorPreset, RimStyle, TireCompound};
use crate::storage::{app_data_dir, load_campaign_progress, save_campaign_progress, telemetry_log_path};
use crate::track::{TrackPreset, TrackSpline};

/// High-level application state separating configuration from live racing.
#[derive(States, Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub enum GameState {
    #[default]
    SetupMenu,
    Garage,
    Racing,
    RoundTransition,
}

/// Which page of the setup menu is showing.
#[derive(Resource, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MenuPage {
    #[default]
    Title,
    Mode,
    Car,
    Track,
    Setup,
    Options,
}

/// Active camera framing mode during a race.
#[derive(Resource, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CameraMode {
    #[default]
    Chase,
    Helicopter,
    Cockpit,
    TrackOverview,
}

impl CameraMode {
    pub fn next(self) -> Self {
        match self {
            CameraMode::Chase => CameraMode::Helicopter,
            CameraMode::Helicopter => CameraMode::Cockpit,
            CameraMode::Cockpit => CameraMode::TrackOverview,
            CameraMode::TrackOverview => CameraMode::Chase,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CameraMode::Chase => "Chase",
            CameraMode::Helicopter => "Helicopter",
            CameraMode::Cockpit => "Cockpit",
            CameraMode::TrackOverview => "Overview",
        }
    }
}

/// Display language for menus, telemetry labels, and campaign briefings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiLanguage {
    #[default]
    Italian,
    English,
}

impl UiLanguage {
    pub fn pick(self, it: &'static str, en: &'static str) -> &'static str {
        match self {
            UiLanguage::Italian => it,
            UiLanguage::English => en,
        }
    }
}

/// Top-level race progression mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GameMode {
    #[default]
    CareerCampaign,
    GrandPrixTournament,
    SingleRace,
}

/// User-selected race parameters, driver profile, garage setup, and debug toggles.
#[derive(Resource, Clone, Debug)]
pub struct RaceConfig {
    pub language: UiLanguage,
    pub player_name: String,
    pub game_mode: GameMode,
    pub player_car_class: CarClass,
    /// Body block the assembled car is built from.
    pub custom_body: BodyKit,
    pub player_tire_compound: TireCompound,
    /// Rear-wing flap position per car class (0 = low drag, 1 = max downforce).
    pub wing_flap: [f32; CarClass::COUNT],
    /// Front-wing flap per car class (0 = low drag, 1 = max front grip).
    pub front_flap: [f32; CarClass::COUNT],
    /// Player motor and ballast: the assembled car, not just the model.
    pub motor: MotorPreset,
    pub ballast_g: f32,
    /// Rim design for the player car.
    pub rim_style: RimStyle,
    /// Soundtrack volume, 0..=1.
    pub music_volume: f32,
    /// Sound-effect volume, 0..=1.
    pub sfx_volume: f32,
    /// Final drive: above 1.0 is shorter (more punch, less top speed).
    pub gear_ratio: f32,
    /// Magnet strength, 0 (stock) to 1 (maximum downforce).
    pub magnet_strength: f32,
    /// Player paint scheme: body, accent details and rims.
    pub livery: Livery,
    pub track_preset: TrackPreset,
    pub total_laps: u32,
    pub ai_difficulty: f32,
    pub show_debug_beads: bool,
    pub show_ai_telemetry: bool,
}

impl Default for RaceConfig {
    fn default() -> Self {
        Self {
            language: UiLanguage::Italian,
            player_name: "Pietro".to_string(),
            game_mode: GameMode::CareerCampaign,
            player_car_class: CarClass::Gt3Pro,
            custom_body: BodyKit::Coupe,
            player_tire_compound: TireCompound::SlotItF22Medium,
            wing_flap: [0.5; CarClass::COUNT],
            front_flap: [0.4; CarClass::COUNT],
            motor: MotorPreset::ClubStock,
            ballast_g: 0.0,
            rim_style: RimStyle::TurboFan,
            music_volume: 0.5,
            sfx_volume: 0.7,
            gear_ratio: 1.0,
            magnet_strength: 0.5,
            livery: Livery::default(),
            track_preset: TrackPreset::FigureEightOverpass,
            total_laps: 5,
            ai_difficulty: 0.96,
            show_debug_beads: false,
            show_ai_telemetry: true,
        }
    }
}

/// Single tier definition inside the 4-stage Club Career Campaign.
#[derive(Clone, Debug)]
pub struct CampaignStage {
    pub title_it: &'static str,
    pub title_en: &'static str,
    pub desc_it: &'static str,
    pub desc_en: &'static str,
    pub track_preset: TrackPreset,
    pub laps: u32,
    pub ai_difficulty: f32,
    pub target_pos: usize,
}

/// Tracks player progression across the 4-tier 1:32 Club Career Campaign.
#[derive(Resource, Clone, Debug)]
pub struct CampaignState {
    pub stages: Vec<CampaignStage>,
    pub current_stage: usize,
    pub unlocked_stage: usize,
    pub last_stage_passed: bool,
}

impl Default for CampaignState {
    fn default() -> Self {
        Self {
            stages: vec![
                CampaignStage {
                    title_it: "1. Accademia Rookie — Ovale Sopraelevato",
                    title_en: "1. Rookie Academy — Banked Oval",
                    desc_it: "Impara a dosare il grilletto e chiudi almeno in Top 3.",
                    desc_en: "Master throttle control on high-speed banks. Goal: P3 or better.",
                    track_preset: TrackPreset::HighSpeedOval,
                    laps: 5,
                    ai_difficulty: 0.88,
                    target_pos: 3,
                },
                CampaignStage {
                    title_it: "2. Club Digital Series — Otto con Cavalcavia",
                    title_en: "2. Club Digital Series — Figure-8 X-Cup",
                    desc_it: "Usa i deviatori digitali a X in scia e conquista almeno il 2° posto.",
                    desc_en: "Use digital X-crossover gates to overtake cleanly. Goal: P2 or better.",
                    track_preset: TrackPreset::FigureEightOverpass,
                    laps: 6,
                    ai_difficulty: 0.94,
                    target_pos: 2,
                },
                CampaignStage {
                    title_it: "3. Trofeo Porto Neon — Circuito Cittadino",
                    title_en: "3. Harbor Street Trophy — Neon Bay",
                    desc_it: "Chicane sul molo e viadotto veloce: chiudi in Top 2.",
                    desc_en: "Dockside chicanes and harbor viaduct. Goal: P2 or better.",
                    track_preset: TrackPreset::NeonHarborStreet,
                    laps: 7,
                    ai_difficulty: 0.96,
                    target_pos: 2,
                },
                CampaignStage {
                    title_it: "4. Passo Alpino — Cronoscalata Tecnica",
                    title_en: "4. Alpine Pass — Mountain Hillclimb",
                    desc_it: "Salita ripida e discesa a esse: conquista almeno il 2° posto.",
                    desc_en: "Steep summit ridge and downhill esses. Goal: P2 or better.",
                    track_preset: TrackPreset::AlpineMountainPass,
                    laps: 7,
                    ai_difficulty: 0.98,
                    target_pos: 2,
                },
                CampaignStage {
                    title_it: "5. Pro Costruttori — Gran Premio Tecnico",
                    title_en: "5. Pro Constructors — Technical GP",
                    desc_it: "Curve tecniche e tornanti: vinci la gara contro i prototipi Pro.",
                    desc_en: "Hairpins & chicanes against Pro AI pace. Goal: 1st Place Victory.",
                    track_preset: TrackPreset::TechnicalGrandPrix,
                    laps: 8,
                    ai_difficulty: 1.00,
                    target_pos: 1,
                },
                CampaignStage {
                    title_it: "6. Finale Endurance Ardenne — Sfida Maestri",
                    title_en: "6. Ardennes 1:32 Endurance Finale",
                    desc_it: "7 giri ad alta pressione su compressioni e salite: vinci il titolo!",
                    desc_en: "7 high-pressure laps through valleys & crests. Goal: 1st Place Champion!",
                    track_preset: TrackPreset::ArdennesEnduranceGp,
                    laps: 10,
                    ai_difficulty: 1.04,
                    target_pos: 1,
                },
            ],
            current_stage: 0,
            unlocked_stage: 0,
            last_stage_passed: false,
        }
    }
}

/// 5-light gantry starting countdown timer before green flag release.
#[derive(Resource, Clone, Debug, Default)]
pub struct RaceStartCountdown {
    pub remaining: f32,
}

/// True while paused: Esc toggles it, the clock stops and `ui::race_extra` draws the overlay.
#[derive(Resource, Default)]
pub struct Paused(pub bool);

/// Cumulative championship record for a single driver across tournament rounds.
#[derive(Clone, Debug)]
pub struct TournamentDriverEntry {
    pub id: u8,
    pub name: String,
    pub car_class: &'static str,
    pub total_points: u32,
    pub last_round_points: u32,
    pub last_bonus_note: String,
    pub clean_rounds: u32,
}

/// Tracks multi-round Grand Prix Championship state across all 3 circuits.
#[derive(Resource, Clone, Debug, Default)]
pub struct TournamentState {
    pub active: bool,
    pub current_round: usize,
    pub standings: Vec<TournamentDriverEntry>,
    pub round_scored: bool,
    /// The sixth round has been scored: starting a GP now begins a new one.
    pub completed: bool,
}

impl TournamentState {
    pub fn reset(&mut self, active: bool) {
        self.active = active;
        self.current_round = 0;
        self.standings.clear();
        self.round_scored = false;
        self.completed = false;
        crate::storage::save_tournament_now(self);
    }
}

/// Marker for the primary 3D race camera.
#[derive(Component)]
pub struct MainCamera;


/// Automatic file and console logger writing detailed telemetry and race events to the per-user data folder.
#[derive(Resource)]
pub struct RaceLogger {
    file: Option<Mutex<File>>,
    start_time: Instant,
    telemetry_timer: f32,
}

impl Default for RaceLogger {
    fn default() -> Self {
        let path = telemetry_log_path();
        // Append: the log keeps older sessions for comparison instead of being wiped.
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .ok()
            .map(Mutex::new);
        let logger = Self {
            file,
            start_time: Instant::now(),
            telemetry_timer: 0.0,
        };
        logger.log(format!(
            "[BOOT] SlotPit telemetry logger initialized -> {}",
            path.display()
        ));
        logger
    }
}

impl RaceLogger {
    pub fn log(&self, msg: impl AsRef<str>) {
        let text = msg.as_ref();
        info!("{text}");
        if let Some(mutex) = &self.file
            && let Ok(mut f) = mutex.lock() {
                let elapsed = self.start_time.elapsed().as_secs_f32();
                let _ = writeln!(f, "[{elapsed:8.3}s] {text}");
                let _ = f.flush();
            }
    }
}

/// Computes championship points for a finished race round:
/// base `[25, 18, 15, 12]` + `2` Fastest Lap + `3` Clean Driver (0 deslots, 0 collisions).
pub fn compute_round_points(rank: usize, has_fastest_lap: bool, deslots: u32, collisions: u32) -> u32 {
    let base = [25_u32, 18, 15, 12].get(rank).copied().unwrap_or(10);
    let fastest_bonus = if has_fastest_lap { 2 } else { 0 };
    let clean_bonus = if deslots == 0 && collisions == 0 { 3 } else { 0 };
    base + fastest_bonus + clean_bonus
}

#[bevy_main]
pub fn main() {
    // Read before the window exists: the game opens at the chosen size and mode.
    let boot_video = video::VideoSettings::load();
    let no_audio = sfx::audio_disabled();

    // `--music-out=file.wav` renders a track and exits: no window, no GPU.
    #[cfg(feature = "devtools")]
    if music::export_from_args() {
        return;
    }

    // `--track-test[=quick|full]` runs the AI/physics matrix with no window and no audio.
    #[cfg(feature = "devtools")]
    if harness::run_from_args() {
        return;
    }

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.015, 0.006, 0.045)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.62, 0.40, 0.88),
            brightness: 320.0,
            ..default()
        })
        .add_plugins((
            {
                // `--no-audio` keeps the machine silent while working on other things.
                let mut plugins = DefaultPlugins.set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "SlotPit — 1:32 Digital Slot Racing".to_string(),
                        resolution: bevy::window::WindowResolution::new(
                            boot_video.width,
                            boot_video.height,
                        ),
                        mode: boot_video.window_mode(),
                        present_mode: if boot_video.vsync {
                            bevy::window::PresentMode::AutoVsync
                        } else {
                            bevy::window::PresentMode::AutoNoVsync
                        },
                        ..default()
                    }),
                    ..default()
                });
                if no_audio {
                    plugins = plugins.disable::<bevy::audio::AudioPlugin>();
                }
                plugins
            },
            EguiPlugin::default(),
        ))
        .init_state::<GameState>()
        .init_resource::<RaceConfig>()
        .init_resource::<input_settings::InputSettings>()
        .insert_resource(boot_video.clone())
        .init_resource::<MenuPage>()
        .init_resource::<CameraMode>()
        .init_resource::<TrackSpline>()
        .init_resource::<RaceLogger>()
        .init_resource::<RaceStartCountdown>()
        .init_resource::<ui::TrackMapCache>()
        .init_resource::<Paused>()
        .init_resource::<TournamentState>()
        .init_resource::<CampaignState>()
        .add_systems(
            Startup,
            (
                world::setup_scene,
                trails::setup_trail_assets,
                sfx::setup_sfx,
                shots::parse_shot_mode,
                cli::apply_cli_overrides,
                race_flow::load_campaign_progress_system,
                storage::load_tournament_system,
            ),
        )
        .add_systems(Startup, audio_mix::setup_music)
        .add_systems(Startup, storage::load_setup_system.before(cli::apply_cli_overrides))
        .add_systems(Update, (audio_mix::start_music_system, storage::save_setup_on_exit_system))
        .add_systems(OnExit(GameState::SetupMenu), storage::save_setup_system)
        .add_systems(OnExit(GameState::Garage), storage::save_setup_system)
        .add_systems(
            OnEnter(GameState::Racing),
            (
                race_flow::reset_countdown_system,
                track::spawn_track_environment,
                car::spawn_cars_system,
                telemetry::log_race_start_system,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                race_flow::race_countdown_system,
                (
                    car::player_input_system,
                    ai::ai_lookahead_system,
                    physics::slot_physics_system,
                    physics::car_collision_system,
                    physics::deslot_recovery_system,
                rescue::rescue_system.after(physics::deslot_recovery_system),
                rescue::spin_rotors,
                scenery::spin_scenery_system,
                scenery::animate_scenery_system,
                track_ufo::ufo_drift_system,
                scenery_life::ferris_spin_system,
                scenery_life::ferris_orbit_system,
                scenery_life::crowd_sway_system,
                scenery_life::traffic_system,
                rescue::rescue_demo_system.after(physics::deslot_recovery_system),
                    physics::race_standings_system,
                    race_flow::score_finished_round_system,
                )
                    .chain(),
                telemetry::periodic_telemetry_log_system,
                track::draw_debug_beads_system,
                car::update_and_draw_speed_trails_system,
                car::spin_wheels_system,
                race_flow::global_shortcuts_system,
            )
                .run_if(in_state(GameState::Racing)),
        )
        .add_systems(
            Update,
            race_flow::round_transition_system.run_if(in_state(GameState::RoundTransition)),
        )
        .add_systems(Update, camera::camera_follow_system)
        .add_systems(OnEnter(GameState::SetupMenu), showroom::setup_showroom_system)
        .add_systems(
            Update,
            (showroom::sync_showroom_system, showroom::spin_showroom_system, showroom::hide_studio_backdrop)
                .run_if(in_state(GameState::SetupMenu)),
        )
        .add_systems(Update, car::animate_aero_flaps_system)
        .add_systems(Update, (audio_mix::music_toggle_system, audio_mix::music_volume_system))
        .add_systems(
            Update,
            (video::apply_video_settings_system, video::apply_shadows_system, video::apply_bloom_system, video::video_hotkeys_system),
        )
        .add_systems(
            Update,
            (trails::spawn_trail_system, trails::update_trail_system)
                .run_if(in_state(GameState::Racing)),
        )
        .add_systems(
            Update,
            (sfx::countdown_sfx_system, sfx::car_sfx_system)
                .run_if(in_state(GameState::Racing)),
        )
        .add_systems(Update, shots::shot_system)
        .add_systems(OnEnter(GameState::Garage), garage::setup_garage_system)
        .add_systems(
            OnEnter(GameState::Racing),
            (clowns::spawn_clowns_system, scenery::spawn_scenery_system, scenery_life::spawn_life_system),
        )
        .add_systems(
            Update,
            (garage::garage_spin_system, garage::garage_sync_system)
                .run_if(in_state(GameState::Garage)),
        )
        .add_systems(
            EguiPrimaryContextPass,
            (
                ui::install_theme_system,
                ui::setup_menu_ui_system.run_if(in_state(GameState::SetupMenu)),
                garage::garage_ui_system.run_if(in_state(GameState::Garage)),
                ui::hud_ui_system.run_if(in_state(GameState::Racing)),
                ui::pause_overlay_system.run_if(in_state(GameState::Racing)),
            ),
        )
        .add_systems(OnExit(GameState::Racing), race_flow::unpause_on_exit_system)
        .run();
}



#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;