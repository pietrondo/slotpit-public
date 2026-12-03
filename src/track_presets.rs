//! Every circuit layout: the enum, its names and the control points.

/// Built-in track layouts with varying elevation, cornering difficulty, and speeds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TrackPreset {
    #[default]
    FigureEightOverpass,
    TechnicalGrandPrix,
    HighSpeedOval,
    NeonHarborStreet,
    AlpineMountainPass,
    ArdennesEnduranceGp,
    CoastalHairpin,
    DesertLoop,
    NightCitySprint,
    CorkscrewRidge,
    BlindHairpin,
    TwinLoop,
    VertigoLoop,
    CanyonJump,
    TempleOfSpeed,
    CraterRim,
    NeonSunset,
    VaporwaveBay,
    SunsetStrip,
    GridZero,
    ChromeSpeedway,
    NeonCauseway,
    MidnightMile,
    VortexLeap,
    SkylineGauntlet,
    SunsetOval,
    NeonSpiral,
    CoastlineMarathon,
    NeonAutodrome,
    HyperloopMile,
    HarborSprint,
    DuneRidge,
    NeonArena,
    CoastlineUltra,
    GrandTour,
    SerpentineRun,
    NeonSerpentine,
    GravelRush,
    WetHarbor,
    AlpineClimb,
    GlacierSprint,
    Velodrome,
    Parabolica,
}

#[path = "track_curves.rs"]
mod track_curves;

#[path = "track_curves_long.rs"]
mod track_curves_long;

#[path = "track_curves_extra.rs"]
mod track_curves_extra;

#[path = "track_curves_serpentine.rs"]
mod track_curves_serpentine;

#[path = "track_curves_ground.rs"]
mod track_curves_ground;

#[path = "track_curves_banked.rs"]
mod track_curves_banked;

impl TrackPreset {
    /// Every circuit, ordered by difficulty (easy first): the menus show this order.
    pub const ALL: [TrackPreset; 43] = [
        TrackPreset::HighSpeedOval,
        TrackPreset::DesertLoop,
        TrackPreset::ChromeSpeedway,
        TrackPreset::SunsetStrip,
        TrackPreset::TempleOfSpeed,
        TrackPreset::NeonSunset,
        TrackPreset::NeonCauseway,
        TrackPreset::SunsetOval,
        TrackPreset::NeonArena,
        TrackPreset::FigureEightOverpass,
        TrackPreset::NeonHarborStreet,
        TrackPreset::AlpineMountainPass,
        TrackPreset::ArdennesEnduranceGp,
        TrackPreset::CoastalHairpin,
        TrackPreset::TwinLoop,
        TrackPreset::CraterRim,
        TrackPreset::VaporwaveBay,
        TrackPreset::MidnightMile,
        TrackPreset::CoastlineMarathon,
        TrackPreset::NeonAutodrome,
        TrackPreset::HarborSprint,
        TrackPreset::CoastlineUltra,
        TrackPreset::NeonSerpentine,
        TrackPreset::GrandTour,
        TrackPreset::GravelRush,
        TrackPreset::WetHarbor,
        TrackPreset::TechnicalGrandPrix,
        TrackPreset::NightCitySprint,
        TrackPreset::CorkscrewRidge,
        TrackPreset::BlindHairpin,
        TrackPreset::VertigoLoop,
        TrackPreset::CanyonJump,
        TrackPreset::GridZero,
        TrackPreset::VortexLeap,
        TrackPreset::SkylineGauntlet,
        TrackPreset::NeonSpiral,
        TrackPreset::HyperloopMile,
        TrackPreset::DuneRidge,
        TrackPreset::SerpentineRun,
        TrackPreset::AlpineClimb,
        TrackPreset::GlacierSprint,
        TrackPreset::Velodrome,
        TrackPreset::Parabolica,
    ];

    /// Tracks used by the 6-round GP championship (the career set).
    pub const GP_TRACKS: [TrackPreset; 6] = [
        TrackPreset::FigureEightOverpass,
        TrackPreset::TechnicalGrandPrix,
        TrackPreset::HighSpeedOval,
        TrackPreset::NeonHarborStreet,
        TrackPreset::AlpineMountainPass,
        TrackPreset::ArdennesEnduranceGp,
    ];

