//! Drawing the mouse from above: a pointed leaf with two round ears and a fine tail.

use super::snake::{Part, Parts};
use super::*;

/// How far the mouse reaches around its cell's middle, in cells: larger than its cell, to be found among many rooms.
const REACH: f32 = 0.6;
/// The same where a cell is only a few pixels.
const BOLD_REACH: f32 = 0.75;
/// The ring that stands for a mouse, or a snake's head, too small to draw, in pixels.
const RING: f32 = 3.5;

/// A shape from two circles and the tangents between them, along the way the mouse looks: where each middle is, and its
/// radius. Growing both radii moves its outline out evenly.
#[derive(Clone, Copy)]
struct Drop {
    back: (f32, f32),
    front: (f32, f32),
}

/// The body, from the round back to the nose, for a mouse that reaches 1 around its middle.
const BODY: Drop = Drop {
    back: (-0.32, 0.6),
    front: (1.12, 0.1),
};
/// How far ahead and aside the ears are, and their radius.
const EAR: (f32, f32, f32) = (0.12, 0.62, 0.4);
const EYE: (f32, f32, f32) = (0.55, 0.2, 0.1);
/// The tail, from under the back to its tip, and how it narrows.
const TAIL: ((f32, f32), (f32, f32)) = ((-0.7, 0.11), (-1.9, 0.05));

/// Where a mouse is and which way it looks: across is a quarter turn from ahead.
#[derive(Clone, Copy)]
struct Pose {
    middle: Pos2,
    ahead: Vec2,
    /// How far it reaches, in points.
    reach: f32,
}

impl Pose {
    fn at(&self, ahead: f32, across: f32) -> Pos2 {
        self.middle + (self.ahead * ahead + self.ahead.rot90() * across) * self.reach
    }

    /// The outline of a drop, `grow` points larger all around.
    fn drop(&self, shape: Drop, grow: f32) -> Vec<Pos2> {
        const HALF: usize = 12;
        let Drop { back, front } = shape;
        // The tangents touch both circles at this angle from the way ahead.
        let touch = ((back.1 - front.1) / (front.0 - back.0)).clamp(-1.0, 1.0).acos();
        let arc = |(ahead, radius): (f32, f32), from: f32, to: f32| {
            (0..=HALF).map(move |step| {
                let angle = from + (to - from) * step as f32 / HALF as f32;
                let out = self.ahead * angle.cos() + self.ahead.rot90() * angle.sin();
                self.at(ahead, 0.0) + out * (radius * self.reach + grow)
            })
        };
        let turn = std::f32::consts::TAU;
        arc(front, -touch, touch).chain(arc(back, touch, turn - touch)).collect()
    }
}

