use bevy::prelude::*;
use bevy_egui::egui;

use crate::car::{DeslotedState, DistanceOnTrack, SlotCar};
use crate::track::TrackSpline;

#[derive(Default, Clone, Copy)]
pub(super) struct TrackMapStats {
    pub(super) switch_count: usize,
    pub(super) max_curvature: f32,
}

/// Painted segments per track, so the layout is built once instead of every frame.
#[derive(Resource, Default)]
pub struct TrackMapCache {
    key: (usize, u32),
    segments: Vec<(Vec3, Vec3, egui::Color32)>,
    bounds: (f32, f32, f32, f32),
    stats: TrackMapStats,
}

/// Paints the track layout (and optional car dots) and returns the stats the menu shows.
/// The paddock preview and the live race radar share this one painter so they cannot drift.
pub(super) fn draw_track_map(
    ui: &mut egui::Ui,
    spline: &TrackSpline,
    height: f32,
    underlay: bool,
    cars: &[(&SlotCar, &DistanceOnTrack, &DeslotedState)],
    cache: &mut TrackMapCache,
) -> TrackMapStats {
    let width = ui.available_width().max(180.0);
    let (resp, painter) = ui.allocate_painter(egui::vec2(width, height), egui::Sense::hover());
    let rect = resp.rect;

    painter.rect_filled(rect, 8.0, egui::Color32::from_rgb(10, 14, 22));
    painter.rect_stroke(
        rect,
        8.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(42, 62, 92)),
        egui::StrokeKind::Inside,
    );

    if spline.beads.len() < 3 {
        return TrackMapStats::default();
    }

    let key = (spline.beads.len(), spline.total_length.to_bits());
    if cache.key != key {
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        let mut stats = TrackMapStats::default();
        for bead in &spline.beads {
            min_x = min_x.min(bead.position.x);
            max_x = max_x.max(bead.position.x);
            min_z = min_z.min(bead.position.z);
            max_z = max_z.max(bead.position.z);
            stats.switch_count += usize::from(bead.can_switch_lane);
            stats.max_curvature = stats.max_curvature.max(bead.curvature);
        }
        // Sample every third bead: the layout does not change within a track.
        const STEP: usize = 3;
        let n = spline.beads.len();
        cache.segments.clear();
        for i in (0..n).step_by(STEP) {
            let a = &spline.beads[i];
            let b = &spline.beads[(i + STEP) % n];
            let color = if a.curvature > 0.085 {
                egui::Color32::from_rgb(255, 145, 58)
            } else if a.can_switch_lane {
                egui::Color32::from_rgb(48, 224, 245)
            } else {
                egui::Color32::from_rgb(130, 155, 190)
            };
            cache.segments.push((a.position, b.position, color));
        }
        cache.bounds = (min_x, max_x, min_z, max_z);
        cache.stats = stats;
        cache.key = key;
    }

    let (min_x, max_x, min_z, max_z) = cache.bounds;
    let pad = 16.0;
    let span_x = (max_x - min_x).max(1.0);
    let span_z = (max_z - min_z).max(1.0);
    let scale = ((rect.width() - pad * 2.0) / span_x).min((rect.height() - pad * 2.0) / span_z);
    let cx = (min_x + max_x) * 0.5;
    let cz = (min_z + max_z) * 0.5;
    let center = rect.center();

    let to_screen = |p: Vec3| -> egui::Pos2 {
        egui::pos2(center.x + (p.x - cx) * scale, center.y + (p.z - cz) * scale)
    };

    for &(a, b, color) in &cache.segments {
        let (from, to) = (to_screen(a), to_screen(b));
        if underlay {
            painter.line_segment(
                [from, to],
                egui::Stroke::new(9.0_f32, egui::Color32::from_rgb(36, 44, 58)),
            );
        }
        painter.line_segment([from, to], egui::Stroke::new(3.0_f32, color));
    }

    // Start/Finish marker perpendicular to beads[0].
    let start_bead = &spline.beads[0];
    let p0 = to_screen(start_bead.position);
    let right_2d = egui::vec2(-start_bead.tangent.z, start_bead.tangent.x).normalized();
    painter.line_segment(
        [p0 - right_2d * 8.0, p0 + right_2d * 8.0],
        egui::Stroke::new(3.0_f32, egui::Color32::WHITE),
    );
    painter.circle_filled(p0, 3.5, egui::Color32::from_rgb(255, 72, 64));

    for &(car, dist, deslot) in cars {
        let (_, bead) = spline.sample_at_distance(dist.distance);
        let lat = if deslot.is_desloted {
            deslot.lateral_offset
        } else {
            car.lane_offset
        };
        let pos = to_screen(spline.lane_world_position(&bead, lat));
        let srgba = car.color.to_srgba();
        let c_col = egui::Color32::from_rgb(
            (srgba.red * 255.0) as u8,
            (srgba.green * 255.0) as u8,
            (srgba.blue * 255.0) as u8,
        );
        if deslot.is_desloted {
            painter.circle_stroke(
                pos,
                7.0,
                egui::Stroke::new(2.0_f32, egui::Color32::from_rgb(255, 65, 65)),
            );
        } else if car.is_player {
            painter.circle_stroke(pos, 6.5, egui::Stroke::new(2.0_f32, egui::Color32::WHITE));
        }
        painter.circle_filled(pos, if car.is_player { 4.8 } else { 3.8 }, c_col);
    }

    cache.stats
}
