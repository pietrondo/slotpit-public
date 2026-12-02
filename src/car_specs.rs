//! Car classes, tyres, motors and liveries: the data every other module reads.

use bevy::prelude::*;

use crate::car::CarPhysics;
use crate::UiLanguage;

/// Distinct 1:32 slot car competition classes with unique silhouettes and physics traits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarClass {
    #[default]
    Gt3Pro,
    Lmp1Prototype,
    GroupCLegend,
    HypercarConcept,
    RallyRaid,
    ClassicF1,
    StockCar,
    CanAm,
    HotRod,
    GroupBRally,
    TransAm,
    Group5,
    SuperGt,
    Lmp2,
    Rally4Wd,
    Custom,
}

impl CarClass {
    /// Signature paint scheme: the studio preview and the picker use it so each class
    /// reads as its own car instead of 16 copies of the same orange.
    pub fn signature_livery(self) -> Livery {
        let rgb = |r: u8, g: u8, b: u8| [r, g, b];
        let (body, accent, rim) = match self {
            CarClass::Gt3Pro => (rgb(232, 36, 40), rgb(245, 245, 250), rgb(205, 212, 224)),
            CarClass::Lmp1Prototype => (rgb(26, 92, 220), rgb(80, 220, 255), rgb(40, 44, 52)),
            CarClass::Lmp2 => (rgb(0, 168, 158), rgb(198, 255, 70), rgb(205, 212, 224)),
            CarClass::GroupCLegend => (rgb(188, 194, 204), rgb(232, 172, 62), rgb(222, 172, 70)),
            CarClass::HypercarConcept => (rgb(198, 28, 140), rgb(70, 230, 255), rgb(40, 44, 52)),
            CarClass::SuperGt => (rgb(250, 200, 30), rgb(220, 40, 50), rgb(40, 44, 52)),
            CarClass::CanAm => (rgb(118, 60, 200), rgb(255, 140, 40), rgb(205, 212, 224)),
            CarClass::TransAm => (rgb(235, 235, 240), rgb(40, 80, 200), rgb(205, 212, 224)),
            CarClass::StockCar => (rgb(240, 110, 20), rgb(30, 30, 34), rgb(205, 212, 224)),
            CarClass::HotRod => (rgb(40, 40, 44), rgb(230, 50, 40), rgb(235, 238, 242)),
            CarClass::GroupBRally => (rgb(240, 240, 245), rgb(40, 170, 80), rgb(240, 240, 245)),
            CarClass::Group5 => (rgb(30, 140, 80), rgb(250, 210, 50), rgb(205, 212, 224)),
            CarClass::RallyRaid => (rgb(210, 170, 110), rgb(30, 32, 36), rgb(40, 44, 52)),
            CarClass::Rally4Wd => (rgb(40, 110, 200), rgb(240, 240, 245), rgb(222, 172, 70)),
            CarClass::ClassicF1 => (rgb(20, 110, 60), rgb(240, 230, 190), rgb(205, 212, 224)),
            CarClass::Custom => {
                let default = Livery::default();
                (default.body, default.accent, default.rim)
            }
        };
        Livery { body, accent, rim }
    }