    /// 1 = flowing and fast, 2 = mixed, 3 = technical, jumps or vertical loops.
    pub fn difficulty(self) -> u8 {
        match self {
            TrackPreset::HighSpeedOval
            | TrackPreset::DesertLoop
            | TrackPreset::ChromeSpeedway
            | TrackPreset::SunsetStrip
            | TrackPreset::TempleOfSpeed
            | TrackPreset::NeonSunset
            | TrackPreset::NeonCauseway
            | TrackPreset::SunsetOval
            | TrackPreset::NeonArena => 1,
            TrackPreset::FigureEightOverpass
            | TrackPreset::NeonHarborStreet
            | TrackPreset::AlpineMountainPass
            | TrackPreset::ArdennesEnduranceGp
            | TrackPreset::CoastalHairpin
            | TrackPreset::TwinLoop
            | TrackPreset::CraterRim
            | TrackPreset::VaporwaveBay
            | TrackPreset::MidnightMile
            | TrackPreset::CoastlineMarathon
            | TrackPreset::NeonAutodrome
            | TrackPreset::HarborSprint
            | TrackPreset::CoastlineUltra
            | TrackPreset::NeonSerpentine
            | TrackPreset::GravelRush
            | TrackPreset::WetHarbor
            | TrackPreset::GrandTour => 2,
            _ => 3,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            TrackPreset::FigureEightOverpass => "Figure-8 Overpass (Classic)",
            TrackPreset::TechnicalGrandPrix => "Technical Grand Prix",
            TrackPreset::HighSpeedOval => "High-Speed Banked Oval",
            TrackPreset::NeonHarborStreet => "Neon Harbor Street Circuit",
            TrackPreset::AlpineMountainPass => "Alpine Mountain Pass (Hillclimb)",
            TrackPreset::ArdennesEnduranceGp => "Ardennes Endurance GP",
            TrackPreset::CoastalHairpin => "Coastal Hairpin (Seaside)",
            TrackPreset::DesertLoop => "Desert Loop (Dust Bowl)",
            TrackPreset::NightCitySprint => "Night City Sprint (Neon)",
            TrackPreset::CorkscrewRidge => "Corkscrew Ridge (Blind Crest)",
            TrackPreset::BlindHairpin => "Blind Hairpin (Cliffside)",
            TrackPreset::TwinLoop => "Twin Loop (X-Cup)",
            TrackPreset::VertigoLoop => "Vertigo Loop (Double Vertical)",
            TrackPreset::CanyonJump => "Canyon Jump (Airborne)",
            TrackPreset::TempleOfSpeed => "Temple of Speed (Monza)",
            TrackPreset::CraterRim => "Crater Rim (Jump Bowl)",
            TrackPreset::NeonSunset => "Neon Sunset (Sweeper)",
            TrackPreset::VaporwaveBay => "Vaporwave Bay (Rolling)",
            TrackPreset::SunsetStrip => "Sunset Strip (Boulevard)",
            TrackPreset::GridZero => "Grid Zero (Technical)",
            TrackPreset::ChromeSpeedway => "Chrome Speedway (Oval)",
            TrackPreset::NeonCauseway => "Neon Causeway (Bridge)",
            TrackPreset::MidnightMile => "Midnight Mile (Esses)",
            TrackPreset::VortexLeap => "Vortex Leap (Loop & Jump)",
            TrackPreset::SkylineGauntlet => "Skyline Gauntlet (Jump & Loop)",
            TrackPreset::SunsetOval => "Sunset Oval (Easy)",
            TrackPreset::NeonSpiral => "Neon Spiral (Spiral & Loop)",
            TrackPreset::CoastlineMarathon => "Coastline Marathon (Long)",
            TrackPreset::NeonAutodrome => "Neon Autodrome (Long & Fast)",
            TrackPreset::HyperloopMile => "Hyperloop Mile (Jump & Loop)",
            TrackPreset::HarborSprint => "Harbor Sprint (Docks)",
            TrackPreset::DuneRidge => "Dune Ridge (Crests)",
            TrackPreset::NeonArena => "Neon Arena (Banked)",
            TrackPreset::CoastlineUltra => "Coastline Ultra (Very Long)",
            TrackPreset::GrandTour => "Grand Tour (Longest)",
            TrackPreset::SerpentineRun => "Serpentine Run (Snake)",
            TrackPreset::NeonSerpentine => "Neon Serpentine (Waves)",
            TrackPreset::GravelRush => "Gravel Rush (Dirt)",
            TrackPreset::WetHarbor => "Wet Harbor (Damp)",
            TrackPreset::AlpineClimb => "Alpine Climb (Uphill)",
            TrackPreset::GlacierSprint => "Glacier Sprint (Ice)",
            TrackPreset::Velodrome => "Velodrome (Parabolica)",
            TrackPreset::Parabolica => "Neon Parabolica (High Bank)",
        }
    }

    /// Circuits whose wide corners lean far enough that the turn needs speed.
    pub fn banked(self) -> bool {
        matches!(self, TrackPreset::Velodrome | TrackPreset::Parabolica)
    }

    /// Ground under the cars: only a few circuits leave the tarmac.
    pub fn surface(self) -> crate::surface::TrackSurface {
        use crate::surface::TrackSurface;
        match self {
            TrackPreset::DesertLoop
            | TrackPreset::DuneRidge
            | TrackPreset::GravelRush => TrackSurface::Gravel,
            TrackPreset::NeonHarborStreet | TrackPreset::HarborSprint | TrackPreset::WetHarbor => {
                TrackSurface::Damp
            }
            TrackPreset::GlacierSprint => TrackSurface::Ice,
            _ => TrackSurface::Tarmac,
        }
    }
}

