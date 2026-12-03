//! Ground under the cars: tarmac is the default, gravel, damp and ice change grip.

use bevy::prelude::*;

use crate::UiLanguage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrackSurface {
    #[default]
    Tarmac,
    Gravel,
    Damp,
    Ice,
}

impl TrackSurface {
    /// Tyre grip multiplier: the number the physics multiplies `grip_coeff` by.
    pub fn grip(self) -> f32 {
        match self {
            TrackSurface::Tarmac => 1.0,
            TrackSurface::Gravel => 0.78,
            TrackSurface::Damp => 0.88,
            TrackSurface::Ice => 0.58,
        }
    }

    /// Extra rolling drag: loose ground slows the car even when it is straight.
    pub fn rolling_drag(self) -> f32 {
        match self {
            TrackSurface::Tarmac => 0.0,
            TrackSurface::Gravel => 0.055,
            TrackSurface::Damp => 0.018,
            TrackSurface::Ice => 0.010,
        }
    }

    pub fn label(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (TrackSurface::Tarmac, UiLanguage::Italian) => "Asfalto",
            (TrackSurface::Tarmac, UiLanguage::English) => "Tarmac",
            (TrackSurface::Gravel, UiLanguage::Italian) => "Sterrato",
            (TrackSurface::Gravel, UiLanguage::English) => "Gravel",
            (TrackSurface::Damp, UiLanguage::Italian) => "Bagnato",
            (TrackSurface::Damp, UiLanguage::English) => "Damp",
            (TrackSurface::Ice, UiLanguage::Italian) => "Ghiaccio",
            (TrackSurface::Ice, UiLanguage::English) => "Ice",
        }
    }

    /// Deck colour and roughness: gravel is warm and matte, ice is pale and glossy.
    pub fn deck(self) -> (Color, f32) {
        match self {
            TrackSurface::Tarmac => (Color::srgb(0.11, 0.125, 0.16), 0.62),
            TrackSurface::Gravel => (Color::srgb(0.30, 0.24, 0.16), 0.92),
            TrackSurface::Damp => (Color::srgb(0.09, 0.12, 0.15), 0.35),
            TrackSurface::Ice => (Color::srgb(0.36, 0.44, 0.52), 0.16),
        }
    }
}
