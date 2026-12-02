mod backdrop;
mod hud;
mod hud_widgets;
mod menu;
mod minimap;
pub(crate) use minimap::TrackMapCache;
mod race_extra;
pub mod theme;
mod menu_flow;
mod options_page;

pub use hud::hud_ui_system;
pub use menu::setup_menu_ui_system;
pub use race_extra::pause_overlay_system;
pub use theme::install_theme_system;
pub use menu_flow::{flow_screen, FlowAction};
pub use options_page::options_screen;
pub use options_page::video_block;


use crate::UiLanguage;

fn format_lap_time(secs: f32) -> String {
    let ms = (secs.max(0.0) * 1000.0).round() as u64;
    format!(
        "{:02}:{:02}.{:03}",
        ms / 60_000,
        (ms / 1000) % 60,
        ms % 1000
    )
}


