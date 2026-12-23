//! Colours and mesh pieces shared by the drawing code.

use super::*;
use crate::util::edges;

/// `fill` moved toward `background`, keeping `kept` of the way from it; colours are premultiplied,
/// so the background is taken at the fill's alpha.
pub(super) fn toward(fill: Color32, background: Color32, kept: f32) -> Color32 {
    if kept >= 1.0 {
        return fill;
    }
    let [r, g, b, a] = fill.to_array();
    let channel = |channel: u8, background: u8| {
        let background = (background as u16 * a as u16 / 255) as u8;
        fade(channel as f32, background, kept).clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_premultiplied(
        channel(r, background.r()),
        channel(g, background.g()),
        channel(b, background.b()),
        a,
    )
}

/// Adds a bar `width` thick from `a` to `b`, reaching half its width past each end so that bars
/// meeting at a corner leave no notch.
pub(super) fn bar(mesh: &mut Mesh, a: Pos2, b: Pos2, width: f32, fill: Color32) {
    let along = (b - a).normalized() * (width / 2.0);
    let across = along.rot90();
    let base = mesh.vertices.len() as u32;
    for pos in [a - along + across, b + along + across, b + along - across, a - along - across] {
        mesh.vertices.push(epaint::Vertex {
            pos,
            uv: epaint::WHITE_UV,
            color: fill,
        });
    }
    mesh.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
}

/// How far food out of reach fades into the passages.
pub(super) const STRANDED: f32 = 0.6;

/// The snake's body, from its own colour at 0 to the tail's at 255, in steps that look even.
pub(super) fn body_shade(scheme: &ColorScheme, level: u8) -> Color32 {
    let (body, tail) = (cli::oklab(scheme.color_snake_body), cli::oklab(scheme.color_snake_tail));
    let along = f64::from(level) / 255.0;
    match level {
        0 => color(scheme.color_snake_body),
        u8::MAX => color(scheme.color_snake_tail),
        _ => color(cli::from_oklab([0, 1, 2].map(|axis| body[axis] + (tail[axis] - body[axis]) * along))),
    }
}

pub(super) fn fill(scheme: &ColorScheme, cell: i8, mark: Option<Mark>) -> Color32 {
    let Some(mark) = mark else {
        return color(match cell {
            OPEN => scheme.color_open,
            BLOCK => scheme.color_block,
            _ => scheme.color_bg,
        });
    };
    match mark {
        Mark::Open => color(scheme.color_open),
        Mark::Block => color(scheme.color_block),
        Mark::Source => color(scheme.color_source),
        Mark::Destination => color(scheme.color_destination),
        Mark::Visiting(rank) => {
            let age = Rank::MAX.saturating_sub(rank) as f32 / GRADIENT_STEPS;
            mix(color(scheme.color_visiting_peak), color(scheme.color_visiting), age)
        }
        Mark::Traversed => color(scheme.color_traversed),
        Mark::Path => color(scheme.color_path),
        Mark::BestPath => shade(color(scheme.color_path), scheme),
        Mark::Heat(level) => color(blend(scheme.color_heat_low, scheme.color_heat_high, level)),
        // The trail, the route and the trail's peak, which every theme keeps apart from each other
        // and from passages and walls.
        Mark::Reached(Share::First) => color(scheme.color_visiting),
        Mark::Reached(Share::Second) => color(scheme.color_path),
        Mark::Reached(Share::Both) => color(scheme.color_visiting_peak),
        // The trail's peak stands out from the heat scale the measured cells are drawn in.
        Mark::Landmark => color(scheme.color_visiting_peak),
        Mark::Measured(level) => color(blend(scheme.color_heat_low, scheme.color_heat_high, level)),
        Mark::SnakeHead => color(scheme.color_snake_head),
        Mark::Mouse => color(scheme.color_mouse_coat),
        Mark::SnakeBody(level) => body_shade(scheme, level),
        Mark::Food(true) => color(scheme.color_food),
        // Out of reach: faded most of the way into the passages.
        Mark::Food(false) => mix(color(scheme.color_food), color(scheme.color_open), STRANDED),
        // Neither a wall nor a passage, so halfway between them.
        Mark::Unseen => mix(color(scheme.color_open), color(scheme.color_block), 0.5),
        Mark::Leg(rank) => mix(color(scheme.color_path), color(scheme.color_open), leg_fade(rank)),
    }
}

/// Draws the ring that points out a new end at `at`, `progress` of the way through its time: it
/// closes in from [`FLASH_REACH`] points out, slowing as it comes, and settles with its inner side
/// `settle` points from the middle, past the cells next to the end, fading as it goes.
pub(super) fn draw_flash(painter: &egui::Painter, at: Pos2, paint: Color32, edge: Color32, settle: f32, progress: f32) {
    let progress = progress.clamp(0.0, 1.0);
    let closing = 1.0 - (1.0 - progress).powi(3);
    let (halo, width) = (2.5, 1.5);
    let radius = settle + halo / 2.0 + (1.0 - closing) * FLASH_REACH;
    // Fully there for the first part, then fading out.
    let shown = ((1.0 - progress) / 0.6).min(1.0);
    painter.circle_stroke(at, radius, Stroke::new(halo, edge.gamma_multiply(shown)));
    painter.circle_stroke(at, radius, Stroke::new(width, paint.gamma_multiply(shown)));
}

/// Triangles covering the `count` corners from `base`: a fan, or for a ring cell, which is not
/// convex, its two arcs joined piece by piece.
pub(super) fn triangulate(ring: bool, base: u32, corners: &[Point], indices: &mut Vec<u32>) {
    if ring {
        clip_ears(base, corners, indices);
    } else {
        for i in 1..(corners.len() as u32).saturating_sub(1) {
            indices.extend([base, base + i, base + i + 1]);
        }
    }
}

/// Triangles covering a simple polygon that need not be convex, such as a ring cell with rounded
/// corners: each cuts off a corner whose triangle holds no other corner.
pub(super) fn clip_ears(base: u32, corners: &[Point], indices: &mut Vec<u32>) {
    let cross = |a: Point, b: Point, c: Point| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let area: f32 = edges(corners).map(|(a, b)| cross((0.0, 0.0), a, b)).sum();
    let turn = area.signum();
    let mut left: Vec<usize> = (0..corners.len()).collect();
    while left.len() > 3 {
        let m = left.len();
        let ear = (0..m).find(|&k| {
            let (a, b, c) = (corners[left[(k + m - 1) % m]], corners[left[k]], corners[left[(k + 1) % m]]);
            let turned = cross(a, b, c) * turn;
            // A corner on a straight line goes without a triangle.
            turned.abs() <= f32::EPSILON
                || turned > 0.0
                    && left.iter().all(|&i| {
                        let p = corners[i];
                        p == a
                            || p == b
                            || p == c
                            || cross(a, b, p) * turn < 0.0
                            || cross(b, c, p) * turn < 0.0
                            || cross(c, a, p) * turn < 0.0
                    })
        });
        let Some(k) = ear else { break };
        let (a, b, c) = (left[(k + m - 1) % m], left[k], left[(k + 1) % m]);
        if cross(corners[a], corners[b], corners[c]).abs() > f32::EPSILON {
            indices.extend([base + a as u32, base + b as u32, base + c as u32]);
        }
        left.remove(k);
    }
    if let [a, b, c] = left[..] {
        indices.extend([base + a as u32, base + b as u32, base + c as u32]);
    }
}

/// How wide a typical cell is: the square root of the cells' mean area.
/// The typical cell's side, in points, at 100% zoom. A 45 × 56 hexagon maze fits a 1041 × 780
/// canvas at about 100%.
pub(super) const CELL_UNIT: f32 = 14.8;

pub(super) fn typical_size(polygons: &[Vec<Point>]) -> f32 {
    let areas: Vec<f32> = polygons
        .iter()
        .filter(|polygon| polygon.len() >= 3)
        .map(|polygon| {
            let twice: f32 = edges(polygon).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
            twice.abs() / 2.0
        })
        .collect();
    if areas.is_empty() {
        1.0
    } else {
        (areas.iter().sum::<f32>() / areas.len() as f32).sqrt()
    }
}

pub(super) fn centre(points: &[Point]) -> Point {
    let sum = points.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
    (sum.0 / points.len() as f32, sum.1 / points.len() as f32)
}

/// Black or white, whichever reads on `background`.
pub(in crate::gui) fn contrast(background: Color32) -> Color32 {
    if egui::Rgba::from(background).intensity() > 0.18 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

/// How far a leg of the snake's way fades into the passages: the leg walked now not at all, the next 0.15,
/// and 0.05 more for each after it.
pub(super) fn leg_fade(rank: u8) -> f32 {
    if rank == 0 { 0.0 } else { 0.15 + 0.05 * f32::from(rank - 1) }
}

pub(super) fn mix(from: Color32, to: Color32, amount: f32) -> Color32 {
    from.lerp_to_gamma(to, amount.clamp(0.0, 1.0))
}

/// A shade of `paint` that tells apart a mark drawn from it, such as the best path from the path:
/// `paint` mixed towards white or black, whichever leaves it further from both passages and walls,
/// while still visibly different from `paint`. In a dark scheme that is lighter, and in a light
/// one usually darker; a colour between the passages and the walls goes towards the one it is
/// further from.
pub(super) fn shade(paint: Color32, scheme: &ColorScheme) -> Color32 {
    let hex = crate::gui::look::packed;
    let base = hex(paint);
    let score = |shade: Color32| {
        let shade = hex(shade);
        if apart(shade, base) < 0.08 {
            return -1.0;
        }
        cli::contrast(shade, scheme.color_open).min(cli::contrast(shade, scheme.color_block))
    };
    [0.55, 0.45, 0.3]
        .into_iter()
        .flat_map(|amount| [Color32::WHITE, Color32::BLACK].map(|to| mix(paint, to, amount)))
        .max_by(|a, b| score(*a).total_cmp(&score(*b)))
        .expect("there are candidates")
}