    pub const COUNT: usize = 16;
    pub const ALL: [CarClass; CarClass::COUNT] = [
        CarClass::Gt3Pro,
        CarClass::Lmp1Prototype,
        CarClass::GroupCLegend,
        CarClass::HypercarConcept,
        CarClass::RallyRaid,
        CarClass::ClassicF1,
        CarClass::StockCar,
        CarClass::CanAm,
        CarClass::HotRod,
        CarClass::GroupBRally,
        CarClass::TransAm,
        CarClass::Group5,
        CarClass::SuperGt,
        CarClass::Lmp2,
        CarClass::Rally4Wd,
        CarClass::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CarClass::Gt3Pro => "GT3 Pro",
            CarClass::Lmp1Prototype => "LMP1",
            CarClass::GroupCLegend => "Group C",
            CarClass::HypercarConcept => "Hypercar",
            CarClass::RallyRaid => "Rally Raid",
            CarClass::ClassicF1 => "Classic F1",
            CarClass::StockCar => "Stock Car",
            CarClass::CanAm => "Can-Am",
            CarClass::HotRod => "Hot Rod",
            CarClass::GroupBRally => "Group B",
            CarClass::TransAm => "Trans-Am",
            CarClass::Group5 => "Group 5",
            CarClass::SuperGt => "Super GT",
            CarClass::Lmp2 => "LMP2",
            CarClass::Rally4Wd => "Rally 4WD",
            CarClass::Custom => "La mia auto",
        }
    }

    /// Stable index for per-model setup arrays.
    pub fn index(self) -> usize {
        match self {
            CarClass::Gt3Pro => 0,
            CarClass::Lmp1Prototype => 1,
            CarClass::GroupCLegend => 2,
            CarClass::HypercarConcept => 3,
            CarClass::RallyRaid => 4,
            CarClass::ClassicF1 => 5,
            CarClass::StockCar => 6,
            CarClass::CanAm => 7,
            CarClass::HotRod => 8,
            CarClass::GroupBRally => 9,
            CarClass::TransAm => 10,
            CarClass::Group5 => 11,
            CarClass::SuperGt => 12,
            CarClass::Lmp2 => 13,
            CarClass::Rally4Wd => 14,
            CarClass::Custom => 15,
        }
    }

    pub fn summary(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (CarClass::Gt3Pro, UiLanguage::Italian) => "Equilibrata e permissiva sui cordoli",
            (CarClass::Gt3Pro, UiLanguage::English) => "Balanced endurance chassis, forgiving over curbs",
            (CarClass::Lmp1Prototype, UiLanguage::Italian) => "Leggera, massimo carico magnetico in curva",
            (CarClass::Lmp1Prototype, UiLanguage::English) => "Ultra-lightweight with maximum cornering downforce",
            (CarClass::GroupCLegend, UiLanguage::Italian) => "Motore esplosivo sul dritto, derapate lunghe",
            (CarClass::GroupCLegend, UiLanguage::English) => "Brutal straight-line punch, classic powerslides",
            (CarClass::HypercarConcept, UiLanguage::Italian) => "Scatto rapido e grande stabilità aerodinamica",
            (CarClass::HypercarConcept, UiLanguage::English) => "Rapid acceleration with strong aero stability",
            (CarClass::RallyRaid, UiLanguage::Italian) => "Alta e morbidissima: perdona i cordoli",
            (CarClass::RallyRaid, UiLanguage::English) => "Tall and soft, very forgiving over curbs",
            (CarClass::ClassicF1, UiLanguage::Italian) => "Leggerissima e nervosa: guida di fino",
            (CarClass::ClassicF1, UiLanguage::English) => "Featherweight and twitchy, rewards finesse",
            (CarClass::StockCar, UiLanguage::Italian) => "Pesante e piantata, curve pulite",
            (CarClass::StockCar, UiLanguage::English) => "Heavy and planted, clean cornering",
            (CarClass::CanAm, UiLanguage::Italian) => "Ala enorme, leggerissima e nervosa",
            (CarClass::CanAm, UiLanguage::English) => "Huge wing, featherweight, very nervous",
            (CarClass::HotRod, UiLanguage::Italian) => "Motore a vista, ruote scoperte, sovrasterzo",
            (CarClass::HotRod, UiLanguage::English) => "Exposed engine, open wheels, tail-happy",
            (CarClass::GroupBRally, UiLanguage::Italian) => "Trazione e fango: larghissima e stabile",
            (CarClass::GroupBRally, UiLanguage::English) => "Grip and mud: very wide and stable",
            (CarClass::TransAm, UiLanguage::Italian) => "Muscle car larga: coppia e sovrasterzo",
            (CarClass::TransAm, UiLanguage::English) => "Wide muscle car: torque and oversteer",
            (CarClass::Group5, UiLanguage::Italian) => "Cuneo turbo con alettone enorme",
            (CarClass::Group5, UiLanguage::English) => "Turbo wedge with a huge wing",
            (CarClass::SuperGt, UiLanguage::Italian) => "GT500 larga e pesante, molta deportanza",
            (CarClass::SuperGt, UiLanguage::English) => "Wide, heavy GT500 with a lot of downforce",
            (CarClass::Lmp2, UiLanguage::Italian) => "Prototipo leggero ma senza l'ala del LMP1",
            (CarClass::Lmp2, UiLanguage::English) => "Light prototype, without the LMP1 wing",
            (CarClass::Rally4Wd, UiLanguage::Italian) => "Trazione integrale moderna, stabile sul misto",
            (CarClass::Rally4Wd, UiLanguage::English) => "Modern four-wheel drive, stable on mixed ground",
            (CarClass::Custom, UiLanguage::Italian) => "La assembli tu: telaio, motore, gomme e ali",
            (CarClass::Custom, UiLanguage::English) => "You assemble it: chassis, motor, tyres and wings",
        }
    }

    /// Cars with a front wing (Rally Raid and Stock Car run without one).
    pub fn has_front_wing(self) -> bool {
        !matches!(self, CarClass::RallyRaid | CarClass::StockCar | CarClass::HotRod | CarClass::TransAm)
    }

    pub fn physics_preset(self) -> CarPhysics {
        match self {
            CarClass::Gt3Pro => CarPhysics::default(),
            CarClass::Lmp1Prototype => CarPhysics {
                mass: 0.105,
                max_motor_force: 4.35,
                grip_coeff: 1.40,
                magnet_downforce: 4.10,
                drag_coeff: 0.0038,
                aero_downforce_max: 0.0040,
                aero_drag_max: 0.0007,
                aero_front_downforce_max: 0.0012,
                ..CarPhysics::default()
            },
            CarClass::GroupCLegend => CarPhysics {
                mass: 0.125,
                max_motor_force: 4.55,
                grip_coeff: 1.24,
                magnet_downforce: 3.35,
                drag_coeff: 0.0040,
                aero_downforce_max: 0.0018,
                aero_drag_max: 0.0008,
                aero_front_downforce_max: 0.0006,
                ..CarPhysics::default()
            },
            CarClass::HypercarConcept => CarPhysics {
                mass: 0.112,
                max_motor_force: 4.50,
                grip_coeff: 1.36,
                magnet_downforce: 3.85,
                drag_coeff: 0.0039,
                aero_downforce_max: 0.0032,
                aero_drag_max: 0.0007,
                aero_front_downforce_max: 0.0010,
                ..CarPhysics::default()
            },
            CarClass::RallyRaid => CarPhysics {
                mass: 0.135,
                max_motor_force: 4.10,
                grip_coeff: 1.45,
                magnet_downforce: 4.20,
                drag_coeff: 0.0045,
                aero_downforce_max: 0.0014,
                aero_drag_max: 0.0010,
                aero_front_downforce_max: 0.0,
                ..CarPhysics::default()
            },
            CarClass::ClassicF1 => CarPhysics {
                mass: 0.095,
                max_motor_force: 4.70,
                grip_coeff: 1.20,
                magnet_downforce: 3.20,
                drag_coeff: 0.0036,
                aero_downforce_max: 0.0016,
                aero_drag_max: 0.0005,
                aero_front_downforce_max: 0.0005,
                ..CarPhysics::default()
            },
            CarClass::StockCar => CarPhysics {
                mass: 0.140,
                max_motor_force: 4.30,
                grip_coeff: 1.42,
                magnet_downforce: 4.05,
                drag_coeff: 0.0048,
                aero_downforce_max: 0.0012,
                aero_drag_max: 0.0010,
                aero_front_downforce_max: 0.0004,
                drift_forgiveness: 1.15,
                scrub_mult: 0.95,
                ..CarPhysics::default()
            },
            CarClass::CanAm => CarPhysics {
                mass: 0.104,
                max_motor_force: 4.60,
                grip_coeff: 1.32,
                magnet_downforce: 3.60,
                drag_coeff: 0.0035,
                aero_downforce_max: 0.0034,
                aero_drag_max: 0.0007,
                aero_front_downforce_max: 0.0012,
                drift_forgiveness: 1.00,
                ..CarPhysics::default()
            },
            CarClass::HotRod => CarPhysics {
                mass: 0.115,
                max_motor_force: 4.65,
                // The telemetry showed it leaving the slot on the same two corners every
                // lap (curvature 0.20, 23-27 m/s, 13-15 N against a critical load): the
                // class asked for more than the widest corner can give. +5% grip and a
                // little more forgiveness keep it the most nervous car without making it
                // a car that cannot finish a lap.
                grip_coeff: 1.32,
                magnet_downforce: 3.55,
                drag_coeff: 0.0050,
                aero_downforce_max: 0.0004,
                aero_drag_max: 0.0006,
                aero_front_downforce_max: 0.0,
                drift_forgiveness: 1.08,
                scrub_mult: 1.08,
                ..CarPhysics::default()
            },
            CarClass::GroupBRally => CarPhysics {
                mass: 0.128,
                max_motor_force: 4.55,
                grip_coeff: 1.44,
                magnet_downforce: 4.10,
                drag_coeff: 0.0044,
                aero_downforce_max: 0.0016,
                aero_drag_max: 0.0009,
                aero_front_downforce_max: 0.0006,
                drift_forgiveness: 1.10,
                ..CarPhysics::default()
            },
            CarClass::TransAm => CarPhysics {
                mass: 0.138,
                max_motor_force: 4.75,
                grip_coeff: 1.34,
                magnet_downforce: 4.00,
                drag_coeff: 0.0052,
                aero_downforce_max: 0.0008,
                aero_drag_max: 0.0009,
                aero_front_downforce_max: 0.0,
                drift_forgiveness: 1.08,
                scrub_mult: 1.02,
                ..CarPhysics::default()
            },
            CarClass::Group5 => CarPhysics {
                mass: 0.118,
                max_motor_force: 4.65,
                grip_coeff: 1.30,
                magnet_downforce: 3.75,
                drag_coeff: 0.0040,
                aero_downforce_max: 0.0036,
                aero_drag_max: 0.0010,
                aero_front_downforce_max: 0.0012,
                drift_forgiveness: 1.02,
                ..CarPhysics::default()
            },
            CarClass::SuperGt => CarPhysics {
                mass: 0.122,
                max_motor_force: 4.50,
                grip_coeff: 1.42,
                magnet_downforce: 3.90,
                drag_coeff: 0.0042,
                aero_downforce_max: 0.0036,
                aero_drag_max: 0.0009,
                aero_front_downforce_max: 0.0014,
                drift_forgiveness: 1.00,
                ..CarPhysics::default()
            },
            CarClass::Lmp2 => CarPhysics {
                mass: 0.110,
                max_motor_force: 4.25,
                grip_coeff: 1.38,
                magnet_downforce: 4.00,
                drag_coeff: 0.0036,
                aero_downforce_max: 0.0032,
                aero_drag_max: 0.0007,
                aero_front_downforce_max: 0.0010,
                drift_forgiveness: 1.03,
                ..CarPhysics::default()
            },
            CarClass::Rally4Wd => CarPhysics {
                mass: 0.126,
                max_motor_force: 4.40,
                grip_coeff: 1.46,
                magnet_downforce: 3.70,
                drag_coeff: 0.0046,
                aero_downforce_max: 0.0024,
                aero_drag_max: 0.0008,
                aero_front_downforce_max: 0.0008,
                drift_forgiveness: 1.12,
                ..CarPhysics::default()
            },
            // The assembled car starts from the GT3 base; motor, tyres and ballast
            // are the real setup, applied afterwards from the config.
            CarClass::Custom => CarPhysics::default(),
        }
    }
}

