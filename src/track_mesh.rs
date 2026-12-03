//! Ribbons, curbs, rails and crossovers: the meshes the track is drawn with.

use bevy::{
    asset::RenderAssetUsages,
    mesh::Indices,
    prelude::*,
    render::render_resource::PrimitiveTopology,
};

use crate::track::{Bead, TrackSpline};

/// Builds a closed track deck mesh with thickness along `Bead::normal`.
pub(super) fn build_ribbon_mesh(
    track: &TrackSpline,
    center_offset: f32,
    width_scale: f32,
    top_lift: f32,
    thickness: f32,
) -> Mesh {
    let count = track.beads.len();
    let mut positions = Vec::with_capacity(count * 4);
    let mut normals = Vec::with_capacity(count * 4);
    let mut uvs = Vec::with_capacity(count * 4);
    let mut indices = Vec::with_capacity(count * 24);

    for (i, bead) in track.beads.iter().enumerate() {
        let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
        let half_w = bead.width * 0.5 * width_scale;
        let center = bead.position + binormal * center_offset + bead.normal * top_lift;
        let v_coord = i as f32 * 0.25;

        let top_left = center - binormal * half_w;
        let top_right = center + binormal * half_w;
        let bot_left = top_left - bead.normal * thickness;
        let bot_right = top_right - bead.normal * thickness;

        positions.push(top_left.to_array());
        positions.push(top_right.to_array());
        positions.push(bot_left.to_array());
        positions.push(bot_right.to_array());

        let n = bead.normal.to_array();
        normals.extend_from_slice(&[n, n, [-n[0], -n[1], -n[2]], [-n[0], -n[1], -n[2]]]);
        uvs.extend_from_slice(&[[0.0, v_coord], [1.0, v_coord], [0.0, v_coord], [1.0, v_coord]]);
    }

    for i in 0..count {
        let next = (i + 1) % count;
        let a = (i * 4) as u32;
        let b = (next * 4) as u32;

        // Top surface
        indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        // Left side
        indices.extend_from_slice(&[a + 2, a, b + 2, a, b, b + 2]);
        // Right side
        indices.extend_from_slice(&[a + 1, a + 3, b + 1, a + 3, b + 3, b + 1]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Builds a thin strip along a fixed lateral offset, including only segments matching `include_seg`.
pub(super) fn build_filtered_strip_mesh<F>(
    track: &TrackSpline,
    offset: f32,
    half_width: f32,
    lift: f32,
    mut include_seg: F,
) -> Mesh
where
    F: FnMut(usize, &Bead) -> bool,
{
    let count = track.beads.len();
    let mut positions = Vec::with_capacity(count * 2);
    let mut normals = Vec::with_capacity(count * 2);
    let mut uvs = Vec::with_capacity(count * 2);
    let mut indices = Vec::with_capacity(count * 6);

    for (i, bead) in track.beads.iter().enumerate() {
        let binormal = bead.tangent.cross(bead.normal).normalize_or_zero();
        let center = bead.position + binormal * offset + bead.normal * lift;
        let v_coord = i as f32 * 0.25;

        positions.push((center - binormal * half_width).to_array());
        positions.push((center + binormal * half_width).to_array());
        let n = bead.normal.to_array();
        normals.push(n);
        normals.push(n);
        uvs.push([0.0, v_coord]);
        uvs.push([1.0, v_coord]);
    }

    for (i, bead) in track.beads.iter().enumerate().take(count) {
        if !include_seg(i, bead) {
            continue;
        }
        let next = (i + 1) % count;
        let a = (i * 2) as u32;
        let b = (next * 2) as u32;
        indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Builds a continuous thin strip along a fixed lateral offset on the track surface.
pub(super) fn build_strip_mesh(track: &TrackSpline, offset: f32, half_width: f32, lift: f32) -> Mesh {
    build_filtered_strip_mesh(track, offset, half_width, lift, |_, _| true)
}

/// Builds a strip highlighting straight crossover Bead zones where lane switching is permitted.
pub(super) fn build_switch_zone_strip_mesh(
    track: &TrackSpline,
    offset: f32,
    half_width: f32,
    lift: f32,
) -> Mesh {
    build_filtered_strip_mesh(track, offset, half_width, lift, |_, bead| {
        bead.can_switch_lane
    })
}

/// Builds alternating red and white FIA-style checkered curb meshes along a lateral offset.
pub(super) fn build_checkered_curb_meshes(
    track: &TrackSpline,
    offset: f32,
    half_width: f32,
    lift: f32,
) -> (Mesh, Mesh) {
    let red = build_filtered_strip_mesh(track, offset, half_width, lift, |i, _| (i / 2) % 2 == 0);
    let white = build_filtered_strip_mesh(track, offset, half_width, lift, |i, _| (i / 2) % 2 == 1);
    (red, white)
}

/// Builds diagonal X-crossover digital flipper rails connecting lanes 0 and 1 across switchable zones.
pub(super) fn build_x_crossover_rails_mesh(track: &TrackSpline, half_width: f32, lift: f32) -> Mesh {
    let count = track.beads.len();
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    let l0 = track.lane_offsets[0];
    let l1 = track.lane_offsets[1];

    let mut push_diag = |a: &Bead, b: &Bead, off_a: f32, off_b: f32| {
        let bin_a = a.tangent.cross(a.normal).normalize_or_zero();
        let bin_b = b.tangent.cross(b.normal).normalize_or_zero();
        let ca = a.position + bin_a * off_a + a.normal * lift;
        let cb = b.position + bin_b * off_b + b.normal * lift;
        let base = positions.len() as u32;

        positions.push((ca - bin_a * half_width).to_array());
        positions.push((ca + bin_a * half_width).to_array());
        positions.push((cb - bin_b * half_width).to_array());
        positions.push((cb + bin_b * half_width).to_array());

        let na = a.normal.to_array();
        let nb = b.normal.to_array();
        normals.extend_from_slice(&[na, na, nb, nb]);
        uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base + 1, base + 3, base + 2]);
    };

    for (i, bead) in track.beads.iter().enumerate().take(count) {
        if !bead.can_switch_lane {
            continue;
        }
        // One X per gate, from the first bead of the window to the last one.
        if i > 0 && track.beads[i - 1].can_switch_lane {
            continue;
        }
        let mut last = i;
        while last + 1 < count && track.beads[last + 1].can_switch_lane && last - i < 6 {
            last += 1;
        }
        let b = &track.beads[last];
        push_diag(bead, b, l0, l1);
        push_diag(bead, b, l1, l0);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

pub(crate) fn append_vertical_loop(points: &mut Vec<Vec3>, base: Vec3, radius: f32, steps: usize) {
    // Start exactly at the bottom of the circle so the straight runs into the loop
    // tangentially (zero curvature jump), and stop just short of the bottom on exit.
    let start = -std::f32::consts::FRAC_PI_2;
    let sweep = std::f32::consts::TAU - 0.30;
    for i in 0..=steps {
        let a = start + sweep * (i as f32 / steps as f32);
        points.push(base + Vec3::new(radius * a.cos(), radius * (a.sin() + 1.0), 0.0));
    }
}
