use bevy::prelude::*;

use crate::RaceConfig;

#[path = "track_presets.rs"]
mod track_presets;
#[path = "track_mesh.rs"]
mod track_mesh;

pub use track_presets::*;
use track_mesh::*;
use track_mesh::append_vertical_loop;

#[path = "track_scene.rs"]
mod track_scene;

pub use track_scene::*;

/// A discrete node along the 3D track spline used for constrained slot movement,
/// centrifugal force calculation, AI look-ahead, and procedural track generation.
#[derive(Clone, Copy, Debug)]
pub struct Bead {
    pub position: Vec3,
    pub tangent: Vec3,
    pub normal: Vec3,
    pub curvature: f32,
    pub distance: f32,
    pub width: f32,
    pub can_switch_lane: bool,
    /// Banking of the ribbon in radians: 0 flat, ~0.92 on a velodrome turn.
    pub bank: f32,
}

impl Bead {
    /// Speed a car needs to stay on this banked ribbon: gravity pulls a slow car
    /// down the slope, so the inside of a parabolica has a minimum speed.
    pub fn bank_min_speed(&self) -> f32 {
        if self.bank < BANK_FALL_ANGLE || self.curvature <= 1e-4 {
            return 0.0;
        }
        let radius = 1.0 / self.curvature;
        (9.81 * radius * self.bank.tan()).sqrt()
    }
}

/// Below this banking (radians, ~29 deg) the ribbon counts as flat.
pub const BANK_FALL_ANGLE: f32 = 0.5;

/// Lean of a banked circuit's wide corners, in radians (~53 deg).
pub const BANKED_LIMIT: f32 = 0.92;

/// Marker component for spawned 3D track geometry and colliders.
#[derive(Component)]
pub struct TrackEntity;

/// Closed 3D Catmull-Rom spline discretized into an ordered sequence of `Bead`s.
#[derive(Resource, Clone, Debug)]
pub struct TrackSpline {
    pub preset: TrackPreset,
    pub surface: crate::surface::TrackSurface,
    pub beads: Vec<Bead>,
    pub total_length: f32,
    pub lane_offsets: [f32; 2],
}

impl Default for TrackSpline {
    fn default() -> Self {
        Self::from_preset(TrackPreset::default())
    }
}

