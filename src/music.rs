//! Generative synthwave soundtrack: an endless, non-repeating arrangement rendered
//! into a WAV in memory at startup (no audio assets, no external calls).

use std::time::{SystemTime, UNIX_EPOCH};

const SR: f32 = 48_000.0;

#[path = "music_mood.rs"]
mod music_mood;
use music_mood::MOODS;
use music_mood::{FIGURES, PROGRESSIONS};
pub use music_mood::Mood;
#[cfg(feature = "devtools")]
#[path = "music_export.rs"]
mod music_export;
#[cfg(feature = "devtools")]
pub use music_export::export_from_args;

#[derive(Clone, Copy)]
enum Voice {
    Kick,
    Snare,
    Hat,
    Bass,
    Arp,
    Pad,
    Lead,
    Tom,
    Stab,
}

struct Rng(u64);

impl Rng {
    fn from_seed(seed: u64) -> Self {
        // xorshift needs a non-zero state.
        Self(seed | 1)
    }

    fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 as f32) / (u64::MAX as f32)
    }

}

fn clock_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15)
}

fn midi_hz(note: i32) -> f32 {
    440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0)
}

/// PolyBLEP residual used to band-limit the saw.
fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// Naive saw minus its PolyBLEP correction: no aliasing buzz.
fn saw(phase: f32, dt: f32) -> f32 {
    2.0 * (phase - phase.floor()) - 1.0 - poly_blep(phase.fract(), dt)
}

fn triangle(phase: f32) -> f32 {
    4.0 * (phase - (phase + 0.5).floor()).abs() - 1.0
}

/// Renders one note into the interleaved stereo buffer.
fn render(
    buf: &mut [f32],
    start_s: f32,
    dur_s: f32,
    freq: f32,
    amp: f32,
    pan: f32,
    voice: Voice,
    rng: &mut Rng,
) {
    let start = (start_s * SR) as usize;
    let count = (dur_s * SR) as usize;
    let mut phase = 0.0_f32;
    let mut lp = 0.0_f32;
    let mut noise_lp = 0.0_f32;
    let (gl, gr) = ((1.0 - pan).sqrt(), (1.0 + pan).sqrt());
    for i in 0..count {
        let idx = (start + i) * 2;
        if idx + 1 >= buf.len() {
            break;
        }
        let t = i as f32 / SR;
        let progress = (t / dur_s).clamp(0.0, 1.0);
        phase += freq / SR;
        // Notes start at phase 0, so a full-level onset is a vertical step (a click).
        // Pad and Lead already ramp; the percussive voices need a few milliseconds.
        let attack = match voice {
            Voice::Kick => 0.003,
            Voice::Snare => 0.0015,
            Voice::Hat => 0.0008,
            Voice::Bass => 0.004,
            Voice::Arp => 0.003,
            Voice::Tom => 0.002,
            Voice::Stab => 0.002,
            Voice::Pad | Voice::Lead => 0.0,
        };
        let env = if attack > 0.0 {
            (t / attack).min(1.0)
        } else {
            1.0
        };
        let sample = match voice {
            Voice::Kick => {
                let f = 120.0 * (-8.0 * progress).exp() + 45.0;
                phase += (f - freq) / SR;
                (phase * std::f32::consts::TAU).sin() * (-9.0 * progress).exp()
            }
            Voice::Snare => {
                // Two detuned sines carry the body; the noise burst is only the tail.
                let body = (phase * std::f32::consts::TAU).sin() * 0.62
                    + (phase * 1.83 * std::f32::consts::TAU).sin() * 0.22;
                let n = rng.next_f32() * 2.0 - 1.0;
                noise_lp += (n - noise_lp) * 0.30;
                (body + (n - noise_lp) * 0.10) * (-16.0 * progress).exp()
            }
            Voice::Hat => {
                // Classic metallic hat: six inharmonic squares, high-passed. No noise.
                let mut m = 0.0_f32;
                for (k, r) in [2.0_f32, 3.0, 4.16, 5.43, 6.79, 8.21].iter().enumerate() {
                    let ph = phase * r + k as f32 * 0.13;
                    m += if ph.fract() < 0.5 { 1.0 } else { -1.0 };
                }
                m /= 6.0;
                let hp = m - noise_lp;
                noise_lp += (m - noise_lp) * 0.45;
                hp * (-55.0 * progress).exp()
            }
            Voice::Bass => {
                let raw = saw(phase, freq / SR);
                lp += (raw - lp) * 0.08;
                (lp * 0.82 + raw * 0.18) * (-3.2 * progress).exp()
            }
            Voice::Arp => {
                let raw = triangle(phase) * 0.85 + saw(phase * 1.003, freq * 1.003 / SR) * 0.15;
                raw * (-5.5 * progress).exp()
            }
            Voice::Pad => {
                let a = saw(phase, freq / SR);
                let b = saw(phase * 1.004 + 0.3, freq * 1.004 / SR);
                let attack = (t / 0.9).min(1.0);
                let release = (1.0 - progress).powf(0.8);
                // Slow tremolo: the pad swells and settles instead of holding flat.
                let breath = 1.0 + 0.22 * (t * 0.55 * std::f32::consts::TAU).sin();
                (a + b) * 0.5 * attack * release * breath
            }
            Voice::Lead => {
                let raw = saw(phase, freq / SR) * 0.7 + saw(phase * 1.006, freq * 1.006 / SR) * 0.3;
                let attack = (t / 0.08).min(1.0);
                // Slow vibrato: the voice of an 80s lead.
                let vib = 1.0 + 0.004 * (t * 5.2 * std::f32::consts::TAU).sin();
                raw * attack * vib * (-1.4 * progress).exp()
            }
            Voice::Tom => {
                // Tuned to the song: falls from the written pitch, no noise.
                (phase * std::f32::consts::TAU).sin() * (-9.0 * progress).exp()
                    + (phase * 1.51 * std::f32::consts::TAU).sin() * 0.3 * (-14.0 * progress).exp()
            }
            Voice::Stab => {
                // Gated-reverb chord: instant attack, hard short decay. Signature 80s.
                let a = saw(phase, freq / SR);
                let b = saw(phase * 1.007, freq * 1.007 / SR);
                (a + b) * 0.5 * (-11.0 * progress).exp()
            }
        };
        buf[idx] += sample * env * amp * gl;
        buf[idx + 1] += sample * env * amp * gr;
    }
}


