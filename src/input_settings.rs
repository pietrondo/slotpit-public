//! Analog input shaping and the rebindable driving keys.
//!
//! A pad trigger is a real axis, so partial pressure should mean partial throttle;
//! a keyboard key is on or off by nature and stays that way. Bindings are stored
//! here too because they are the other half of "how the car reads the player".

use bevy::prelude::*;

use crate::app_data_dir;

/// Actions the player can rebind. System keys (pause, fullscreen, music, beads,
/// restart) stay fixed on purpose: they must work even with broken bindings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Throttle,
    Brake,
    LaneLeft,
    LaneRight,
    Swap,
    Camera,
    Reset,
}

impl Action {
    pub const ALL: [Action; 7] = [
        Action::Throttle,
        Action::Brake,
        Action::LaneLeft,
        Action::LaneRight,
        Action::Swap,
        Action::Camera,
        Action::Reset,
    ];

    pub fn slug(self) -> &'static str {
        match self {
            Action::Throttle => "throttle",
            Action::Brake => "brake",
            Action::LaneLeft => "lane_left",
            Action::LaneRight => "lane_right",
            Action::Swap => "swap",
            Action::Camera => "camera",
            Action::Reset => "reset",
        }
    }

    fn from_slug(slug: &str) -> Option<Action> {
        Action::ALL.into_iter().find(|a| a.slug() == slug)
    }
}

/// Three slots per action: the defaults keep both the keyboard layout and the
/// arrow keys working, and a slot can be emptied when the player wants one key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bindings {
    keys: [[Option<KeyCode>; 3]; Action::ALL.len()],
}

impl Default for Bindings {
    fn default() -> Self {
        let mut keys = [[None; 3]; Action::ALL.len()];
        let defaults: [(Action, [Option<KeyCode>; 3]); 7] = [
            (
                Action::Throttle,
                [Some(KeyCode::Space), Some(KeyCode::KeyW), Some(KeyCode::ArrowUp)],
            ),
            (
                Action::Brake,
                [
                    Some(KeyCode::ShiftLeft),
                    Some(KeyCode::KeyS),
                    Some(KeyCode::ArrowDown),
                ],
            ),
            (
                Action::LaneLeft,
                [Some(KeyCode::KeyA), Some(KeyCode::ArrowLeft), None],
            ),
            (
                Action::LaneRight,
                [Some(KeyCode::KeyD), Some(KeyCode::ArrowRight), None],
            ),
            (Action::Swap, [Some(KeyCode::KeyE), Some(KeyCode::KeyQ), None]),
            (Action::Camera, [Some(KeyCode::KeyC), None, None]),
            (Action::Reset, [Some(KeyCode::KeyR), None, None]),
        ];
        for (action, slots) in defaults {
            keys[action as usize] = slots;
        }
        Self { keys }
    }
}

impl Bindings {
    pub fn key(&self, action: Action, slot: usize) -> Option<KeyCode> {
        self.keys[action as usize][slot]
    }

    pub fn set(&mut self, action: Action, slot: usize, key: Option<KeyCode>) {
        self.keys[action as usize][slot] = key;
    }

    pub fn pressed(&self, input: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.keys[action as usize]
            .iter()
            .flatten()
            .any(|key| input.pressed(*key))
    }

    pub fn just_pressed(&self, input: &ButtonInput<KeyCode>, action: Action) -> bool {
        self.keys[action as usize]
            .iter()
            .flatten()
            .any(|key| input.just_pressed(*key))
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct InputSettings {
    /// Raw trigger value that means "released". Absorbs a pad that does not rest at 0.
    pub trigger_min: f32,
    /// Raw trigger value that means "fully pressed".
    pub trigger_max: f32,
    /// >1 makes the first part of the travel finer, <1 makes it more aggressive.
    pub curve: f32,
    /// Right trigger brakes and left accelerates, for two-hand drivers.
    pub swap_triggers: bool,
    pub bindings: Bindings,
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            trigger_min: 0.06,
            trigger_max: 0.94,
            curve: 1.0,
            swap_triggers: false,
            bindings: Bindings::default(),
        }
    }
}

