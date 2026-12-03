//! The mood table behind the soundtrack: three parameter sets for one generator.

/// Three arrangements of the same generator: the circuit picks one at race start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    NightDrive,
    Outrun,
    Chill,
}

impl Mood {
    /// Every circuit gets a stable mood, so a lap has its own soundtrack.
    pub fn for_track(preset: crate::track::TrackPreset) -> Self {
        match (preset as usize) % 3 {
            0 => Mood::NightDrive,
            1 => Mood::Outrun,
            _ => Mood::Chill,
        }
    }
}

pub(super) struct MoodParams {
    pub bpm: f32,
    pub roots: [i32; 4],
    pub scale: [i32; 7],
    pub register: [i32; 6],
    pub arp_gain: [f32; 6],
    pub drums_half: [bool; 6],
    pub drums_floor: [bool; 6],
    pub snare_on: [bool; 6],
    pub hats_on: [bool; 6],
    pub lead_on: [bool; 6],
    pub counter_on: [bool; 6],
}

// Am - F - C - G at 96: the original night drive.
const NIGHT: MoodParams = MoodParams {
    bpm: 96.0,
    roots: [45, 41, 48, 43],
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: [0, 0, 12, 12, 0, -12],
    arp_gain: [0.65, 1.0, 1.0, 1.0, 0.7, 1.0],
    drums_half: [true, true, false, false, false, false],
    drums_floor: [false, false, true, true, false, true],
    snare_on: [false, false, true, true, false, true],
    hats_on: [false, true, true, true, false, true],
    lead_on: [false, false, false, true, true, true],
    counter_on: [false, false, true, true, false, true],
};

// Faster, more driving: a lower E-minor cycle and a sixteen-hat pulse.
const OUTRUN: MoodParams = MoodParams {
    bpm: 112.0,
    roots: [40, 36, 43, 38],
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: [0, 12, 12, 12, 12, 0],
    arp_gain: [0.9, 1.0, 1.0, 1.0, 0.85, 1.0],
    drums_half: [true, false, false, false, false, false],
    drums_floor: [false, true, true, true, true, true],
    snare_on: [false, false, true, true, false, true],
    hats_on: [false, true, true, true, true, true],
    lead_on: [false, false, true, true, true, true],
    counter_on: [false, true, true, true, false, true],
};

// Slower and softer: fewer drums, more pad and space.
const CHILL: MoodParams = MoodParams {
    bpm: 84.0,
    roots: [38, 34, 41, 36],
    scale: [0, 2, 3, 5, 7, 8, 10],
    register: [0, 0, 0, 12, 0, -12],
    arp_gain: [0.5, 0.8, 0.9, 1.0, 0.6, 0.9],
    drums_half: [true, true, true, false, false, false],
    drums_floor: [false, false, false, true, false, true],
    snare_on: [false, false, false, true, false, true],
    hats_on: [false, false, true, true, false, true],
    lead_on: [false, false, false, false, true, true],
    counter_on: [false, false, false, true, false, true],
};

pub(super) const MOODS: [MoodParams; 3] = [NIGHT, OUTRUN, CHILL];

/// Alternate chord shapes over the same root; the seed picks one per render.
pub(super) const PROGRESSIONS: [[[i32; 4]; 4]; 3] = [
    [[0, 3, 7, 12], [-4, 0, 5, 8], [3, 7, 12, 15], [-2, 2, 7, 10]],
    [[0, 3, 7, 12], [5, 8, 12, 15], [-4, 0, 3, 7], [3, 7, 10, 14]],
    [[0, 4, 7, 12], [-3, 0, 4, 9], [5, 9, 12, 16], [-5, 0, 7, 10]],
];

/// Three ostinato figures: the hook changes shape between launches.
pub(super) const FIGURES: [[usize; 8]; 3] = [
    [0, 1, 2, 3, 2, 1, 2, 3],
    [0, 2, 1, 3, 2, 3, 1, 2],
    [3, 2, 1, 0, 1, 2, 3, 2],
];
