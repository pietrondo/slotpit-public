use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};


use crate::track::{TrackPreset, TrackSpline};
use crate::{CampaignState, GameMode, GameState, MenuPage, RaceConfig, TournamentState, UiLanguage};

use super::{flow_screen, options_screen, FlowAction};
use crate::input_settings::InputSettings;
use crate::video::VideoSettings;


/// Paints the synthwave hero art behind the UI, centre-cropped and dimmed.
fn paint_hero(ui: &mut egui::Ui, hero: Option<&egui::TextureHandle>) {
    let Some(hero) = hero else { return };
    let rect = ui.max_rect();
    let tex = hero.size_vec2();
    let scale = (rect.width() / tex.x).max(rect.height() / tex.y);
    let shown = tex * scale;
    let uv_offset = ((shown - rect.size()) * 0.5) / shown;
    let uv = egui::Rect::from_min_max(
        egui::pos2(uv_offset.x, uv_offset.y),
        egui::pos2(1.0 - uv_offset.x, 1.0 - uv_offset.y),
    );
    ui.painter().image(hero.id(), rect, uv, egui::Color32::WHITE);
    ui.painter()
        .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(170));
}

/// Title screen: big START / CONTINUE / GARAGE, synthwave art behind.
fn title_screen(
    ui: &mut egui::Ui,
    lang: UiLanguage,
    logo: Option<&egui::TextureHandle>,
    hero: Option<&egui::TextureHandle>,
    has_save: bool,
    config: &crate::RaceConfig,
) -> Option<&'static str> {
    super::backdrop::backdrop(ui);
    paint_hero(ui, hero);
    let mut action = None;
    // Slow pulse for the prompt: a still screen reads as a form, a breathing one reads as a game.
    let pulse = {
        let t = ui.ctx().input(|i| i.time) as f32;
        0.55 + 0.45 * (t * 2.2).sin().abs()
    };

    ui.vertical_centered(|ui| {
        ui.add_space(34.0);
        if let Some(logo) = logo {
            let tex = logo.size_vec2();
            let w = 470.0_f32.min(ui.available_width() - 40.0);
            let size = egui::vec2(w, w * tex.y / tex.x);
            ui.add(
                egui::Image::new((logo.id(), size))
                    .corner_radius(14.0)
                    .fit_to_exact_size(size),
            );
        }
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("1:32  DIGITAL  SLOT  RACING")
                .size(13.0)
                .strong()
                .color(egui::Color32::from_rgb(120, 220, 255)),
        );

        ui.add_space(34.0);

        let start = egui::Button::new(
            egui::RichText::new(lang.pick("NUOVA CARRIERA", "NEW CAREER"))
                .size(21.0)
                .strong()
                .color(egui::Color32::WHITE),
        )
        .min_size(egui::vec2(400.0, 58.0))
        .corner_radius(9.0)
        .fill(egui::Color32::from_rgb(22, 146, 220));
        if ui.add(start).clicked() {
            action = Some("start");
        }

        ui.add_space(12.0);
        let cont = egui::Button::new(
            egui::RichText::new(lang.pick("CONTINUA CAMPIONATO", "CONTINUE CHAMPIONSHIP"))
                .size(18.0)
                .strong()
                .color(egui::Color32::WHITE),
        )
        .min_size(egui::vec2(400.0, 50.0))
        .corner_radius(9.0)
        .fill(egui::Color32::from_rgb(96, 62, 176));
        if ui.add_enabled(has_save, cont).clicked() {
            action = Some("continue");
        }

        ui.add_space(14.0);
        if ui
            .add(
                egui::Button::new(
                    egui::RichText::new(lang.pick("STUDIO LIVERY", "LIVERY STUDIO"))
                        .size(15.0)
                        .color(egui::Color32::from_rgb(205, 215, 232)),
                )
                .frame(false)
                .min_size(egui::vec2(400.0, 34.0)),
            )
            .clicked()
        {
            action = Some("garage");
        }

        ui.add_space(8.0);
        if ui
            .add(
                egui::Button::new(
                    egui::RichText::new(lang.pick("CONFIGURAZIONE", "SETTINGS"))
                        .size(13.0)
                        .color(egui::Color32::from_rgb(160, 180, 205)),
                )
                .frame(false)
                .min_size(egui::vec2(400.0, 28.0)),
            )
            .clicked()
        {
            action = Some("options");
        }

        // What the next race will be, in one line: the garage is a separate screen,
        // so without this the title cannot tell you what is loaded.
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - 400.0).max(0.0) * 0.5);
            egui::Frame::new()
                .fill(egui::Color32::from_rgba_unmultiplied(12, 18, 28, 190))
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(44, 66, 98)))
                .corner_radius(8.0)
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · {} · {} · {} {}",
                            match config.game_mode {
                                GameMode::CareerCampaign => lang.pick("CARRIERA", "CAREER"),
                                GameMode::GrandPrixTournament => lang.pick("TORNEO", "TOURNAMENT"),
                                GameMode::SingleRace => lang.pick("GARA SINGOLA", "SINGLE RACE"),
                            },
                            config.player_car_class.label(),
                            config.track_preset.display_name(),
                            config.total_laps,
                            lang.pick("giri", "laps"),
                        ))
                        .size(11.0)
                        .color(egui::Color32::from_rgb(150, 215, 245)),
                    );
                });
        });

        ui.add_space(14.0);
        ui.add_space(4.0);
        if ui
            .add(
                egui::Button::new(
                    egui::RichText::new(lang.pick("ESCI DAL GIOCO", "QUIT GAME"))
                        .size(12.0)
                        .color(egui::Color32::from_rgb(190, 130, 140)),
                )
                .frame(false)
                .min_size(egui::vec2(400.0, 26.0)),
            )
            .clicked()
        {
            action = Some("quit");
        }

        let prompt = if has_save {
            lang.pick("INVIO = CONTINUA", "ENTER = CONTINUE")
        } else {
            lang.pick("INVIO = NUOVA CARRIERA", "ENTER = NEW CAREER")
        };
        ui.label(
            egui::RichText::new(prompt)
                .size(13.0)
                .strong()
                .color(egui::Color32::from_rgb(150, 225, 255).gamma_multiply(pulse)),
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(lang.pick(
                "Frecce per scegliere   ·   M = musica on/off   ·   F11 = schermo intero",
                "Arrows to choose   ·   M = music on/off   ·   F11 = fullscreen",
            ))
            .size(11.0)
            .color(egui::Color32::from_rgb(140, 155, 180)),
        );
    });

    // Version, bottom-left, out of the way.
    let screen = ui.max_rect();
    ui.painter().text(
        egui::pos2(screen.left() + 14.0, screen.bottom() - 14.0),
        egui::Align2::LEFT_BOTTOM,
        format!("v{}", env!("CARGO_PKG_VERSION")),
        egui::FontId::new(11.0, egui::FontFamily::Proportional),
        egui::Color32::from_rgb(120, 135, 160),
    );

    action
}