impl TrackSpline {
    pub fn from_preset(preset: TrackPreset) -> Self {
        let mut ctrl = preset.control_points();
        // Short layouts were barely 140 m: stretch them (shape unchanged) so every
        // circuit is a real lap. The two long ones are authored big and stay put.
        let extent = ctrl
            .iter()
            .fold(0.0_f32, |m, p| m.max(p.x.abs()).max(p.z.abs()));
        let scale = (60.0 / extent.max(1.0)).clamp(1.0, 1.8);
        if scale > 1.001 {
            for p in &mut ctrl {
                p.x *= scale;
                p.z *= scale;
            }
        }
        let n = ctrl.len();
        let samples_per_segment = 28;
        let total_samples = n * samples_per_segment;
        let track_width = 2.4;

        let mut raw_points = Vec::with_capacity(total_samples);
        let mut raw_tangents = Vec::with_capacity(total_samples);
        let mut raw_curvatures = Vec::with_capacity(total_samples);

        for seg in 0..n {
            let p0 = ctrl[(seg + n - 1) % n];
            let p1 = ctrl[seg];
            let p2 = ctrl[(seg + 1) % n];
            let p3 = ctrl[(seg + 2) % n];

            for step in 0..samples_per_segment {
                let t = step as f32 / samples_per_segment as f32;
                let (pos, d1, d2) = eval_catmull_rom(p0, p1, p2, p3, t);
                let speed_sq = d1.length_squared().max(1e-5);
                let tangent = d1.normalize_or_zero();
                let curvature = d1.cross(d2).length() / speed_sq.powf(1.5);

                raw_points.push(pos);
                raw_tangents.push(tangent);
                raw_curvatures.push(curvature);
            }
        }

        // Plan-view curvature: the circumcircle of the top-down projection. Ramps, crests
        // and vertical loops project onto straight lines, so they ask for no tyre grip.
        let plan_curvature = |i: usize| -> f32 {
            let pos = raw_points[i];
            let prev = raw_points[(i + total_samples - 1) % total_samples];
            let next = raw_points[(i + 1) % total_samples];
            let a2 = Vec2::new(pos.x - prev.x, pos.z - prev.z);
            let b2 = Vec2::new(next.x - pos.x, next.z - pos.z);
            let c2 = Vec2::new(next.x - prev.x, next.z - prev.z);
            let (ab, bc, ca) = (a2.length(), b2.length(), c2.length());
            if ab.min(bc) < 0.05 || ca < 1e-3 {
                0.0
            } else {
                2.0 * a2.perp_dot(b2).abs() / (ab * bc * ca)
            }
        };
        let mut smoothed_curvatures = Vec::with_capacity(total_samples);
        for i in 0..total_samples {
            let mut sum = 0.0_f32;
            let mut count = 0.0_f32;
            for offset in -5_isize..=5 {
                let idx = (i as isize + offset).rem_euclid(total_samples as isize) as usize;
                sum += plan_curvature(idx);
                count += 1.0;
            }
            smoothed_curvatures.push((sum / count).min(0.20));
        }

        let mut beads = Vec::with_capacity(total_samples);
        let mut cumulative_dist = 0.0_f32;
        let mut transported_up = Vec3::Y;

        // Digital crossover gates: a handful per lap, only on a straight run.
        // Lanes that can swap anywhere make the car change side with no warning,
        // which reads as the inside lane suddenly becoming the outside one.
        let approx_len: f32 = raw_points
            .windows(2)
            .map(|w| w[0].distance(w[1]))
            .sum::<f32>()
            + raw_points[0].distance(raw_points[total_samples - 1]);
        let gate_spacing = (approx_len / 7.0).clamp(28.0, 70.0);
        let mut next_gate_at = 22.0_f32;
        let mut gate_beads_left = 0_u32;

        for i in 0..total_samples {
            let pos = raw_points[i];
            if i > 0 {
                cumulative_dist += pos.distance(raw_points[i - 1]);
            }

            let tangent = raw_tangents[i];

            // Parallel-transport the up vector along the spline: this is what lets the car
            // roll through vertical loops and crests instead of staying world-upright.
            let mut transport = transported_up - tangent * transported_up.dot(tangent);
            if transport.length_squared() < 1e-4 {
                transport = Vec3::Y - tangent * Vec3::Y.dot(tangent);
            }
            let transport = transport.normalize_or_zero();
            // Then bank it into the corner: normal leans toward the inside of the turn.
            let next_t = raw_tangents[(i + 1) % total_samples];
            let prev_t = raw_tangents[(i + total_samples - 1) % total_samples];
            let binormal = tangent.cross(transport).normalize_or_zero();
            let curvature = smoothed_curvatures[i];
            let turn = (next_t - prev_t).dot(binormal);
            // Banked circuits lean hard, but the lean follows the plan curvature:
            // only a real wide corner becomes a wall, a kink in the spline stays flat.
            let bank_angle = if preset.banked() {
                let lean = (curvature / 0.075).clamp(0.0, 1.0);
                turn.signum() * lean * BANKED_LIMIT
            } else {
                (turn * 5.0).clamp(-0.22, 0.22)
            };
            let normal = (Quat::from_axis_angle(tangent, bank_angle) * transport).normalize_or_zero();
            transported_up = transport;

            // A gate is a short window of beads on a straight: pressing the lane
            // button anywhere else does nothing, so the car never swaps side later.
            let gate_room = (0..3).all(|k| {
                smoothed_curvatures[(i + k) % total_samples] < 0.029
            });
            let can_switch_lane = if gate_beads_left > 0 {
                gate_beads_left -= 1;
                true
            } else if gate_room && cumulative_dist >= next_gate_at {
                gate_beads_left = 2;
                next_gate_at = cumulative_dist + gate_spacing;
                true
            } else {
                false
            };

            beads.push(Bead {
                position: pos,
                tangent,
                normal,
                curvature,
                distance: cumulative_dist,
                width: track_width,
                can_switch_lane,
                bank: bank_angle.abs(),
            });
        }

        let closing_dist = raw_points[0].distance(raw_points[total_samples - 1]);
        let total_length = cumulative_dist + closing_dist;

        Self {
            preset,
            surface: preset.surface(),
            beads,
            total_length,
            lane_offsets: [-0.48, 0.48],
        }
    }

