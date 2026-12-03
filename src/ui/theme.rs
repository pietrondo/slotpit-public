//! One global egui theme, applied once.
//!
//! Default egui looks like a desktop debugging tool: 11 px system font, grey
//! boxes, visible window chrome. A game needs the opposite, so this module swaps
//! in the bundled Exo2 face and a dark, flat, high-contrast widget style.

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

/// Bundled so the shipped exe has no external assets folder.
const EXO2: &[u8] = include_bytes!("../../assets/ui/Exo2.ttf");

pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(90, 225, 255);
pub const AMBER: egui::Color32 = egui::Color32::from_rgb(255, 200, 90);
pub const PANEL: egui::Color32 = egui::Color32::from_rgb(14, 19, 32);
pub const PANEL_HOVER: egui::Color32 = egui::Color32::from_rgb(26, 38, 62);

pub fn install_theme_system(mut contexts: EguiContexts, mut installed: Local<bool>) {
    if *installed {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "exo2".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(EXO2)),
    );
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        family.insert(0, "exo2".to_owned());
    }
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();

    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::new(15.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::new(16.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::new(12.0, egui::FontFamily::Proportional),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::new(28.0, egui::FontFamily::Proportional),
    );

    style.spacing.item_spacing = egui::vec2(10.0, 9.0);
    style.spacing.button_padding = egui::vec2(18.0, 10.0);

    let v = &mut style.visuals;
    v.dark_mode = true;
    v.panel_fill = egui::Color32::from_black_alpha(0);
    v.window_fill = PANEL;
    v.extreme_bg_color = egui::Color32::from_rgb(8, 11, 20);
    v.selection.bg_fill = ACCENT.gamma_multiply(0.35);
    v.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);

    // Flat game buttons: no outline, a filled body that lights up on hover.
    for (widget, fill) in [
        (&mut v.widgets.inactive, PANEL),
        (&mut v.widgets.hovered, PANEL_HOVER),
        (&mut v.widgets.active, egui::Color32::from_rgb(38, 58, 92)),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = egui::Stroke::NONE;
        widget.corner_radius = egui::CornerRadius::same(7);
        widget.fg_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(228, 236, 248));
    }
    v.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(7);

    ctx.set_style_of(egui::Theme::Dark, style);
    *installed = true;
}
