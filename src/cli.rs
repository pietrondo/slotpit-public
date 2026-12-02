//! Command-line overrides used by the screenshot helpers: they pick a menu page,
//! a car class, a track and a rim style without touching the saved setup.

use bevy::prelude::*;

use crate::car::{CarClass, RimStyle};
use crate::track::TrackPreset;
use crate::{MenuPage, RaceConfig, UiLanguage};

/// `--rim=Star` previews a wheel design straight from the command line: the studio
/// picker is the normal way, but this makes a design easy to screenshot.
pub(crate) fn apply_cli_overrides(mut config: ResMut<RaceConfig>, mut page: ResMut<MenuPage>) {
    for arg in std::env::args() {
        match arg.as_str() {
            "--page=options" => *page = MenuPage::Options,
            "--page=mode" => *page = MenuPage::Mode,
            "--page=car" => *page = MenuPage::Car,
            "--page=track" => *page = MenuPage::Track,
            "--page=setup" => *page = MenuPage::Setup,
            _ => {}
        }
    }
    for arg in std::env::args() {
        let Some(value) = arg.strip_prefix("--rim=") else {
            continue;
        };
        if let Some(style) = RimStyle::ALL.iter().find(|s| {
            s.label(UiLanguage::English).eq_ignore_ascii_case(value)
                || format!("{s:?}").eq_ignore_ascii_case(value)
        }) {
            config.rim_style = *style;
        }
    }
    // `--car=Custom` and `--track=HarborSprint` are screenshot helpers for the new
    // catalogue entries, matched by debug name or by label.
    for arg in std::env::args() {
        if let Some(value) = arg.strip_prefix("--car=")
            && let Some(class) = CarClass::ALL.iter().find(|c| {
                format!("{c:?}").eq_ignore_ascii_case(value) || c.label().eq_ignore_ascii_case(value)
            })
        {
            config.player_car_class = *class;
            config.livery = class.signature_livery();
        }
        if let Some(value) = arg.strip_prefix("--track=")
            && let Some(preset) = TrackPreset::ALL.iter().find(|p| {
                format!("{p:?}").eq_ignore_ascii_case(value)
                    || p.display_name().to_lowercase().contains(&value.to_lowercase())
            })
        {
            config.track_preset = *preset;
        }
    }
}