/// The three body blocks the player can assemble their own car from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BodyKit {
    #[default]
    Coupe,
    Formula,
    Prototype,
}

impl BodyKit {
    pub const ALL: [BodyKit; 3] = [BodyKit::Coupe, BodyKit::Formula, BodyKit::Prototype];

    pub fn label(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (BodyKit::Coupe, UiLanguage::Italian) => "Coupé",
            (BodyKit::Coupe, UiLanguage::English) => "Coupé",
            (BodyKit::Formula, UiLanguage::Italian) => "Formula",
            (BodyKit::Formula, UiLanguage::English) => "Formula",
            (BodyKit::Prototype, UiLanguage::Italian) => "Prototipo",
            (BodyKit::Prototype, UiLanguage::English) => "Prototype",
        }
    }

    pub fn hint(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (BodyKit::Coupe, UiLanguage::Italian) => "Blocco chiuso: GT3, stabile e permissivo.",
            (BodyKit::Coupe, UiLanguage::English) => "Closed block: GT3, stable and forgiving.",
            (BodyKit::Formula, UiLanguage::Italian) => "Ruote scoperte: leggero e nervoso.",
            (BodyKit::Formula, UiLanguage::English) => "Open wheels: light and twitchy.",
            (BodyKit::Prototype, UiLanguage::Italian) => "Profilo basso: prototipo da endurance.",
            (BodyKit::Prototype, UiLanguage::English) => "Low profile: endurance prototype.",
        }
    }

    /// The existing silhouette this block is built from: the builder reuses whole kits.
    pub fn as_class(self) -> CarClass {
        match self {
            BodyKit::Coupe => CarClass::Gt3Pro,
            BodyKit::Formula => CarClass::ClassicF1,
            BodyKit::Prototype => CarClass::Lmp1Prototype,
        }
    }
}

