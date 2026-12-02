//! One settings page in the start menu: video, keys, pad, audio and rims.
//!
//! It replaces the floating panel that used to sit on the bottom-right corner and hide
//! whatever was underneath it.

use bevy::prelude::KeyCode;
use bevy_egui::egui;

use crate::car::RimStyle;
use crate::input_settings::{Action, InputSettings, key_label};
use crate::ui::UiLanguage;
use crate::video::{VideoSettings, RESOLUTIONS};

/// Live raw trigger values from the first connected pad: (right, left).
pub fn raw_triggers(gamepads: &bevy::prelude::Query<&bevy::prelude::Gamepad>) -> (f32, f32) {
    if let Some(pad) = gamepads.into_iter().next() {
        let rt = pad
            .get(bevy::prelude::GamepadButton::RightTrigger2)
            .unwrap_or(0.0);
        let lt = pad
            .get(bevy::prelude::GamepadButton::LeftTrigger2)
            .unwrap_or(0.0);
        return (rt, lt);
    }
    (0.0, 0.0)
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(10.0);
    ui.label(
        egui::RichText::new(title)
            .size(12.0)
            .strong()
            .color(egui::Color32::from_rgb(120, 215, 255)),
    );
    ui.add_space(5.0);
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(10.5)
            .color(egui::Color32::from_rgb(150, 168, 190)),
    );
}

fn action_label(action: Action, lang: UiLanguage) -> &'static str {
    match action {
        Action::Throttle => lang.pick("Acceleratore", "Throttle"),
        Action::Brake => lang.pick("Freno", "Brake"),
        Action::LaneLeft => lang.pick("Corsia sinistra", "Lane left"),
        Action::LaneRight => lang.pick("Corsia destra", "Lane right"),
        Action::Swap => lang.pick("Scambia corsia", "Swap lane"),
        Action::Camera => lang.pick("Telecamera", "Camera"),
        Action::Reset => lang.pick("Recupero", "Recover"),
    }
}

/// The display controls, shared by the settings page, the studio and the pause overlay.
/// Returns true when a value changed, so the caller can persist it.
pub fn video_block(ui: &mut egui::Ui, lang: UiLanguage, video: &mut VideoSettings) -> bool {
    let mut changed = false;
    changed |= ui
        .checkbox(
            &mut video.fullscreen,
            lang.pick("Schermo intero  [F11]", "Fullscreen  [F11]"),
        )
        .changed();
    ui.add_enabled_ui(!video.fullscreen, |ui| {
        ui.horizontal(|ui| {
            ui.label(lang.pick("Risoluzione", "Resolution"));
            let current = format!("{} × {}", video.width, video.height);
            egui::ComboBox::from_id_salt("video_resolution")
                .selected_text(current)
                .width(150.0)
                .show_ui(ui, |ui| {
                    for (w, h) in RESOLUTIONS {
                        let selected = video.width == w && video.height == h;
                        if ui
                            .selectable_label(selected, format!("{w} × {h}"))
                            .clicked()
                        {
                            video.width = w;
                            video.height = h;
                            changed = true;
                        }
                    }
                });
        });
    });
    changed |= ui
        .checkbox(&mut video.vsync, lang.pick("Sincronia verticale", "V-Sync"))
        .changed();
    ui.horizontal(|ui| {
        ui.label(lang.pick("Antialiasing", "Anti-aliasing"));
        let current = match video.msaa {
            0 => "Off",
            2 => "MSAA 2×",
            _ => "MSAA 4×",
        };
        egui::ComboBox::from_id_salt("video_msaa")
            .selected_text(current)
            .width(110.0)
            .show_ui(ui, |ui| {
                for (value, label) in [(0u8, "Off"), (2, "MSAA 2×"), (4, "MSAA 4×")] {
                    if ui.selectable_label(video.msaa == value, label).clicked() {
                        video.msaa = value;
                        changed = true;
                    }
                }
            });
    });
    changed |= ui
        .checkbox(
            &mut video.shadows,
            lang.pick("Ombre dinamiche", "Dynamic shadows"),
        )
        .changed();
    changed |= ui
        .checkbox(
            &mut video.bloom,
            lang.pick("Bagliore neon (bloom)", "Neon glow (bloom)"),
        )
        .changed();
    changed
}

