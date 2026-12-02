//! The start flow, one decision per screen: game type, car, track, setup.
//!
//! The old paddock put everything on one page. A racing game asks in order, so the
//! player always knows what they are choosing and why.

use bevy_egui::egui;

use crate::car::CarClass;
use crate::track::{TrackPreset, TrackSpline};
use crate::{GameMode, MenuPage, RaceConfig, UiLanguage};
use super::backdrop::backdrop;

pub enum FlowAction {
    None,
    Next,
    Back,
    Start,
    Title,
    /// Show the current car on the 3D turntable.
    Preview,
}

fn header(ui: &mut egui::Ui, lang: UiLanguage, step: usize, title: &str) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("{step}/4"))
                .size(12.0)
                .strong()
                .color(egui::Color32::from_rgb(120, 220, 255)),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(title)
                .size(20.0)
                .strong()
                .color(egui::Color32::WHITE),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(lang.pick("CONFIGURAZIONE", "SETTINGS"))
                    .size(11.0)
                    .color(egui::Color32::from_rgb(140, 160, 185)),
            );
        });
    });
    ui.add_space(10.0);
}

fn big_button(ui: &mut egui::Ui, label: &str, selected: bool, hint: &str) -> bool {
    let fill = if selected {
        egui::Color32::from_rgb(24, 120, 190)
    } else {
        egui::Color32::from_rgb(20, 26, 38)
    };
    let response = egui::Frame::new()
        .fill(fill)
        .stroke(egui::Stroke::new(
            1.0_f32,
            if selected {
                egui::Color32::from_rgb(120, 220, 255)
            } else {
                egui::Color32::from_rgb(48, 62, 86)
            },
        ))
        .corner_radius(10.0)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(label)
                    .size(15.0)
                    .strong()
                    .color(egui::Color32::WHITE),
            );
            ui.label(
                egui::RichText::new(hint)
                    .size(10.5)
                    .color(egui::Color32::from_rgb(170, 190, 210)),
            );
        })
        .response;
    response.interact(egui::Sense::click()).clicked()
}