/// 1:32 slot car rear tire compounds inspired by Slot.it, NSR, Urethane, and Scaleauto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TireCompound {
    #[default]
    SlotItF22Medium,
    NsrUltragripSoft,
    UrethaneForgiving,
    ScaleautoProCompFoam,
    SlotItF15Soft,
    NsrUltragripHard,
    SiliconeRacing,
}

impl TireCompound {
    pub const ALL: [TireCompound; 7] = [
        TireCompound::SlotItF22Medium,
        TireCompound::NsrUltragripSoft,
        TireCompound::UrethaneForgiving,
        TireCompound::ScaleautoProCompFoam,
        TireCompound::SlotItF15Soft,
        TireCompound::NsrUltragripHard,
        TireCompound::SiliconeRacing,
    ];

    pub fn short_label(self) -> &'static str {
        match self {
            TireCompound::SlotItF22Medium => "Slot.it F22",
            TireCompound::NsrUltragripSoft => "NSR Ultragrip",
            TireCompound::UrethaneForgiving => "Urethane Drift",
            TireCompound::ScaleautoProCompFoam => "Scaleauto Foam",
            TireCompound::SlotItF15Soft => "Slot.it F15",
            TireCompound::NsrUltragripHard => "NSR Hard",
            TireCompound::SiliconeRacing => "Silicone",
        }
    }

    pub fn label(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (TireCompound::SlotItF22Medium, UiLanguage::Italian) => "Slot.it F22 Gomma Media",
            (TireCompound::SlotItF22Medium, UiLanguage::English) => "Slot.it F22 Medium Rubber",
            (TireCompound::NsrUltragripSoft, UiLanguage::Italian) => "NSR Ultragrip Morbida",
            (TireCompound::NsrUltragripSoft, UiLanguage::English) => "NSR Ultragrip Soft",
            (TireCompound::UrethaneForgiving, UiLanguage::Italian) => "Uretano Drift Progressivo",
            (TireCompound::UrethaneForgiving, UiLanguage::English) => "Urethane Forgiving Drift",
            (TireCompound::ScaleautoProCompFoam, UiLanguage::Italian) => "Scaleauto ProComp Spugna",
            (TireCompound::ScaleautoProCompFoam, UiLanguage::English) => "Scaleauto ProComp Foam",
            (TireCompound::SlotItF15Soft, UiLanguage::Italian) => "Slot.it F15 Morbida",
            (TireCompound::SlotItF15Soft, UiLanguage::English) => "Slot.it F15 Soft",
            (TireCompound::NsrUltragripHard, UiLanguage::Italian) => "NSR Ultragrip Dura",
            (TireCompound::NsrUltragripHard, UiLanguage::English) => "NSR Ultragrip Hard",
            (TireCompound::SiliconeRacing, UiLanguage::Italian) => "Silicone da Gara",
            (TireCompound::SiliconeRacing, UiLanguage::English) => "Racing Silicone",
        }
    }

    pub fn description(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (TireCompound::SlotItF22Medium, UiLanguage::Italian) => "Grip progressivo e ottima durata",
            (TireCompound::SlotItF22Medium, UiLanguage::English) => "Balanced mechanical bite and predictable breakaway",
            (TireCompound::NsrUltragripSoft, UiLanguage::Italian) => "Massimo grip in curva (+8%), limite secco",
            (TireCompound::NsrUltragripSoft, UiLanguage::English) => "Peak cornering grip (+8%), sharper snap at limit",
            (TireCompound::UrethaneForgiving, UiLanguage::Italian) => "Derapate ampie e facili da salvare (+40%)",
            (TireCompound::UrethaneForgiving, UiLanguage::English) => "Very forgiving drift window (+40% slide margin)",
            (TireCompound::ScaleautoProCompFoam, UiLanguage::Italian) => "Spugna veloce: attrito ridotto in percorrenza",
            (TireCompound::ScaleautoProCompFoam, UiLanguage::English) => "Low corner scrub sponge for high exit speed",
            (TireCompound::SlotItF15Soft, UiLanguage::Italian) => "Grip massimo (+10%), limite secco e nervoso",
            (TireCompound::SlotItF15Soft, UiLanguage::English) => "Maximum bite (+10% grip), snappy at the limit",
            (TireCompound::NsrUltragripHard, UiLanguage::Italian) => "Mescola dura: costante, finestra di derapata ampia",
            (TireCompound::NsrUltragripHard, UiLanguage::English) => "Hard compound: consistent, wide drift window",
            (TireCompound::SiliconeRacing, UiLanguage::Italian) => "Silicone: grip enorme (+15%), perdona pochissimo",
            (TireCompound::SiliconeRacing, UiLanguage::English) => "Silicone: huge grip (+15%), very unforgiving",
        }
    }

    /// Returns `(grip_mult, drift_forgiveness, scrub_mult)`.
    pub fn modifiers(self) -> (f32, f32, f32) {
        match self {
            TireCompound::SlotItF22Medium => (1.00, 1.05, 1.00),
            TireCompound::NsrUltragripSoft => (1.08, 0.94, 1.12),
            TireCompound::UrethaneForgiving => (0.96, 1.40, 0.85),
            TireCompound::ScaleautoProCompFoam => (1.05, 1.00, 0.78),
            TireCompound::SlotItF15Soft => (1.10, 0.86, 1.16),
            TireCompound::NsrUltragripHard => (0.98, 1.18, 0.92),
            TireCompound::SiliconeRacing => (1.15, 0.80, 1.22),
        }
    }

    pub fn apply_to(self, physics: &mut CarPhysics) {
        let (grip_mult, drift_forgiveness, scrub_mult) = self.modifiers();
        physics.grip_coeff *= grip_mult;
        physics.drift_forgiveness = drift_forgiveness;
        physics.scrub_mult = scrub_mult;
    }
}