/// Builds a complete WAV file (16-bit stereo) with a fresh arrangement each run.
pub fn generate_synthwave(seconds: f32) -> Vec<u8> {
    generate_synthwave_seeded(seconds, clock_seed())
}

/// A specific mood, fresh seed: used when a race picks its soundtrack.
pub fn generate_synthwave_mood(seconds: f32, mood: Mood) -> Vec<u8> {
    generate_synthwave_with_mood(seconds, clock_seed(), mood)
}

/// Same arrangement, reproducible from a seed: two renders with the same seed match.
pub fn generate_synthwave_seeded(seconds: f32, seed: u64) -> Vec<u8> {
    generate_synthwave_with_mood(seconds, seed, Mood::NightDrive)
}

/// The generator behind every mood: same voices and structure, different parameters.
#[allow(clippy::manual_is_multiple_of)] // keeps the documented Rust 1.85 minimum
pub fn generate_synthwave_with_mood(seconds: f32, seed: u64, mood: Mood) -> Vec<u8> {
    let mut rng = Rng::from_seed(seed);
    let samples = (seconds * SR) as usize;
    let mut buf = vec![0.0_f32; samples * 2];

    let p = &MOODS[mood as usize];
    // The seed changes more than note levels: tempo, progression, hook and section order.
    let bpm = p.bpm + ((seed % 9) as f32 - 4.0);
    let beat = 60.0 / bpm;
    let step = beat / 4.0;
    let bar = beat * 4.0;
    let bars = (seconds / bar).ceil() as usize;
    // One chord every TWO bars: an 8-bar cycle whose length follows the tempo.
    let roots = p.roots;
    let chords = PROGRESSIONS[(seed % PROGRESSIONS.len() as u64) as usize];
    let scale = p.scale;
    // The ostinato: one fixed figure, twice per bar. That repetition is the hook.
    let figure = FIGURES[((seed / 3) % FIGURES.len() as u64) as usize];

    // Six sections of 16 bars: intro, verse, build, chorus, breakdown, chorus.
    // Every section has its own bars instead of bleeding into the next one.
    const SEC: usize = 16;
    let drums_half = p.drums_half;
    let drums_floor = p.drums_floor;
    let snare_on = p.snare_on;
    let hats_on = p.hats_on;
    let lead_on = p.lead_on;
    let counter_on = p.counter_on;
    let register = p.register;
    let arp_gain = p.arp_gain;

    for b in 0..bars {
        let t0 = b as f32 * bar;
        let chord_index = (b / 2) % 4;
        let sec = (b / SEC + (seed % 3) as usize) % 6;
        let root = roots[chord_index];
        let tones = chords[chord_index];
        let reg = register[sec];
        let in_section = b % SEC;
        // The bar before each section change drops everything but pad and bass:
        // that breath is what keeps the sections from overlapping.
        let breath = in_section == SEC - 1;

        // Pad: a whole chord change (two bars), so harmony drifts slowly under the pulse.
        if b % 2 == 0 {
            for (k, tone) in tones.iter().take(3).enumerate() {
                let pan = -0.55 + k as f32 * 0.55;
                render(
                    &mut buf,
                    t0,
                    bar * 2.0 - 0.06,
                    midi_hz(root + tone + 12),
                    0.030,
                    pan,
                    Voice::Pad,
                    &mut rng,
                );
            }
        }

        // Gated chord stab on the downbeat: the 80s "chop" that marks the bar.
        if !breath && (sec == 2 || sec == 3 || sec == 5) {
            for (k, tone) in tones.iter().take(3).enumerate() {
                render(
                    &mut buf,
                    t0,
                    0.22,
                    midi_hz(root + tone + 12),
                    0.052,
                    -0.4 + k as f32 * 0.4,
                    Voice::Stab,
                    &mut rng,
                );
            }
        }

        // Bass: steady eighths on the root. The pulse you lock onto.
        for s in 0..8 {
            render(
                &mut buf,
                t0 + s as f32 * beat * 0.5,
                0.30,
                midi_hz(root),
                if s % 2 == 0 { 0.118 } else { 0.092 },
                -0.08,
                Voice::Bass,
                &mut rng,
            );
        }

        if !breath {
            // Ostinato: the same eight notes twice, one register per section.
            for s in 0..16 {
                let idx = figure[s % 8];
                let note = root + tones[idx] + 12 + reg;
                let accent = matches!(s % 8, 0 | 4);
                // A few percent of level variation per note: the seed now changes the
                // very first bar instead of only the snare at 1:20, and the loop
                // stops sounding stamped out.
                let human = 0.95 + 0.10 * rng.next_f32();
                let amp = (if accent { 0.105 } else { 0.062 }) * arp_gain[sec] * human;
                render(
                    &mut buf,
                    t0 + s as f32 * step,
                    0.12,
                    midi_hz(note),
                    amp,
                    if s % 2 == 0 { -0.28 } else { 0.28 },
                    Voice::Arp,
                    &mut rng,
                );
                // Two dotted-eighth taps, not three: the after-image without the wash.
                if sec != 0 {
                    for (k, gain) in [0.34_f32, 0.13].iter().enumerate() {
                        render(
                            &mut buf,
                            t0 + s as f32 * step + beat * 0.75 * (k as f32 + 1.0),
                            0.12,
                            midi_hz(note),
                            amp * gain,
                            if s % 2 == 0 { 0.36 } else { -0.36 },
                            Voice::Arp,
                            &mut rng,
                        );
                    }
                }
            }

            // Counter-arp one octave up, quiet and opposite in the stereo field.
            if counter_on[sec] {
                for s in 0..8 {
                    let idx = figure[s % 8];
                    render(
                        &mut buf,
                        t0 + s as f32 * beat * 0.5,
                        0.10,
                        midi_hz(root + tones[idx] + 24 + reg),
                        0.026,
                        0.45,
                        Voice::Arp,
                        &mut rng,
                    );
                }
            }

            // Drums.
            if drums_floor[sec] {
                for s in [0_usize, 4, 8, 12] {
                    render(&mut buf, t0 + s as f32 * step, 0.24, 58.0, 0.30, 0.0, Voice::Kick, &mut rng);
                }
            } else if drums_half[sec] {
                for s in [0_usize, 8] {
                    render(&mut buf, t0 + s as f32 * step, 0.24, 58.0, 0.28, 0.0, Voice::Kick, &mut rng);
                }
            }
            if snare_on[sec] {
                for s in [4_usize, 12] {
                    render(&mut buf, t0 + s as f32 * step, 0.16, 185.0, 0.115, 0.0, Voice::Snare, &mut rng);
                }
            }
            if hats_on[sec] {
                for s in 0..16 {
                    if s % 2 == 1 {
                        let amp = if s % 4 == 3 { 0.034 } else { 0.020 };
                        render(&mut buf, t0 + s as f32 * step, 0.05, 520.0, amp, 0.25, Voice::Hat, &mut rng);
                    }
                }
            }
            // Tom fill on the last bar of every fourth phrase: signals the next part.
            if b % 8 == 7 && (drums_floor[sec] || drums_half[sec]) {
                for (k, deg) in [0_i32, 3, 5, 7].iter().enumerate() {
                    render(
                        &mut buf,
                        t0 + (12 + k) as f32 * step,
                        0.20,
                        midi_hz(root + 12 + *deg + reg),
                        0.085,
                        -0.2 + 0.13 * k as f32,
                        Voice::Tom,
                        &mut rng,
                    );
                }
            }
        }

        // Lead: a long pedal in the breakdown, a real melody in the choruses.
        if lead_on[sec] {
            if sec == 4 {
                if in_section % 8 == 0 {
                    let degree = scale[(b / 8) % scale.len()];
                    render(
                        &mut buf,
                        t0,
                        bar * 7.0,
                        midi_hz(root + 24 + degree),
                        0.042,
                        -0.12,
                        Voice::Lead,
                        &mut rng,
                    );
                }
            } else {
                for (k, off) in [0_usize, 8].iter().enumerate() {
                    let degree = scale[(in_section + k * 3) % scale.len()];
                    render(
                        &mut buf,
                        t0 + *off as f32 * step,
                        beat * 1.7,
                        midi_hz(root + 24 + degree + reg),
                        0.058,
                        if k == 0 { -0.18 } else { 0.18 },
                        Voice::Lead,
                        &mut rng,
                    );
                }
            }
        }
    }

    // Two-pole low-pass (about 6 kHz) removes digital hiss and aliasing.
    let mut a = 0.0_f32;
    let mut b = 0.0_f32;
    for i in 0..samples {
        let idx = i * 2;
        for ch in 0..2 {
            let x = buf[idx + ch];
            if ch == 0 {
                a += (x - a) * 0.68;
            } else {
                b += (x - b) * 0.68;
            }
            let y = if ch == 0 { a } else { b };
            buf[idx + ch] = y;
        }
    }
    let mut c = 0.0_f32;
    let mut d = 0.0_f32;
    for i in 0..samples {
        let idx = i * 2;
        c += (buf[idx] - c) * 0.68;
        d += (buf[idx + 1] - d) * 0.68;
        buf[idx] = c;
        buf[idx + 1] = d;
    }

    // DC blocker: keeps the mix centred so nothing reads as rumble.
    let mut px = 0.0_f32;
    let mut py = 0.0_f32;
    for i in 0..samples {
        let idx = i * 2;
        let x = (buf[idx] + buf[idx + 1]) * 0.5;
        let y = x - px + 0.9995 * py;
        px = x;
        py = y;
        buf[idx] -= y * 0.5;
        buf[idx + 1] -= y * 0.5;
    }

    // Normalise before clipping: the arrangement's density changes the raw peak, the
    // output level must not. 1.15 into tanh lands the peaks just under full scale.
    let peak = buf.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
    let gain = if peak > 1e-6 { 1.15 / peak } else { 1.0 };

    // Soft clip + short edge fades so the loop point is clean.
    let fade = (0.01 * SR) as usize;
    for i in 0..samples {
        let idx = i * 2;
        for ch in 0..2 {
            let mut s = (buf[idx + ch] * gain).tanh();
            if i < fade {
                s *= i as f32 / fade as f32;
            } else if i + fade >= samples {
                s *= (samples - i) as f32 / fade as f32;
            }
            buf[idx + ch] = s;
        }
    }

    encode_wav(&buf)
}

fn encode_wav(buf: &[f32]) -> Vec<u8> {
    let data_len = (buf.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16_u32.to_le_bytes());
    out.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2_u16.to_le_bytes()); // stereo
    out.extend_from_slice(&(SR as u32).to_le_bytes());
    out.extend_from_slice(&((SR as u32) * 4).to_le_bytes());
    out.extend_from_slice(&4_u16.to_le_bytes());
    out.extend_from_slice(&16_u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in buf {
        let v = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}


#[cfg(test)]
#[path = "music_tests.rs"]
mod tests;