    /// Samples an interpolated `Bead` and its base segment index at any arc-length `distance`.
    pub fn sample_at_distance(&self, distance: f32) -> (usize, Bead) {
        let len = self.total_length.max(1e-4);
        let d = distance.rem_euclid(len);

        // Binary search for the last bead with bead.distance <= d.
        let idx = match self
            .beads
            .binary_search_by(|b| b.distance.total_cmp(&d))
        {
            Ok(i) => i,
            Err(i) => i.saturating_sub(1),
        };

        let next_idx = (idx + 1) % self.beads.len();
        let a = &self.beads[idx];
        let b = &self.beads[next_idx];

        let seg_len = if next_idx == 0 {
            (self.total_length - a.distance).max(1e-5)
        } else {
            (b.distance - a.distance).max(1e-5)
        };
        let alpha = ((d - a.distance) / seg_len).clamp(0.0, 1.0);

        let position = a.position.lerp(b.position, alpha);
        let tangent = a.tangent.lerp(b.tangent, alpha).normalize_or_zero();
        let normal = a.normal.lerp(b.normal, alpha).normalize_or_zero();
        let curvature = a.curvature + (b.curvature - a.curvature) * alpha;
        let width = a.width + (b.width - a.width) * alpha;
        let bank = a.bank + (b.bank - a.bank) * alpha;

        (
            idx,
            Bead {
                position,
                tangent,
                normal,
                curvature,
                distance: d,
                width,
                can_switch_lane: a.can_switch_lane && b.can_switch_lane,
                bank,
            },
        )
    }

    /// Distance of the next crossover gate within `within` metres, if any. The
    /// lane button only arms inside this window: outside it the press is ignored
    /// instead of waiting to fire at an unexpected place later in the lap.
    pub fn next_gate_ahead(&self, from: f32, within: f32) -> Option<f32> {
        let mut prev = self.sample_at_distance(from).1.can_switch_lane;
        let mut d = 1.0_f32;
        while d <= within {
            let now = self.sample_at_distance(from + d).1.can_switch_lane;
            if now && !prev {
                return Some(from + d);
            }
            prev = now;
            d += 1.0;
        }
        None
    }

    /// Nearest straight run behind `from`, where a rescued car can build speed again
    /// before the banked corner it fell off. Falls back to `from - max_back`.
    pub fn straight_before(&self, from: f32, max_back: f32) -> f32 {
        let mut d = from;
        let mut travelled = 0.0;
        while travelled < max_back {
            let (_, bead) = self.sample_at_distance(d);
            if bead.curvature < 0.012 && bead.bank < BANK_FALL_ANGLE {
                return d;
            }
            d -= 2.0;
            travelled += 2.0;
        }
        from - max_back
    }

    /// Returns the world-space centerline point of a slot lane at `lane_offset`.
    pub fn lane_world_position(&self, bead: &Bead, lane_offset: f32) -> Vec3 {
        let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
        bead.position + binormal * lane_offset
    }
}