fn settings_path() -> std::path::PathBuf {
    app_data_dir().join("input.txt")
}

impl InputSettings {
    pub fn load() -> Self {
        Self::load_from(&settings_path())
    }

    fn load_from(path: &std::path::Path) -> Self {
        let mut out = Self::default();
        let Ok(text) = std::fs::read_to_string(path) else {
            return out;
        };
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            let (Some(key), Some(value)) = (parts.next(), parts.next()) else {
                continue;
            };
            // key.<action>.<slot> <name|none>
            if let Some(rest) = key.strip_prefix("key.") {
                if let Some((slug, slot)) = rest.rsplit_once('.')
                    && let (Some(action), Ok(slot)) =
                        (Action::from_slug(slug), slot.parse::<usize>())
                    && slot < 3
                {
                    out.bindings.set(action, slot, key_from_name(value));
                }
                continue;
            }
            if key == "swap_triggers" {
                out.swap_triggers = value == "1";
                continue;
            }
            let Ok(value) = value.parse::<f32>() else {
                continue;
            };
            match key {
                "trigger_min" => out.trigger_min = value.clamp(0.0, 0.9),
                "trigger_max" => out.trigger_max = value.clamp(0.1, 1.0),
                "curve" => out.curve = value.clamp(0.4, 3.0),
                _ => {}
            }
        }
        // A save where min >= max would divide by zero below.
        if out.trigger_max - out.trigger_min < 0.05 {
            out.trigger_min = Self::default().trigger_min;
            out.trigger_max = Self::default().trigger_max;
        }
        out
    }

    pub fn save(&self) {
        self.save_to(&settings_path());
    }

    fn save_to(&self, path: &std::path::Path) {
        let mut text = format!(
            "trigger_min {:.3}\ntrigger_max {:.3}\ncurve {:.2}\nswap_triggers {}\n",
            self.trigger_min,
            self.trigger_max,
            self.curve,
            u8::from(self.swap_triggers)
        );
        for action in Action::ALL {
            for slot in 0..3 {
                let name = self
                    .bindings
                    .key(action, slot)
                    .map(key_name)
                    .unwrap_or_else(|| "none".to_string());
                text.push_str(&format!("key.{}.{} {}\n", action.slug(), slot, name));
            }
        }
        let _ = std::fs::create_dir_all(app_data_dir());
        crate::storage::write_atomic(path, text.as_bytes());
    }

    /// Maps a raw axis value to 0..1 through the calibrated travel and the curve.
    pub fn shape(&self, raw: f32) -> f32 {
        let span = (self.trigger_max - self.trigger_min).max(0.05);
        let t = ((raw - self.trigger_min) / span).clamp(0.0, 1.0);
        t.powf(self.curve)
    }
}

/// Keys the binding save understands. `KeyCode` has no stable numeric id, so the
/// name is its debug form and this list is the parser.
const KEYS: &[KeyCode] = &[
    KeyCode::KeyA,
    KeyCode::KeyB,
    KeyCode::KeyC,
    KeyCode::KeyD,
    KeyCode::KeyE,
    KeyCode::KeyF,
    KeyCode::KeyG,
    KeyCode::KeyH,
    KeyCode::KeyI,
    KeyCode::KeyJ,
    KeyCode::KeyK,
    KeyCode::KeyL,
    KeyCode::KeyM,
    KeyCode::KeyN,
    KeyCode::KeyO,
    KeyCode::KeyP,
    KeyCode::KeyQ,
    KeyCode::KeyR,
    KeyCode::KeyS,
    KeyCode::KeyT,
    KeyCode::KeyU,
    KeyCode::KeyV,
    KeyCode::KeyW,
    KeyCode::KeyX,
    KeyCode::KeyY,
    KeyCode::KeyZ,
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Space,
    KeyCode::Enter,
    KeyCode::Tab,
    KeyCode::Backspace,
    KeyCode::ShiftLeft,
    KeyCode::ShiftRight,
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::AltLeft,
    KeyCode::AltRight,
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::Comma,
    KeyCode::Period,
    KeyCode::Minus,
    KeyCode::Equal,
];

