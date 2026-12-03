use crate::geometry::Point;
use std::f32::consts::PI;

/// Corners of a regular polygon centred in grid slot `(r, c)`, shifted by `(xs, ys)`.
pub(crate) fn regular_polygon(
    (margin, border, radius): (f32, f32, f32),
    (width, height): (f32, f32),
    sides: u8,
    rotation: f32,
    (r, c): (usize, usize),
    (xs, ys): (f32, f32),
) -> Vec<Point> {
    let (x0, y0) = (
        margin + c as f32 * (border + width) + width / 2. + xs,
        margin + r as f32 * (border + height) + height / 2. + ys,
    );

    (0..sides)
        .map(|i| {
            let angle = i as f32 / sides as f32 * PI * 2. + rotation.to_radians();
            (x0 + radius * angle.cos(), y0 + radius * angle.sin())
        })
        .collect()
}