/// Draws the page. Returns `Some("back")` when the player leaves.
///
/// `capture` holds the (action, slot) waiting for the next key press; it lives in
/// the caller so the capture survives the frame boundary.
pub fn options_screen(
    ui: &mut egui::Ui,
    lang: UiLanguage,
    music: &mut f32,
    sfx: &mut f32,
    video: &mut VideoSettings,
    input: &mut InputSettings,
    keys: &bevy::prelude::ButtonInput<KeyCode>,
    capture: &mut Option<(usize, usize)>,
    pads: usize,
    raw_rt: f32,
    raw_lt: f32,
    rim: &mut RimStyle,
) -> Option<&'static str> {
    let mut action = None;
    let mut video_changed = false;
    super::backdrop::backdrop(ui);
    let mut input_changed = false;

    // The capture reads the raw key queue, not egui: the same key the car will read.
    if let Some((action_idx, slot)) = *capture {
        if keys.just_pressed(KeyCode::Escape) {
            *capture = None;
        } else if keys.just_pressed(KeyCode::Backspace) {
            if let Some(a) = Action::ALL.get(action_idx) {
                input.bindings.set(*a, slot, None);
                input_changed = true;
            }
            *capture = None;
        } else if let Some(key) = keys.get_just_pressed().next() {
            if let Some(a) = Action::ALL.get(action_idx) {
                input.bindings.set(*a, slot, Some(*key));
                input_changed = true;
            }
            *capture = None;
        }
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(lang.pick("CONFIGURAZIONE", "SETTINGS"))
                .size(22.0)
                .strong()
                .color(egui::Color32::WHITE),
        );

        section(ui, lang.pick("SCHERMO", "DISPLAY"));
        video_changed |= video_block(ui, lang, video);
        hint(
            ui,
            lang.pick(
                "Se il gioco scatta, togli prima antialiasing, bloom e ombre: sono le tre voci più care.",
                "If the game stutters, drop anti-aliasing and shadows first: they cost the most.",
            ),
        );

        section(ui, lang.pick("TASTI", "KEYS"));
        hint(
            ui,
            lang.pick(
                "Clicca un tasto e premi il nuovo tasto. Backspace lo svuota, Esc annulla. Pausa, riavvio e schermo intero restano fissi.",
                "Click a key and press the new one. Backspace clears it, Esc cancels. Pause, restart and fullscreen stay fixed.",
            ),
        );
        ui.add_space(4.0);
        if ui
            .button(lang.pick("Ripristina i tasti", "Reset keys"))
            .clicked()
        {
            input.bindings = crate::input_settings::Bindings::default();
            input_changed = true;
            *capture = None;
        }
        ui.add_space(4.0);
        for (idx, act) in Action::ALL.into_iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_sized(
                    [130.0, 20.0],
                    egui::Label::new(
                        egui::RichText::new(action_label(act, lang))
                            .size(11.5)
                            .color(egui::Color32::from_rgb(170, 185, 205)),
                    ),
                );
                for slot in 0..3 {
                    let waiting = *capture == Some((idx, slot));
                    let label = if waiting {
                        "…".to_string()
                    } else {
                        key_label(input.bindings.key(act, slot))
                    };
                    let button = egui::Button::new(egui::RichText::new(label).size(11.0))
                        .min_size(egui::vec2(58.0, 22.0));
                    if ui.add(button).clicked() {
                        *capture = Some((idx, slot));
                    }
                }
            });
        }

        section(ui, lang.pick("PAD", "GAMEPAD"));
        let pad_text = if pads == 0 {
            lang.pick("Nessun pad collegato", "No gamepad connected")
        } else if pads == 1 {
            lang.pick("1 pad collegato", "1 gamepad connected")
        } else {
            lang.pick("2 o più pad collegati", "2 or more gamepads connected")
        };
        hint(ui, pad_text);
        input_changed |= ui
            .checkbox(
                &mut input.swap_triggers,
                lang.pick(
                    "Grilletto destro = freno (scambia gas e freno)",
                    "Right trigger = brake (swap throttle and brake)",
                ),
            )
            .changed();
        hint(
            ui,
            lang.pick(
                "Grilletto è una corsa, non un interruttore: la posizione comanda la velocità.",
                "The trigger is a travel, not a switch: its position sets the throttle.",
            ),
        );
        ui.add_space(4.0);

        let bar = |ui: &mut egui::Ui, label: &str, raw: f32, shaped: f32| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(label)
                        .size(11.0)
                        .color(egui::Color32::from_rgb(170, 185, 205)),
                );
                ui.add(
                    egui::ProgressBar::new(shaped)
                        .desired_width(150.0)
                        .text(format!("{:.0}%  ({raw:.2})", shaped * 100.0)),
                );
            });
        };
        let (gas_raw, brake_raw) = if input.swap_triggers {
            (raw_lt, raw_rt)
        } else {
            (raw_rt, raw_lt)
        };
        bar(
            ui,
            lang.pick("Gas", "Throttle"),
            gas_raw,
            input.shape(gas_raw),
        );
        bar(
            ui,
            lang.pick("Freno", "Brake"),
            brake_raw,
            input.shape(brake_raw),
        );

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(lang.pick("Inizio corsa", "Travel start"));
            if ui
                .add(
                    egui::Slider::new(&mut input.trigger_min, 0.0..=0.60)
                        .fixed_decimals(2)
                        .show_value(true),
                )
                .changed()
            {
                input_changed = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(lang.pick("Fondo corsa", "Travel end"));
            if ui
                .add(
                    egui::Slider::new(&mut input.trigger_max, 0.40..=1.0)
                        .fixed_decimals(2)
                        .show_value(true),
                )
                .changed()
            {
                input_changed = true;
            }
        });
        ui.horizontal(|ui| {
            ui.label(lang.pick("Curva", "Curve"));
            if ui
                .add(
                    egui::Slider::new(&mut input.curve, 0.5..=2.5)
                        .fixed_decimals(2)
                        .show_value(true),
                )
                .changed()
            {
                input_changed = true;
            }
        });
        if input.trigger_max - input.trigger_min < 0.05 {
            input.trigger_max = (input.trigger_min + 0.05).min(1.0);
            input_changed = true;
        }

        ui.horizontal(|ui| {
            if ui
                .button(lang.pick(
                    "Prendi il valore attuale come minimo",
                    "Take current value as minimum",
                ))
                .clicked()
            {
                input.trigger_min = raw_rt.clamp(0.0, 0.6);
                input_changed = true;
            }
            if ui
                .button(lang.pick("…come massimo", "…as maximum"))
                .clicked()
            {
                input.trigger_max = raw_rt.clamp(0.4, 1.0);
                input_changed = true;
            }
        });
        hint(
            ui,
            lang.pick(
                "Tieni premuto a fondo e poi rilascia: i due pulsanti imparano la corsa del tuo pad. Tastiera: solo acceso/spento.",
                "Hold the trigger fully, then release: the two buttons learn your pad's travel. Keyboard stays on/off.",
            ),
        );
        hint(
            ui,
            lang.pick(
                "Bottoni: RT gas · LT freno · D-pad o stick sx corsia · Nord scambio · stick dx camera · D-pad giù recupero · Start riavvio · Select pausa.",
                "Buttons: RT throttle · LT brake · D-pad or left stick lane · North swap · right stick camera · D-pad down recover · Start restart · Select pause.",
            ),
        );

        section(ui, lang.pick("AUDIO", "AUDIO"));
        ui.horizontal(|ui| {
            ui.label(lang.pick("Musica", "Music"));
            ui.add(egui::Slider::new(music, 0.0..=1.0).show_value(false));
        });
        ui.horizontal(|ui| {
            ui.label(lang.pick("Effetti", "Effects"));
            ui.add(egui::Slider::new(sfx, 0.0..=1.0).show_value(false));
        });

        section(ui, lang.pick("CERCHI", "RIMS"));
        ui.horizontal(|ui| {
            for style in RimStyle::ALL {
                if ui
                    .selectable_label(*rim == style, style.label(lang))
                    .on_hover_text(style.hint(lang))
                    .clicked()
                {
                    *rim = style;
                }
            }
        });

        ui.add_space(16.0);
        if ui
            .add_sized(
                [220.0, 38.0],
                egui::Button::new(
                    egui::RichText::new(lang.pick("INDIETRO", "BACK"))
                        .size(15.0)
                        .strong(),
                ),
            )
            .clicked()
        {
            action = Some("back");
        }
        ui.add_space(10.0);
    });

    if video_changed {
        video.save();
    }
    if input_changed {
        input.save();
    }
    action
}
