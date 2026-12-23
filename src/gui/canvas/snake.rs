//! Drawing the snake and the gliding player.

use super::*;
use crate::util::edges;

/// Parts further apart than this many cells jump rather than slide.
const JUMP: f32 = 1.6;

/// A part of what walks the maze that the eye has to find.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(in crate::gui) enum Part {
    Food,
    Body,
    Head,
    /// The mouse's body and ears.
    Coat,
    /// The insides of the mouse's ears, and its nose.
    Accent,
    /// The mouse's.
    Tail,
    Eyes,
}

/// Shapes by the part they show, the last on top.
pub(super) type Parts = Vec<(Part, Shape)>;

impl Scene<'_> {
    /// The snake and its food a point bigger than their cells, drawn over their neighbours: the body, then the food,
    /// then the head on top; each from its cell as drawn, so the effects still show.
    pub(super) fn draw_snake(&self, cache: &MeshCache, painter: &egui::Painter, mesh: &Mesh) {
        let (Some(world), Some(shown)) = (cache.world(), cache.shown()) else {
            return;
        };
        let gliding = self.glide.is_some();
        let layer = |mark: &Option<Mark>| match mark {
            Some(Mark::SnakeBody(_)) if !gliding => Some(0),
            Some(Mark::Food(_)) if !gliding => Some(1),
            Some(Mark::SnakeHead) if !gliding => Some(2),
            _ => None,
        };
        let mut cells: Vec<(usize, u8)> = (self.marks.iter().enumerate())
            .filter_map(|(index, mark)| Some((index, layer(mark)?)))
            .collect();
        cells.sort_by_key(|&(_, layer)| layer);
        let grow = 1.0;
        for (index, _) in cells {
            let (start, count) = shown.spot(world, index);
            let Some(cell) = mesh.vertices.get(start as usize..(start + count) as usize) else {
                continue;
            };
            if cell.len() < 3 {
                continue;
            }
            let points: Vec<Pos2> = cell.iter().map(|vertex| vertex.pos).collect();
            let centre = points.iter().fold(Vec2::ZERO, |sum, p| sum + p.to_vec2()) / points.len() as f32;
            let centre = centre.to_pos2();
            // How far the nearest side is from the middle: moving every corner by grow / inradius of the way
            // moves each side about a point.
            let inradius = edges(&points)
                .map(|(a, b)| {
                    let side = b - a;
                    ((centre - a).x * side.y - (centre - a).y * side.x).abs() / side.length().max(f32::EPSILON)
                })
                .fold(f32::INFINITY, f32::min);
            if !inradius.is_finite() || inradius <= 1.0 {
                continue;
            }
            let factor = (inradius + grow) / inradius;
            let moved: Vec<Pos2> = points.iter().map(|&p| centre + (p - centre) * factor).collect();
            painter.add(Shape::convex_polygon(moved, cell[0].color, egui::Stroke::NONE));
        }
        if let Some(glide) = self.glide {
            painter.extend(self.glide_parts(glide).into_iter().map(|(_, shape)| shape));
        }
    }

    /// The snake as one rounded body riding its own track at a steady pace: each part slides along the line from
    /// where it was to where it is, and the body bends only at the cells it passes through, so it never cuts a
    /// corner or wobbles. The head's colour turns to the body's along it, thinning to the tail; parts that jump,
    /// across a wrapped edge or a shortcut, do not slide.
    pub(super) fn glide_parts(&self, glide: &Glide) -> Parts {
        let size = self.cell_size * self.view.scale;
        let jump = size * JUMP;
        let centre = |node: &Node| self.part_at(node);
        let points = self.glide_points(glide);
        let mut parts = self.food_parts();
        let last = glide.body.len().saturating_sub(1).max(1) as f32;
        let (head, body, tail) =
            (self.scheme.color_snake_head, self.scheme.color_snake_body, self.scheme.color_snake_tail);
        // The head is its own colour; behind it the body fades from its colour to the tail's.
        let colour = |at: f32| {
            if at < 0.5 {
                color(head)
            } else {
                let along = ((at - 1.0).max(0.0) / (last - 1.0).max(1.0)).min(1.0);
                color(blend(body, tail, (along * 255.0) as u8))
            }
        };
        let radius = |at: f32| size * (0.42 - 0.12 * at.min(last) / last);
        let mut tube = Mesh::default();
        for at in (0..points.len()).rev() {
            let Some((a, ua)) = points[at] else { continue };
            parts.push((Part::Body, Shape::circle_filled(a, radius(ua), colour(ua))));
            let Some((b, ub)) = points.get(at + 1).copied().flatten() else {
                continue;
            };
            let along = b - a;
            if along.length() > jump || along.length() < f32::EPSILON {
                continue;
            }
            let side = along.normalized().rot90();
            let base = tube.vertices.len() as u32;
            let (ra, rb) = (radius(ua), radius(ub));
            tube.colored_vertex(a + side * ra, colour(ua));
            tube.colored_vertex(a - side * ra, colour(ua));
            tube.colored_vertex(b - side * rb, colour(ub));
            tube.colored_vertex(b + side * rb, colour(ub));
            tube.add_triangle(base, base + 1, base + 2);
            tube.add_triangle(base, base + 2, base + 3);
        }
        parts.push((Part::Body, Shape::mesh(tube)));
        // The head a little bigger, over the body, with eyes looking where it goes.
        let Some(Some((front, _))) = points.first() else { return parts };
        let r = size * 0.48;
        if let Some(look) = glide.look {
            // Larger than its cell, to be found on a maze of many rooms.
            parts.extend(self.mouse_parts(*front, look, r * 1.25));
            return parts;
        }
        parts.push((Part::Head, Shape::circle_filled(*front, r, colour(0.0))));
        let toward = glide
            .body
            .first()
            .and_then(centre)
            .zip(glide.before.first().and_then(centre))
            .map(|(now, was)| now - was)
            .filter(|step| step.length() > f32::EPSILON && step.length() <= jump)
            .or_else(|| points.get(1).copied().flatten().map(|(next, _)| *front - next))
            .filter(|step| step.length() > f32::EPSILON);
        if let Some(toward) = toward {
            parts.extend(self.eye_parts(*front, toward, r));
        }
        parts
    }

    /// Where the last piece of the body is on screen.
    #[cfg(test)]
    pub(super) fn glide_tip(&self, glide: &Glide) -> Option<Pos2> {
        Some(
            self.glide_points(glide)
                .into_iter()
                .flatten()
                .max_by(|a, b| a.1.total_cmp(&b.1))?
                .0,
        )
    }

    /// Where a body part's cell is on screen.
    fn part_at(&self, node: &Node) -> Option<Pos2> {
        let at = self.centres.get(node.row * self.maze.cols() + node.col)?;
        Some(self.to_screen(*at))
    }

    /// The track of the body from the head back: each point with how far down the body it is, in parts; none where
    /// the body breaks.
    fn glide_points(&self, glide: &Glide) -> Vec<Option<(Pos2, f32)>> {
        let jump = self.cell_size * self.view.scale * JUMP;
        let centre = |node: &Node| self.part_at(node);
        let t = glide.along.clamp(0.0, 1.0);
        let mut points: Vec<Option<(Pos2, f32)>> = vec![];
        for (at, node) in glide.body.iter().enumerate() {
            let Some(now) = centre(node) else {
                points.push(None);
                continue;
            };
            let was = glide.before.get(at).or(glide.before.last()).and_then(centre);
            let slides = was.filter(|was| was.distance(now) <= jump);
            points.push(Some((slides.map_or(now, |was| was.lerp(now, t)), at as f32)));
            // The cell it came from is where the track bends on the way to the next part.
            let next = glide.body.get(at + 1).and_then(centre);
            if let (Some(was), Some(next)) = (slides, next)
                && was.distance(next) <= jump
                && t < 1.0
            {
                points.push(Some((was, at as f32 + t)));
            }
        }
        points
    }

    /// The food as round pieces, with a shine, out-of-reach food faded as on its cell.
    fn food_parts(&self) -> Parts {
        let size = self.cell_size * self.view.scale;
        let mut parts = vec![];
        for (index, mark) in self.marks.iter().enumerate() {
            let Some(mark @ Mark::Food(_)) = *mark else { continue };
            let Some(&at) = self.centres.get(index) else { continue };
            let (at, r) = (self.to_screen(at), size * 0.52);
            let paint = fill(self.scheme, OPEN, Some(mark));
            let shine = mix(paint, Color32::WHITE, 0.55);
            parts.push((Part::Food, Shape::circle_filled(at, r, paint)));
            parts.push((Part::Food, Shape::circle_filled(at + vec2(-0.35, -0.35) * r, r * 0.28, shine)));
        }
        parts
    }

    /// A mouse from above, looking `toward`: a tail, two round ears, a nose and eyes on a body of radius `r`.
    fn mouse_parts(&self, front: Pos2, toward: Vec2, r: f32) -> Parts {
        let (ahead, side) = (toward.normalized(), toward.normalized().rot90());
        let coat = color(self.scheme.color_mouse_coat);
        let pink = color(self.scheme.color_mouse_accent);
        let tail = [front - ahead * r * 0.6, front - ahead * r * 1.9];
        // Narrowing to the nose.
        let shoulders = [front + side * r * 0.72, front - side * r * 0.72, front + ahead * r * 1.25];
        let mut parts = vec![
            (Part::Tail, Shape::line_segment(tail, Stroke::new(r * 0.16, color(self.scheme.color_mouse_tail)))),
            (Part::Coat, Shape::circle_filled(front - ahead * r * 0.1, r * 0.75, coat)),
            (Part::Coat, Shape::convex_polygon(shoulders.to_vec(), coat, Stroke::NONE)),
            (Part::Accent, Shape::circle_filled(front + ahead * r * 1.2, r * 0.15, pink)),
        ];
        for ear in [-1.0, 1.0] {
            let at = front + ahead * r * 0.1 + side * ear * r * 0.72;
            parts.push((Part::Coat, Shape::circle_filled(at, r * 0.42, coat)));
            parts.push((Part::Accent, Shape::circle_filled(at, r * 0.26, pink)));
        }
        for eye in [-1.0, 1.0] {
            let at = front + ahead * r * 0.62 + side * eye * r * 0.24;
            parts.push((Part::Eyes, Shape::circle_filled(at, r * 0.12, color(self.scheme.color_bg))));
        }
        parts
    }

    /// Two eyes on a head of radius `r`, looking `toward`.
    fn eye_parts(&self, front: Pos2, toward: Vec2, r: f32) -> Parts {
        let (ahead, side) = (toward.normalized(), toward.normalized().rot90());
        let eye = |eye: f32| {
            let at = front + ahead * r * 0.35 + side * eye * r * 0.45;
            (Part::Eyes, Shape::circle_filled(at, r * 0.18, color(self.scheme.color_bg)))
        };
        vec![eye(-1.0), eye(1.0)]
    }
}

impl Canvas {
    /// Draws the snake gliding, or on its cells when given none; the cells it is on are recoloured when that changes.
    pub(in crate::gui) fn set_glide(&mut self, glide: Option<Glide>) {
        let changed = self.glide.is_some() != glide.is_some();
        self.glide = glide;
        if changed {
            let snake = (self.marks.iter().enumerate())
                .filter(|(_, mark)| matches!(mark, Some(Mark::SnakeHead | Mark::SnakeBody(_) | Mark::Food(_))))
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            self.repaint(snake);
        }
    }
}
