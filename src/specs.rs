//! Data-driven track specs: migration step 1 of `docs/decisions/2026-12-tracks-cars-mods.md`.
//!
//! The enums still own the built-in catalog, but every layout can already be written as
//! text and read back with the same validation a mod file will go through. No runtime
//! behaviour changes yet; step 2 wires the catalog and step 3 loads user files.

use bevy::prelude::Vec3;

use crate::track::TrackPreset;

/// One circuit as data: the name the menu shows, the difficulty class and the loop.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackSpec {
    pub name: String,
    pub difficulty: u8,
    pub points: Vec<Vec3>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecError {
    TooFewPoints,
    NonFinite,
    TooLarge,
    SelfCrossing,
}

impl std::fmt::Display for SpecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            SpecError::TooFewPoints => "a layout needs at least 3 points",
            SpecError::NonFinite => "a point is not a finite number",
            SpecError::TooLarge => "the layout is larger than 240 m from the origin",
            SpecError::SelfCrossing => "the layout crosses itself without 0.5 m of height",
        };
        f.write_str(text)
    }
}

impl TrackSpec {
    /// The built-in table in the same shape a file would produce.
    pub fn from_preset(preset: TrackPreset) -> Self {
        Self {
            name: preset.display_name().to_string(),
            difficulty: preset.difficulty(),
            points: preset.control_points(),
        }
    }

    /// The text form: one `key = value` per line, points as `x y z` in metres.
    pub fn to_text(&self) -> String {
        let mut out = format!("name = {}\ndifficulty = {}\n", self.name, self.difficulty);
        for p in &self.points {
            out.push_str(&format!("point = {} {} {}\n", p.x, p.y, p.z));
        }
        out
    }
}

/// Reads a track file. Unknown keys are ignored so older builds open newer files.
pub fn parse_track(id: &str, text: &str) -> Result<TrackSpec, SpecError> {
    let mut name = None;
    let mut difficulty = 2_u8;
    let mut points = Vec::new();

    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "name" if !value.is_empty() => name = Some(value.to_string()),
            "difficulty" => difficulty = value.parse().unwrap_or(2).clamp(1, 3),
            "point" => {
                let mut n = value.split_whitespace().map(|v| v.parse::<f32>());
                let (Some(Ok(x)), Some(Ok(y)), Some(Ok(z))) = (n.next(), n.next(), n.next()) else {
                    return Err(SpecError::NonFinite);
                };
                points.push(Vec3::new(x, y, z));
            }
            _ => {}
        }
    }

    validate(&points)?;
    Ok(TrackSpec {
        name: name.unwrap_or_else(|| id.to_string()),
        difficulty,
        points,
    })
}

fn validate(points: &[Vec3]) -> Result<(), SpecError> {
    if points.len() < 3 {
        return Err(SpecError::TooFewPoints);
    }
    if points.iter().any(|p| !p.is_finite()) {
        return Err(SpecError::NonFinite);
    }
    if points
        .iter()
        .any(|p| p.x.abs() > 240.0 || p.z.abs() > 240.0)
    {
        return Err(SpecError::TooLarge);
    }
    // Same rule as the runtime: a plan crossing needs a bridge, not a flat overlap.
    let n = points.len();
    for i in 0..n {
        let a1 = points[i];
        let a2 = points[(i + 1) % n];
        for j in (i + 1)..n {
            if j == i || (j + 1) % n == i || j == (i + 1) % n {
                continue;
            }
            let b1 = points[j];
            let b2 = points[(j + 1) % n];
            if !segments_cross(a1, a2, b1, b2) {
                continue;
            }
            let height = (a1.y + a2.y - b1.y - b2.y).abs() * 0.5;
            if height < 0.5 {
                return Err(SpecError::SelfCrossing);
            }
        }
    }
    Ok(())
}

fn segments_cross(a1: Vec3, a2: Vec3, b1: Vec3, b2: Vec3) -> bool {
    let side = |p: Vec3, q: Vec3, r: Vec3| -> f32 {
        (q.x - p.x) * (r.z - p.z) - (q.z - p.z) * (r.x - p.x)
    };
    let d1 = side(a1, a2, b1);
    let d2 = side(a1, a2, b2);
    let d3 = side(b1, b2, a1);
    let d4 = side(b1, b2, a2);
    (d1 * d2 < 0.0) && (d3 * d4 < 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_builtin_round_trips_through_text() {
        for preset in TrackPreset::ALL {
            let spec = TrackSpec::from_preset(preset);
            let parsed = parse_track("builtin", &spec.to_text())
                .unwrap_or_else(|e| panic!("{preset:?}: {e}"));
            assert_eq!(parsed.name, spec.name, "{preset:?}");
            assert_eq!(parsed.difficulty, spec.difficulty, "{preset:?}");
            assert_eq!(parsed.points.len(), spec.points.len(), "{preset:?}");
            for (a, b) in parsed.points.iter().zip(&spec.points) {
                assert_eq!(a, b, "{preset:?}");
            }
        }
    }

    #[test]
    fn a_missing_name_falls_back_to_the_id() {
        let text = "point = 0 0.4 0\npoint = 10 0.4 0\npoint = 10 0.4 10\n";
        assert_eq!(parse_track("my_circuit", text).unwrap().name, "my_circuit");
    }

    #[test]
    fn malformed_files_are_rejected_not_panicked() {
        assert_eq!(
            parse_track("x", "point = 0 0 0\npoint = 10 0 0\n"),
            Err(SpecError::TooFewPoints)
        );
        assert_eq!(
            parse_track("x", "point = 0 NaN 0\npoint = 10 0 0\npoint = 10 0 10\n"),
            Err(SpecError::NonFinite)
        );
        assert_eq!(
            parse_track("x", "point = 300 0 0\npoint = 10 0 0\npoint = 10 0 10\n"),
            Err(SpecError::TooLarge)
        );
        assert_eq!(
            parse_track(
                "x",
                "point = 0 0.4 0\npoint = 20 0.4 10\npoint = 20 0.4 0\npoint = 0 0.4 10\n"
            ),
            Err(SpecError::SelfCrossing)
        );
    }

    #[test]
    fn a_bridged_crossing_is_accepted() {
        let text = "point = 0 0.4 0\npoint = 20 0.4 10\npoint = 20 3.4 0\npoint = 0 3.4 10\n";
        assert!(parse_track("x", text).is_ok());
    }
}