impl Scene<'_> {
    /// A mouse on `middle` looking `toward`, with as much of it as its size has room for.
    pub(super) fn mouse_parts(&self, middle: Pos2, toward: Vec2) -> Parts {
        let size = self.cell_size * self.view.scale;
        let pose = Pose {
            middle,
            ahead: toward.normalized(),
            reach: size * if self.detail == Detail::Bold { BOLD_REACH } else { REACH },
        };
        let [coat, accent, tail] =
            [self.scheme.color_mouse_coat, self.scheme.color_mouse_accent, self.scheme.color_mouse_tail].map(color);
        if self.detail == Detail::Locator {
            return self.locator(middle, Some(pose.ahead), coat, &self.dress.mouse, Part::Coat);
        }
        let pixel = 1.0 / self.density;
        let polygon = |points: Vec<Pos2>, paint: Color32| Shape::convex_polygon(points, paint, Stroke::NONE);
        let ears = [-1.0, 1.0].map(|side| pose.at(EAR.0, EAR.1 * side));
        // The tail first, so that its root lies under the coat; at least a pixel and a half wide.
        let least = 0.75 * pixel / pose.reach;
        let ((root, wide), (tip, fine)) = if self.detail == Detail::Bold { (TAIL.0, (-1.5, 0.05)) } else { TAIL };
        let tail_shape = Drop {
            back: (tip, fine.max(least)),
            front: (root, wide.max(least)),
        };
        let lines: Vec<(f32, Color32)> = self.dress.mouse.lines(self.detail, self.density).collect();
        let mut parts = vec![];
        // One outline around the whole animal: each line under everything the next one lies on.
        for &(grow, paint) in &lines {
            parts.push((Part::Tail, polygon(pose.drop(tail_shape, grow), paint)));
            parts.push((Part::Coat, polygon(pose.drop(BODY, grow), paint)));
            parts.extend(ears.map(|ear| (Part::Coat, Shape::circle_filled(ear, EAR.2 * pose.reach + grow, paint))));
        }
        parts.push((Part::Tail, polygon(pose.drop(tail_shape, 0.0), tail)));
        parts.push((Part::Coat, polygon(pose.drop(BODY, 0.0), coat)));
        parts.extend(ears.map(|ear| (Part::Coat, Shape::circle_filled(ear, EAR.2 * pose.reach, coat))));
        if self.detail == Detail::Bold {
            return parts;
        }
        // The nose and the insides of the ears, larger where pixels are few, and with a line around them where they are
        // too like the coat.
        let hex = crate::gui::look::packed;
        let alike = cli::contrast(hex(accent), hex(coat)) < rim::EDGE;
        let line = Stroke::new(if alike { pixel } else { 0.0 }, ink(coat, self.scheme));
        let (inner, nose) = if self.detail == Detail::Full { (0.25, 0.15) } else { (0.27, 0.19) };
        let spots = [(ears[0], inner), (ears[1], inner), (pose.at(BODY.front.0 - 0.02, 0.0), nose)];
        parts.extend(spots.map(|(at, radius)| {
            (
                Part::Accent,
                Shape::from(epaint::CircleShape {
                    center: at,
                    radius: radius * pose.reach,
                    fill: accent,
                    stroke: line,
                }),
            )
        }));
        // At least a pixel each, or they blur away.
        let eye = (EYE.2 * pose.reach).max(1.2 * pixel);
        let apart = EYE.1.max((eye + 0.4 * pixel) / pose.reach);
        let eyes = [-1.0, 1.0].map(|side| pose.at(EYE.0, apart * side));
        parts.extend(eyes.map(|at| (Part::Eyes, Shape::circle_filled(at, eye, ink(coat, self.scheme)))));
        parts
    }

    /// A ring around a walker's place, which it leaves in sight, with a point the way it looks if it is known.
    pub(super) fn locator(&self, middle: Pos2, ahead: Option<Vec2>, paint: Color32, rim: &Rim, part: Part) -> Parts {
        let pixel = 1.0 / self.density;
        let (ring, line) = (RING * pixel, 1.5 * pixel);
        let point = ahead.map(|ahead| {
            let (side, base) = (ahead.rot90() * ring * 0.7, middle + ahead * ring * 1.3);
            vec![base + side, base - side, middle + ahead * ring * 2.9]
        });
        let mut parts = vec![];
        for (grow, paint) in rim.lines(self.detail, self.density).chain([(0.0, paint)]) {
            if let Some(point) = &point {
                let edge = Stroke::new(2.0 * grow, paint);
                parts.push((part, Shape::convex_polygon(point.clone(), paint, edge)));
            }
            parts.push((part, Shape::circle_stroke(middle, ring, Stroke::new(line + 2.0 * grow, paint))));
        }
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(ahead: Vec2) -> Pose {
        Pose {
            middle: Pos2::new(50.0, 40.0),
            ahead,
            reach: 10.0,
        }
    }

    #[test]
    fn the_nose_turns_with_the_mouse_around_a_middle_that_stays() {
        for ahead in [vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(-0.6, 0.8)] {
            let pose = pose(ahead);
            assert_eq!(pose.at(0.0, 0.0), pose.middle);
            let outline = pose.drop(BODY, 0.0);
            let nose = outline
                .iter()
                .max_by(|a, b| (**a - pose.middle).length().total_cmp(&(**b - pose.middle).length()));
            let way = (*nose.unwrap() - pose.middle).normalized();
            assert!(way.dot(ahead) > 0.99, "{ahead:?}: {way:?}");
        }
    }

    #[test]
    fn a_drop_is_convex_and_grows_evenly() {
        let pose = pose(vec2(0.8, 0.6));
        let (small, large) = (pose.drop(BODY, 0.0), pose.drop(BODY, 3.0));
        for (a, b) in small.iter().zip(&large) {
            assert!((a.distance(*b) - 3.0).abs() < 1e-3);
        }
        for at in 0..small.len() {
            let [a, b, c] = [0, 1, 2].map(|step| small[(at + step) % small.len()]);
            let turn = (b - a).x * (c - b).y - (b - a).y * (c - b).x;
            assert!(turn <= 1e-3, "every corner turns the same way: {at}: {turn}");
        }
    }
}