/// Draws the current step and returns what the player asked for.
pub fn flow_screen(
    ui: &mut egui::Ui,
    lang: UiLanguage,
    page: MenuPage,
    config: &mut RaceConfig,
    map: &mut Option<(TrackPreset, TrackSpline)>,
    map_cache: &mut super::TrackMapCache,
) -> FlowAction {
    let mut action = FlowAction::None;
    let mut footer = FlowAction::None;

    // The car page lets the live showroom through instead: the grid would cover it.
    if page != MenuPage::Car {
        backdrop(ui);
    }

    // Footer in its own bottom panel: it reserves its space before the content
    // panels are laid out, so it can no longer land on top of the list.
    egui::TopBottomPanel::bottom("flow_footer")
        .show_inside(ui, |ui| {
        // Footer: always the same two controls, in the same place.
        ui.add_space(12.0);
        ui.separator();
        ui.horizontal(|ui| {
            if ui
                .add_sized(
                    [110.0, 34.0],
                    egui::Button::new(lang.pick("< INDIETRO", "< BACK")),
                )
                .clicked()
            {
                footer = FlowAction::Back;
            }
            if page != MenuPage::Setup
                && ui
                    .add_sized(
                        [150.0, 34.0],
                        egui::Button::new(
                            egui::RichText::new(lang.pick("AVANTI >", "NEXT >")).color(
                                egui::Color32::WHITE,
                            ),
                        )
                        .fill(egui::Color32::from_rgb(24, 152, 224)),
                    )
                    .clicked()
            {
                footer = FlowAction::Next;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_sized(
                        [120.0, 34.0],
                        egui::Button::new(lang.pick("TITOLO", "TITLE")),
                    )
                    .clicked()
                {
                    footer = FlowAction::Title;
                }
                ui.label(
                    egui::RichText::new(lang.pick(
                        "Invio = avanti · Esc = indietro",
                        "Enter = next · Esc = back",
                    ))
                    .size(10.0)
                    .color(egui::Color32::from_rgb(130, 150, 175)),
                );
            });
        });

        });

    match page {
        MenuPage::Mode => {
            header(
                ui,
                lang,
                1,
                lang.pick("TIPO DI GARA", "RACE TYPE"),
            );
            if big_button(
                ui,
                lang.pick("CARRIERA", "CAREER"),
                config.game_mode == GameMode::CareerCampaign,
                lang.pick(
                    "Una serie di stage, sblocchi e punti. La pista la decide il calendario.",
                    "A run of stages with unlocks and points. The calendar picks the track.",
                ),
            ) {
                config.game_mode = GameMode::CareerCampaign;
                action = FlowAction::Next;
            }
            ui.add_space(8.0);
            if big_button(
                ui,
                lang.pick("TORNEO GRAN PREMIO", "GRAND PRIX TOURNAMENT"),
                config.game_mode == GameMode::GrandPrixTournament,
                lang.pick(
                    "Sei round su piste diverse, punti a ogni gara.",
                    "Six rounds on different circuits, points every race.",
                ),
            ) {
                config.game_mode = GameMode::GrandPrixTournament;
                action = FlowAction::Next;
            }
            ui.add_space(8.0);
            if big_button(
                ui,
                lang.pick("GARA SINGOLA", "SINGLE RACE"),
                config.game_mode == GameMode::SingleRace,
                lang.pick(
                    "Scegli macchina e tracciato, poi corri. Niente punti.",
                    "Pick a car and a circuit, then race. No points.",
                ),
            ) {
                config.game_mode = GameMode::SingleRace;
                action = FlowAction::Next;
            }
        }

        MenuPage::Car => {
            header(ui, lang, 2, lang.pick("LA MACCHINA", "THE CAR"));
            ui.label(
                egui::RichText::new(lang.pick(
                    "Ogni classe ha motore, gomme e aero suoi: cambiano davvero la guida.",
                    "Each class has its own motor, tyres and aero: they change how it drives.",
                ))
                .size(11.0)
                .color(egui::Color32::from_rgb(160, 180, 200)),
            );
            ui.add_space(8.0);

            // The list keeps to the left so the middle column stays open: that is where
            // the live 3D showroom (showroom.rs) shows the selected car.
            egui::SidePanel::left("car_list")
                .exact_width((ui.available_width() * 0.34).clamp(300.0, 560.0))
                .resizable(false)
                .show_inside(ui, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.columns(2, |cols| {
                            for (i, class) in CarClass::ALL.iter().enumerate() {
                                let selected = config.player_car_class == *class;
                                let p = class.physics_preset();
                                let tip = format!(
                                    "{}\n{} {:.0} g · {} {:.2} N · {} {:.2}",
                                    class.summary(lang),
                                    lang.pick("Massa", "Mass"),
                                    p.mass * 1000.0,
                                    lang.pick("Motore", "Motor"),
                                    p.max_motor_force,
                                    lang.pick("Grip", "Grip"),
                                    p.grip_coeff,
                                );
                                if cols[i % 2]
                                    .add_sized(
                                        [cols[i % 2].available_width(), 30.0],
                                        egui::Button::new(
                                            egui::RichText::new(class.label())
                                                .size(12.0)
                                                .color(egui::Color32::WHITE),
                                        )
                                        .fill(if selected {
                                            egui::Color32::from_rgb(24, 120, 190)
                                        } else {
                                            egui::Color32::from_rgb(20, 26, 38)
                                        }),
                                    )
                                    .on_hover_text(tip)
                                    .clicked()
                                {
                                    config.player_car_class = *class;
                                    config.livery = class.signature_livery();
                                }
                            }
                        });
                    });
                });

            // The sheet first, as a side panel: it takes its width out of the layout
            // before the list is drawn, so it can never be pushed off the screen.
            egui::SidePanel::right("car_preview")
                .exact_width(340.0)
                .resizable(false)
                .show_inside(ui, |ui| {
                    let class = config.player_car_class;
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(class.label())
                            .size(18.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(class.summary(lang))
                            .size(11.5)
                            .color(egui::Color32::from_rgb(175, 195, 215)),
                    );
                    ui.add_space(10.0);
                    let p = class.physics_preset();
                    for (name, value) in [
                        (lang.pick("Massa", "Mass"), format!("{:.0} g", p.mass * 1000.0)),
                        (
                            lang.pick("Spinta motore", "Motor pull"),
                            format!("{:.2} N", p.max_motor_force),
                        ),
                        (
                            lang.pick("Grip gomme", "Tyre grip"),
                            format!("{:.2}", p.grip_coeff),
                        ),
                        (
                            lang.pick("Magnete", "Magnet"),
                            format!("{:.2} N", p.magnet_downforce),
                        ),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(name)
                                    .size(10.5)
                                    .color(egui::Color32::from_rgb(150, 170, 190)),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(value)
                                            .size(11.0)
                                            .strong()
                                            .color(egui::Color32::from_rgb(150, 225, 255)),
                                    );
                                },
                            );
                        });
                    }
                    ui.add_space(12.0);
                    if ui
                        .add_sized(
                            [ui.available_width(), 34.0],
                            egui::Button::new(
                                egui::RichText::new(lang.pick(
                                    "CONFIGURAZIONE AUTO",
                                    "CAR SETUP",
                                ))
                                .size(12.0)
                                .color(egui::Color32::WHITE),
                            )
                            .fill(egui::Color32::from_rgb(96, 62, 176)),
                        )
                        .on_hover_text(lang.pick(
                            "Colori, cerchi, motore e gomme: tutto quello che non è la classe.",
                            "Colours, rims, motor and tyres: everything except the class.",
                        ))
                        .clicked()
                    {
                        action = FlowAction::Preview;
                    }
                });

            // Left empty on purpose: the showroom car is rendered behind this column.
            egui::CentralPanel::default()
                .frame(egui::Frame::new())
                .show_inside(ui, |_ui| {});
        }

        MenuPage::Track => {
            header(ui, lang, 3, lang.pick("IL CIRCUITO", "THE CIRCUIT"));

            // Map on the right as a side panel, so it is laid out before the list and
            // cannot end up half outside the window.
            egui::SidePanel::right("track_preview")
                .exact_width(340.0)
                .resizable(false)
                .show_inside(ui, |ui| {
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(config.track_preset.display_name())
                            .size(16.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    );
                    let diff = config.track_preset.difficulty();
                    ui.label(
                        egui::RichText::new(format!(
                            "{}  {}",
                            lang.pick("Difficoltà", "Difficulty"),
                            "★".repeat(diff as usize)
                        ))
                        .size(11.0)
                        .color(match diff {
                            1 => egui::Color32::from_rgb(120, 235, 140),
                            2 => egui::Color32::from_rgb(255, 205, 95),
                            _ => egui::Color32::from_rgb(255, 120, 105),
                        }),
                    );
                    ui.add_space(6.0);
                    if map
                        .as_ref()
                        .is_none_or(|(p, _)| *p != config.track_preset)
                    {
                        *map = Some((
                            config.track_preset,
                            TrackSpline::from_preset(config.track_preset),
                        ));
                    }
                    if let Some((_, spline)) = map.as_ref() {
                        super::minimap::draw_track_map(ui, spline, 210.0, true, &[], map_cache);
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{} {:.0} m",
                                lang.pick("Lunghezza", "Length"),
                                spline.total_length
                            ))
                            .size(11.5)
                            .color(egui::Color32::from_rgb(150, 225, 255)),
                        );
                    }
                });

            egui::CentralPanel::default().show_inside(ui, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(430.0)
                    .show(ui, |ui| {
                        let mut shown = 0_u8;
                        for preset in TrackPreset::ALL {
                            let diff = preset.difficulty();
                            if diff != shown {
                                shown = diff;
                                let (label, colour) = match diff {
                                    1 => (
                                        lang.pick("FACILI", "EASY"),
                                        egui::Color32::from_rgb(120, 235, 140),
                                    ),
                                    2 => (
                                        lang.pick("MEDIE", "MEDIUM"),
                                        egui::Color32::from_rgb(255, 205, 95),
                                    ),
                                    _ => (
                                        lang.pick("DIFFICILI", "HARD"),
                                        egui::Color32::from_rgb(255, 120, 105),
                                    ),
                                };
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}  {}",
                                        label,
                                        "★".repeat(diff as usize)
                                    ))
                                    .size(11.0)
                                    .strong()
                                    .color(colour),
                                );
                            }
                            let selected = config.track_preset == preset;
                            let mut text =
                                egui::RichText::new(preset.display_name()).size(12.5);
                            if selected {
                                text = text.color(egui::Color32::WHITE).strong();
                            }
                            if ui
                                .add_sized(
                                    [ui.available_width(), 28.0],
                                    egui::Button::new(text).fill(if selected {
                                        egui::Color32::from_rgb(24, 120, 190)
                                    } else {
                                        egui::Color32::from_rgb(18, 24, 34)
                                    }),
                                )
                                .clicked()
                            {
                                config.track_preset = preset;
                            }
                        }
                    });
            });
        }

        MenuPage::Setup => {
            header(ui, lang, 4, lang.pick("ASSETTO GARA", "RACE SETUP"));
            ui.horizontal(|ui| {
                ui.label(lang.pick("Pilota", "Driver"));
                ui.add(egui::TextEdit::singleline(&mut config.player_name).desired_width(180.0))
                    .on_hover_text(lang.pick(
                        "Il nome che compare in classifica e nelle telemetrie.",
                        "The name shown in the standings and telemetry.",
                    ));
            });
            ui.add_space(6.0);
            ui.add(
                egui::Slider::new(&mut config.total_laps, 2..=15)
                    .text(lang.pick("Giri", "Laps")),
            )
            .on_hover_text(lang.pick(
                "Quanti giri dura la gara. Il campionato lo decide da sé.",
                "How many laps the race lasts. The championship sets its own.",
            ));
            ui.add(
                egui::Slider::new(&mut config.ai_difficulty, 0.80..=1.10)
                    .step_by(0.02)
                    .text(lang.pick("Difficoltà IA", "AI difficulty")),
            )
            .on_hover_text(lang.pick(
                "Quanto rischiano gli avversari in curva: più alto = entrano più forte.",
                "How hard the AI pushes in corners: higher means faster entries.",
            ));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.checkbox(&mut config.show_debug_beads, lang.pick("Beads", "Beads"))
                    .on_hover_text(lang.pick(
                        "Mostra i punti della spline e i punti di switch in pista.",
                        "Draws the spline beads and lane-switch points on track.",
                    ));
                ui.checkbox(
                    &mut config.show_ai_telemetry,
                    lang.pick("Telemetria IA", "AI telemetry"),
                )
                .on_hover_text(lang.pick(
                    "Pannello con velocità e rischio delle IA avversarie.",
                    "Panel with the AI cars' speed and risk.",
                ));
            });
            ui.add_space(10.0);
            let summary = format!(
                "{} · {} · {} {} · IA {:.2}",
                config.player_car_class.label(),
                match config.game_mode {
                    GameMode::CareerCampaign => lang.pick("CARRIERA", "CAREER"),
                    GameMode::GrandPrixTournament => lang.pick("TORNEO", "TOURNAMENT"),
                    GameMode::SingleRace => lang.pick("GARA SINGOLA", "SINGLE RACE"),
                },
                config.track_preset.display_name(),
                config.total_laps,
                config.ai_difficulty
            );
            ui.label(
                egui::RichText::new(summary)
                    .size(12.0)
                    .color(egui::Color32::from_rgb(150, 220, 255)),
            );
            ui.add_space(10.0);
            if ui
                .add_sized(
                    [260.0, 46.0],
                    egui::Button::new(
                        egui::RichText::new(lang.pick("SCENDI IN PISTA >", "START RACE >"))
                            .size(17.0)
                            .strong()
                            .color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(24, 152, 224)),
                )
                .on_hover_text(lang.pick(
                    "Avvia la gara con l'auto e la pista scelte.",
                    "Starts the race with the chosen car and track.",
                ))
                .clicked()
            {
                action = FlowAction::Start;
            }
        }

        _ => {}
    }

    if !matches!(footer, FlowAction::None) {
        action = footer;
    }
    action
}