/// Evaluates position, first derivative, and second derivative of a uniform Catmull-Rom segment.
fn eval_catmull_rom(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> (Vec3, Vec3, Vec3) {
    let t2 = t * t;
    let t3 = t2 * t;

    let a = -p0 + 3.0 * p1 - 3.0 * p2 + p3;
    let b = 2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3;
    let c = -p0 + p2;
    let d = 2.0 * p1;

    let pos = 0.5 * (a * t3 + b * t2 + c * t + d);
    let d1 = 0.5 * (3.0 * a * t2 + 2.0 * b * t + c);
    let d2 = 0.5 * (6.0 * a * t + 2.0 * b);

    (pos, d1, d2)
}

/// Draws glowing debug Beads, tangents, and lane-switch zones using Bevy Gizmos.
pub fn draw_debug_beads_system(
    mut gizmos: Gizmos,
    track: Res<TrackSpline>,
    config: Res<RaceConfig>,
) {
    if !config.show_debug_beads {
        return;
    }

    for (idx, bead) in track.beads.iter().enumerate() {
        // Sample every 2nd bead to keep the overlay crisp and fast.
        if idx % 2 != 0 {
            continue;
        }

        let risk_t = (bead.curvature / 0.14).clamp(0.0, 1.0);
        let color = if bead.can_switch_lane {
            Color::srgb(0.25, 1.0, 0.55)
        } else {
            Color::srgb(0.15 + 0.85 * risk_t, 0.85 * (1.0 - risk_t), 1.0 - 0.75 * risk_t)
        };

        let bead_pos = bead.position + bead.normal * 0.08;
        gizmos.sphere(Isometry3d::from_translation(bead_pos), 0.075, color);

        if idx % 6 == 0 {
            gizmos.line(
                bead_pos,
                bead_pos + bead.tangent * 0.55,
                Color::srgb(1.0, 0.92, 0.25),
            );
            gizmos.line(
                bead_pos,
                bead_pos + bead.normal * 0.4,
                Color::srgb(0.35, 0.75, 1.0),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_track_length_is_known() {
        let mut too_short = Vec::new();
        for preset in TrackPreset::ALL {
            let track = TrackSpline::from_preset(preset);
            let extent = track
                .beads
                .iter()
                .fold(0.0_f32, |m, b| m.max(b.position.x.abs()).max(b.position.z.abs()));
            println!(
                "{:<40} {:>6.0} m  extent {:>5.1} m",
                preset.display_name(),
                track.total_length,
                extent
            );
            if track.total_length <= 150.0 {
                too_short.push(preset.display_name());
            }
        }
        assert!(too_short.is_empty(), "too short: {too_short:?}");
    }

    #[test]
    fn layouts_do_not_cross_themselves() {
        // Loop and figure-8 tracks cross themselves on purpose, with height between.
        const LOOPS: [TrackPreset; 7] = [
            TrackPreset::FigureEightOverpass,
            TrackPreset::TwinLoop,
            TrackPreset::VertigoLoop,
            TrackPreset::VortexLeap,
            TrackPreset::SkylineGauntlet,
            TrackPreset::HyperloopMile,
            TrackPreset::NeonSpiral,
        ];
        for preset in TrackPreset::ALL {
            if LOOPS.contains(&preset) {
                continue;
            }
            let track = TrackSpline::from_preset(preset);
            let n = track.beads.len();
            let spacing = track.total_length / n as f32;
            let skip = (20.0 / spacing).ceil() as usize + 1;
            let mut bad = None;
            'outer: for i in 0..n {
                for j in (i + skip)..n {
                    if n - (j - i) < skip {
                        continue;
                    }
                    let a = track.beads[i].position;
                    let b = track.beads[j].position;
                    let flat = Vec2::new(a.x - b.x, a.z - b.z).length();
                    if flat < 2.0 && (a.y - b.y).abs() < 0.5 {
                        bad = Some((i, j, flat, (a.y - b.y).abs()));
                        break 'outer;
                    }
                }
            }
            assert!(
                bad.is_none(),
                "{} crosses itself at {:?}",
                preset.display_name(),
                bad.map(|(i, j, flat, dy)| (
                    i,
                    j,
                    flat,
                    dy,
                    track.beads[i].position,
                    track.beads[j].position
                ))
            );
        }
    }

    #[test]
    fn beads_spline_is_continuous_and_monotonic() {
        for preset in TrackPreset::ALL {
            let track = TrackSpline::from_preset(preset);
            assert!(track.beads.len() > 100);
            assert!(track.total_length > 50.0);

            for i in 1..track.beads.len() {
                assert!(
                    track.beads[i].distance > track.beads[i - 1].distance,
                    "Bead distances must strictly increase"
                );
                assert!(track.beads[i].tangent.is_normalized());
                assert!(track.beads[i].normal.is_normalized());
            }

            let max_curvature = track
                .beads
                .iter()
                .map(|b| b.curvature)
                .fold(0.0_f32, f32::max);
            assert!(
                max_curvature > 0.05,
                "Expected curves with measurable curvature"
            );
        }
    }

    #[test]
    fn sample_at_distance_wraps_cleanly() {
        let track = TrackSpline::from_preset(TrackPreset::FigureEightOverpass);
        let (_, b0) = track.sample_at_distance(5.0);
        let (_, b1) = track.sample_at_distance(5.0 + track.total_length);
        assert!((b0.position - b1.position).length() < 1e-3);
        assert!((b0.distance - b1.distance).abs() < 1e-3);
    }

    #[test]
    fn all_presets_have_realistic_bounded_curvature() {
        for preset in TrackPreset::ALL {
            let track = TrackSpline::from_preset(preset);
            let max_curvature = track
                .beads
                .iter()
                .map(|b| b.curvature)
                .fold(0.0_f32, f32::max);
            assert!(
                (0.05..=0.22).contains(&max_curvature),
                "{preset:?} max curvature {max_curvature:.4} is outside realistic [0.05, 0.22] bounds"
            );
        }
    }

    #[test]
    fn banked_presets_lean_harder_than_the_rest() {
        for preset in [TrackPreset::Velodrome, TrackPreset::Parabolica] {
            let track = TrackSpline::from_preset(preset);
            let max_bank = track.beads.iter().map(|b| b.bank).fold(0.0_f32, f32::max);
            assert!(
                max_bank > 0.7,
                "{preset:?} leans only {max_bank:.2} rad: a parabolica has to be steep"
            );
            let fastest = track
                .beads
                .iter()
                .map(|b| b.bank_min_speed())
                .fold(0.0_f32, f32::max);
            assert!(
                fastest > 8.0,
                "{preset:?} asks only {fastest:.1} m/s to hold the banking"
            );
            // The grid starts at distance 0, so the line must be on a straight.
            assert!(
                track.beads[0].bank < BANK_FALL_ANGLE,
                "{preset:?} starts the lap inside a banked turn"
            );
        }
        // Every other circuit keeps the shallow lean, so nothing else changes.
        let flat = TrackSpline::from_preset(TrackPreset::HighSpeedOval);
        assert!(flat.beads.iter().all(|b| b.bank <= 0.23));
    }

    #[test]
    fn a_rescue_finds_a_straight_with_a_run_up() {
        let track = TrackSpline::from_preset(TrackPreset::Velodrome);
        // Deep inside the banked end, walking back must reach the straight.
        let mut worst = 0;
        for bead in &track.beads {
            if bead.bank <= BANK_FALL_ANGLE {
                continue;
            }
            let back = track.straight_before(bead.distance, 90.0);
            let (_, flat) = track.sample_at_distance(back);
            assert!(
                flat.bank < BANK_FALL_ANGLE && flat.curvature < 0.012,
                "rescue point {back:.1}m is not a straight"
            );
            let gap = (bead.distance - back).rem_euclid(track.total_length);
            assert!(gap <= 90.5, "rescue point is {gap:.1}m behind the corner");
            worst = worst.max(1);
        }
        assert_eq!(worst, 1, "the velodrome has no banked section");
    }

    #[test]
    fn crossover_gates_are_rare_and_on_straights() {
        for preset in TrackPreset::ALL {
            let track = TrackSpline::from_preset(preset);
            let n = track.beads.len();
            for bead in track.beads.iter().filter(|b| b.can_switch_lane) {
                assert!(
                    bead.curvature < 0.029,
                    "{preset:?} puts a crossover gate inside a corner"
                );
            }
            let starts = (0..n)
                .filter(|&i| {
                    track.beads[i].can_switch_lane
                        && (i == 0 || !track.beads[i - 1].can_switch_lane)
                })
                .count();
            assert!(
                starts >= 4,
                "{preset:?} has only {starts} crossover gates on a {:.0} m lap",
                track.total_length
            );
            assert!(
                track.next_gate_ahead(0.0, 120.0).is_some(),
                "{preset:?} has no gate within 120 m of the start"
            );
        }
    }

    #[test]
    fn ribbon_frame_does_not_flip_around_the_lap() {
        for preset in TrackPreset::ALL {
            let track = TrackSpline::from_preset(preset);
            let n = track.beads.len();
            for i in 0..n {
                let a = &track.beads[i];
                let b = &track.beads[(i + 1) % n];
                let ba = a.tangent.cross(a.normal).normalize_or_zero();
                let bb = b.tangent.cross(b.normal).normalize_or_zero();
                let dot = ba.dot(bb);
                assert!(
                    dot > 0.6,
                    "{preset:?} lane frame flips at bead {i} ({dot:.2}): the inside lane becomes the outside"
                );
            }
        }
    }

    #[test]
    fn vertical_loop_track_rolls_the_car_upside_down() {
        let track = TrackSpline::from_preset(TrackPreset::VertigoLoop);
        // Parallel transport must carry the normal over the top of the loop.
        let inverted = track.beads.iter().filter(|b| b.normal.y < -0.55).count();
        assert!(inverted > 20, "no inverted beads on the vertical loop: {inverted}");
        for bead in &track.beads {
            assert!((bead.normal.length() - 1.0).abs() < 0.02, "normal not unit length");
            assert!(
                bead.normal.dot(bead.tangent).abs() < 0.05,
                "normal not perpendicular to tangent"
            );
        }
    }

    #[test]
    fn vertical_loop_curvature_stays_drivable() {
        let track = TrackSpline::from_preset(TrackPreset::VertigoLoop);
        // Only the loop reaches above 2 m; the hairpins are allowed to be tight.
        let max_loop_curvature = track
            .beads
            .iter()
            .filter(|b| b.position.y > 2.0)
            .map(|b| b.curvature)
            .fold(0.0_f32, f32::max);
        assert!(
            max_loop_curvature < 0.150,
            "VertigoLoop loop too tight to drive: max k={max_loop_curvature:.3}"
        );
    }

    #[test]
    fn canyon_jump_ramp_crest_is_not_corner_curvature() {
        let track = TrackSpline::from_preset(TrackPreset::CanyonJump);
        // On the ramp (y > 1.5) the lateral curvature must stay low, otherwise the AI
        // brakes for the jump instead of flying it.
        let max_ramp_curvature = track
            .beads
            .iter()
            .filter(|b| b.position.y > 1.5 && b.position.z > 15.0)
            .map(|b| b.curvature)
            .fold(0.0_f32, f32::max);
        assert!(
            max_ramp_curvature < 0.10,
            "ramp crest still counted as cornering: k={max_ramp_curvature:.3}"
        );
    }

    #[test]
    fn canyon_jump_has_a_crest_that_launches_at_speed() {
        let track = TrackSpline::from_preset(TrackPreset::CanyonJump);
        let mut peak = 0.0_f32;
        for i in 0..track.beads.len() {
            let (_, ahead) = track.sample_at_distance(track.beads[i].distance + 1.0);
            let (_, behind) = track.sample_at_distance(track.beads[i].distance - 1.0);
            let bead = track.beads[i];
            let k_v = -((ahead.tangent - behind.tangent) / 2.0).dot(bead.normal);
            if bead.normal.y > 0.55 {
                peak = peak.max(k_v);
            }
        }
        // 55 m/s^2 of required centripetal pull is the launch limit in physics.rs.
        let launch_speed = (55.0 / peak.max(1e-6)).sqrt();
        assert!(
            launch_speed < 35.0,
            "CanyonJump crest too soft: it needs {launch_speed:.1} m/s to launch (peak k_v={peak:.3})"
        );
    }
}