fn key_name(key: KeyCode) -> String {
    format!("{key:?}")
}

/// Short label for the settings page, where "KeyA" and "Digit1" are noise.
pub fn key_label(key: Option<KeyCode>) -> String {
    let Some(key) = key else {
        return "—".to_string();
    };
    let label = match key {
        KeyCode::Space => "Spazio",
        KeyCode::Enter => "Invio",
        KeyCode::Tab => "Tab",
        KeyCode::Backspace => "⌫",
        KeyCode::ShiftLeft | KeyCode::ShiftRight => "Shift",
        KeyCode::ControlLeft | KeyCode::ControlRight => "Ctrl",
        KeyCode::AltLeft | KeyCode::AltRight => "Alt",
        KeyCode::ArrowUp => "Su",
        KeyCode::ArrowDown => "Giù",
        KeyCode::ArrowLeft => "Sx",
        KeyCode::ArrowRight => "Dx",
        KeyCode::Comma => ",",
        KeyCode::Period => ".",
        KeyCode::Minus => "-",
        KeyCode::Equal => "=",
        other => return key_name(other).trim_start_matches("Key").trim_start_matches("Digit").to_string(),
    };
    label.to_string()
}

fn key_from_name(name: &str) -> Option<KeyCode> {
    if name == "none" {
        return None;
    }
    KEYS.iter()
        .copied()
        .find(|key| format!("{key:?}") == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn travel_is_respected() {
        let s = InputSettings::default();
        assert_eq!(s.shape(0.0), 0.0);
        assert_eq!(s.shape(s.trigger_min), 0.0);
        assert!((s.shape(s.trigger_max) - 1.0).abs() < 1e-6);
        assert!((s.shape(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn halfway_is_halfway_then_curved() {
        let mut s = InputSettings {
            trigger_min: 0.0,
            trigger_max: 1.0,
            curve: 1.0,
            ..InputSettings::default()
        };
        assert!((s.shape(0.5) - 0.5).abs() < 1e-6);
        // A curve above 1 softens the first part of the travel.
        s.curve = 2.0;
        assert!(s.shape(0.5) < 0.3);
    }

    #[test]
    fn a_narrow_band_still_spans_the_whole_range() {
        let s = InputSettings {
            trigger_min: 0.40,
            trigger_max: 0.60,
            curve: 1.0,
            ..InputSettings::default()
        };
        assert_eq!(s.shape(0.40), 0.0);
        assert!((s.shape(0.50) - 0.5).abs() < 1e-6);
        assert!((s.shape(0.60) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn bindings_survive_a_round_trip() {
        let path = std::env::temp_dir().join("slotpit_input_roundtrip.txt");
        let mut saved = InputSettings {
            swap_triggers: true,
            trigger_min: 0.11,
            ..InputSettings::default()
        };
        saved.bindings.set(Action::Throttle, 0, Some(KeyCode::KeyJ));
        saved.bindings.set(Action::LaneLeft, 1, None);

        saved.save_to(&path);
        let loaded = InputSettings::load_from(&path);

        assert!(loaded.swap_triggers);
        assert!((loaded.trigger_min - 0.11).abs() < 1e-3);
        assert_eq!(
            loaded.bindings.key(Action::Throttle, 0),
            Some(KeyCode::KeyJ)
        );
        assert_eq!(loaded.bindings.key(Action::LaneLeft, 1), None);
        assert_eq!(loaded.bindings, saved.bindings);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn pressing_any_slot_counts() {
        let bindings = Bindings::default();
        let mut input = ButtonInput::<KeyCode>::default();
        input.press(KeyCode::ArrowUp);
        assert!(bindings.pressed(&input, Action::Throttle));
        assert!(!bindings.pressed(&input, Action::Brake));
    }
}