/// Slot-car motor options: punch against weight and drag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotorPreset {
    #[default]
    ClubStock,
    TorquePro,
    Screamer,
}

impl MotorPreset {
    pub const ALL: [MotorPreset; 3] = [
        MotorPreset::ClubStock,
        MotorPreset::TorquePro,
        MotorPreset::Screamer,
    ];

    pub fn short_label(self) -> &'static str {
        match self {
            MotorPreset::ClubStock => "Stock 4.2N",
            MotorPreset::TorquePro => "Torque 4.5N",
            MotorPreset::Screamer => "Screamer 4.8N",
        }
    }

    pub fn label(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (MotorPreset::ClubStock, UiLanguage::Italian) => "Motore Club Stock",
            (MotorPreset::ClubStock, UiLanguage::English) => "Club Stock Motor",
            (MotorPreset::TorquePro, UiLanguage::Italian) => "Motore Torque Pro",
            (MotorPreset::TorquePro, UiLanguage::English) => "Torque Pro Motor",
            (MotorPreset::Screamer, UiLanguage::Italian) => "Motore Screamer",
            (MotorPreset::Screamer, UiLanguage::English) => "Screamer Motor",
        }
    }

    pub fn description(self, lang: UiLanguage) -> &'static str {
        match (self, lang) {
            (MotorPreset::ClubStock, UiLanguage::Italian) => "Affidabile e leggero: base di partenza",
            (MotorPreset::ClubStock, UiLanguage::English) => "Reliable and light: the baseline",
            (MotorPreset::TorquePro, UiLanguage::Italian) => "Coppia extra (+7%) e 4 g in più",
            (MotorPreset::TorquePro, UiLanguage::English) => "Extra torque (+7%) with 4 g more weight",
            (MotorPreset::Screamer, UiLanguage::Italian) => "Giri alti (+14%), più resistenza",
            (MotorPreset::Screamer, UiLanguage::English) => "High revs (+14%), more drag",
        }
    }

    pub fn force_mult(self) -> f32 {
        match self {
            MotorPreset::ClubStock => 1.00,
            MotorPreset::TorquePro => 1.07,
            MotorPreset::Screamer => 1.14,
        }
    }

    pub fn mass_delta(self) -> f32 {
        match self {
            MotorPreset::ClubStock => 0.0,
            MotorPreset::TorquePro => 0.004,
            MotorPreset::Screamer => -0.002,
        }
    }

    pub fn drag_add(self) -> f32 {
        match self {
            MotorPreset::ClubStock => 0.0,
            MotorPreset::TorquePro => 0.0,
            MotorPreset::Screamer => 0.0004,
        }
    }

    pub fn apply_to(self, physics: &mut CarPhysics) {
        physics.max_motor_force *= self.force_mult();
        physics.mass += self.mass_delta();
        physics.drag_coeff += self.drag_add();
    }
}

/// Player-selectable paint scheme. Colours are plain sRGB bytes so the setup can be edited
/// with a colour picker and applied to every car mesh.
#[derive(Clone, Copy, Debug)]
pub struct Livery {
    pub body: [u8; 3],
    pub accent: [u8; 3],
    pub rim: [u8; 3],
}

impl Default for Livery {
    fn default() -> Self {
        Self {
            body: [242, 41, 36],
            accent: [255, 120, 40],
            rim: [205, 212, 224],
        }
    }
}

impl Livery {
    pub fn body_color(self) -> Color {
        Color::srgb_u8(self.body[0], self.body[1], self.body[2])
    }

    pub fn accent_color(self) -> Color {
        Color::srgb_u8(self.accent[0], self.accent[1], self.accent[2])
    }

    pub fn rim_color(self) -> Color {
        Color::srgb_u8(self.rim[0], self.rim[1], self.rim[2])
    }
}