/// Decodes the bundled logo once and hands it to egui.
fn load_logo(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    texture_from_png(ctx, "slotpit_logo", include_bytes!("../../assets/ui/logo.png"))
}

/// Decodes the synthwave hero art once and hands it to egui.
fn load_hero(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    texture_from_png(ctx, "slotpit_hero", include_bytes!("../../assets/ui/hero.png"))
}

fn texture_from_png(
    ctx: &egui::Context,
    name: &str,
    bytes: &[u8],
) -> Option<egui::TextureHandle> {
    let decoded = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let pixels = decoded.into_raw();
    let color = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
    Some(ctx.load_texture(name, color, egui::TextureOptions::LINEAR))
}

/// Initial paddock setup dashboard for selecting language, driver, garage, mode, and circuit preview.
pub fn setup_menu_ui_system(
    mut contexts: EguiContexts,
    mut config: ResMut<RaceConfig>,
    mut tournament: ResMut<TournamentState>,
    mut campaign: ResMut<CampaignState>,
    mut next_state: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
    mut page: ResMut<MenuPage>,
    gamepads: Query<&Gamepad>,
    mut video: ResMut<VideoSettings>,
    mut map_cache: Local<Option<(TrackPreset, TrackSpline)>>,
    mut track_map: ResMut<crate::ui::TrackMapCache>,
    mut input: ResMut<InputSettings>,
    keys: Res<ButtonInput<KeyCode>>,
    mut capture: Local<Option<(usize, usize)>>,
    mut logo_tex: Local<Option<egui::TextureHandle>>,
    mut hero_tex: Local<Option<egui::TextureHandle>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let lang = config.language;
    if logo_tex.is_none() {
        *logo_tex = load_logo(ctx);
    }
    if hero_tex.is_none() {
        *hero_tex = load_hero(ctx);
    }
    let logo = logo_tex.as_ref();
    let hero = hero_tex.as_ref();
    let mut root = crate::ui::root_ui(ctx);

    if *page == MenuPage::Title {
        let has_save = campaign.current_stage > 0 || campaign.unlocked_stage > 0;
        let mut action = None;
        egui::CentralPanel::default().show(&mut root, |ui| {
            action = title_screen(ui, lang, logo, hero, has_save, &config);
        });
        match action {
            Some("start") => *page = MenuPage::Mode,
            Some("options") => *page = MenuPage::Options,
            Some("quit") => {
                exit.write(AppExit::Success);
            }
            Some("garage") => next_state.set(GameState::Garage),
            Some("continue") => {
                config.game_mode = GameMode::CareerCampaign;
                if let Some(st) = campaign.stages.get(campaign.current_stage) {
                    config.track_preset = st.track_preset;
                    config.total_laps = st.laps;
                    config.ai_difficulty = st.ai_difficulty;
                }
                tournament.reset(false);
                next_state.set(GameState::Racing);
            }
            _ => {}
        }
        return;
    }

    if *page == MenuPage::Options {
        let (raw_rt, raw_lt) = super::options_page::raw_triggers(&gamepads);
        let mut action = None;
        // One mutable reference to the config, then disjoint fields off it: taking
        // `&mut config.field` several times in one call borrows the resource twice.
        let cfg = &mut *config;
        egui::CentralPanel::default().show(&mut root, |ui| {
            action = options_screen(
                ui,
                lang,
                &mut cfg.music_volume,
                &mut cfg.sfx_volume,
                &mut video,
                &mut input,
                &keys,
                &mut capture,
                gamepads.iter().count(),
                raw_rt,
                raw_lt,
                &mut cfg.rim_style,
            );
        });
        if action == Some("back") {
            *page = MenuPage::Title;
        }
        return;
    }

    // The four flow screens. One decision per page, and the footer owns Back/Next.
    if matches!(
        *page,
        MenuPage::Mode | MenuPage::Car | MenuPage::Track | MenuPage::Setup
    ) {
        let mut action = FlowAction::None;
        egui::CentralPanel::default().show(&mut root, |ui| {
            action = flow_screen(ui, lang, *page, &mut config, &mut map_cache, &mut track_map);
        });
        // One decision per screen, so the keyboard can move it: Enter advances, Esc goes
        // back. Skip while a text field has focus, or typing the driver name starts a race.
        if matches!(action, FlowAction::None) && !ctx.egui_wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                action = if *page == MenuPage::Setup {
                    FlowAction::Start
                } else {
                    FlowAction::Next
                };
            } else if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                action = FlowAction::Back;
            }
        }
        let single = config.game_mode == GameMode::SingleRace;
        match action {
            FlowAction::Next => {
                *page = match *page {
                    MenuPage::Mode => MenuPage::Car,
                    MenuPage::Car if single => MenuPage::Track,
                    MenuPage::Car => MenuPage::Setup,
                    MenuPage::Track => MenuPage::Setup,
                    other => other,
                };
            }
            FlowAction::Back => {
                *page = match *page {
                    MenuPage::Setup if single => MenuPage::Track,
                    MenuPage::Setup => MenuPage::Car,
                    MenuPage::Track => MenuPage::Car,
                    _ => MenuPage::Title,
                };
            }
            FlowAction::Title => *page = MenuPage::Title,
            FlowAction::Start => {
                match config.game_mode {
                    GameMode::CareerCampaign => {
                        tournament.reset(false);
                        campaign.last_stage_passed = false;
                        if let Some(st) = campaign.stages.get(campaign.current_stage) {
                            config.track_preset = st.track_preset;
                            config.total_laps = st.laps;
                            config.ai_difficulty = st.ai_difficulty;
                        }
                    }
                    GameMode::GrandPrixTournament => {
                        if tournament.active && !tournament.completed {
                            let round = tournament
                                .current_round
                                .min(TrackPreset::GP_TRACKS.len() - 1);
                            config.track_preset = TrackPreset::GP_TRACKS[round];
                        } else {
                            tournament.reset(true);
                            config.track_preset = TrackPreset::GP_TRACKS[0];
                        }
                    }
                    GameMode::SingleRace => tournament.reset(false),
                }
                next_state.set(GameState::Racing);
            }
            FlowAction::Preview => next_state.set(GameState::Garage),
            FlowAction::None => {}
        }
    }
}
