//! Drawing the snake and the gliding player.

use super::*;
use crate::util::edges;

/// Parts further apart than this many cells jump rather than slide.
const JUMP: f32 = 1.6;

/// A part of what walks the maze that the eye has to find.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(in crate::gui) enum Part {
    Food,
    /// Food out of reach, meant to recede.
    Stranded,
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

/// How far down its fade the body is at part `at` of `count`, the head being part 0: from 0 behind the head to 255 at
/// the last part, which has the tail's colour even when it is the only one.
pub(in crate::gui) fn body_level(at: f32, count: usize) -> u8 {
    let behind = count.saturating_sub(2);
    let along = if behind == 0 { 1.0 } else { (at - 1.0) / behind as f32 };
    (along.clamp(0.0, 1.0) * 255.0).round() as u8
}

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
            Some(Mark::SnakeHead | Mark::Mouse) if !gliding => Some(2),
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
    /// corner or wobbles. It fades and thins evenly from behind the head to the tip of the tail, inside one outline.
    /// Parts that jump, across a wrapped edge or a shortcut, do not slide, and leave a gap.
    pub(super) fn glide_parts(&self, glide: &Glide) -> Parts {
        let points = self.glide_points(glide);
        if let Some(look) = glide.look {
            // A mouse walks alone.
            return points
                .first()
                .copied()
                .flatten()
                .map_or(vec![], |(middle, _)| self.mouse_parts(middle, look));
        }
        let mut parts = self.food_parts();
        let count = glide.body.len();
        let colour = |at: f32| self.dress.ramp[usize::from(body_level(at, count))];
        let radius = self.girth(count);
        for (grow, line) in self.dress.snake.lines(self.detail, self.density) {
            self.tube(&points, |at| radius(at) + grow, |_| line, &mut parts);
        }
        self.tube(&points, &radius, colour, &mut parts);
        if let Some(Some((front, _))) = points.first() {
            parts.extend(self.head_parts(*front, self.heading(glide, &points)));
        }
        parts
    }

    /// The radius of a body of `count` parts by how far down it, without its outline.
    pub(super) fn girth(&self, count: usize) -> impl Fn(f32) -> f32 + use<> {
        let (size, pixel) = (self.cell_size * self.view.scale, 1.0 / self.density);
        let last = count.saturating_sub(1).max(1) as f32;
        // The outline lies inside this, so that a snake keeps to its passage; where cells are few pixels, it may not.
        let small = self.detail <= Detail::Bold;
        let (body, tip, least) = if small { (0.5, 0.3, 0.75) } else { (0.46, 0.24, 1.25) };
        let reach = self.dress.snake.reach(self.detail, self.density);
        move |at| (size * (body - (body - tip) * at.min(last) / last) - reach).max(least * pixel)
    }

    /// The body along `points`, round at every one, by how far down the body each is.
    fn tube(
        &self,
        points: &[Option<(Pos2, f32)>],
        radius: impl Fn(f32) -> f32,
        colour: impl Fn(f32) -> Color32,
        parts: &mut Parts,
    ) {
        let jump = self.cell_size * self.view.scale * JUMP;
        let mut tube = Mesh::default();
        for at in (0..points.len()).rev() {
            let Some((a, ua)) = points[at] else { continue };
            // Round where it ends or bends; between, its sides meet by themselves.
            let next = |at: Option<usize>| points.get(at?).copied().flatten().map(|(p, _)| p - a);
            let joined = |step: &Vec2| step.length() <= jump && step.length() > f32::EPSILON;
            let (ahead, behind) = (next(at.checked_sub(1)).filter(joined), next(Some(at + 1)).filter(joined));
            let straight = ahead
                .zip(behind)
                .is_some_and(|(p, q)| (p.normalized() + q.normalized()).length() < 0.02);
            if !straight {
                parts.push((Part::Body, Shape::circle_filled(a, radius(ua), colour(ua))));
            }
            let Some((b, ub)) = points.get(at + 1).copied().flatten() else {
                continue;
            };
            let along = b - a;
            if along.length() > jump || along.length() < f32::EPSILON {
                continue;
            }
            // Its sides fade out over a pixel, as those of the circles do, or their joints would show.
            let (side, blur) = (along.normalized().rot90(), 0.5 / self.density);
            let base = tube.vertices.len() as u32;
            for (at, u) in [(a, ua), (b, ub)] {
                let (r, paint) = (radius(u), colour(u));
                for (reach, paint) in [
                    (-r - blur, Color32::TRANSPARENT),
                    (blur - r, paint),
                    (r - blur, paint),
                    (r + blur, Color32::TRANSPARENT),
                ] {
                    tube.colored_vertex(at + side * reach, paint);
                }
            }
            for strip in base..base + 3 {
                tube.add_triangle(strip, strip + 1, strip + 5);
                tube.add_triangle(strip, strip + 5, strip + 4);
            }
        }
        parts.push((Part::Body, Shape::mesh(tube)));
    }

    /// Which way the head looks: where its last step took it, else away from its neck, else as it did before it jumped
    /// across an edge or a shortcut. None says nothing, as for a snake curled up on its first cell.
    fn heading(&self, glide: &Glide, points: &[Option<(Pos2, f32)>]) -> Option<Vec2> {
        let jump = self.cell_size * self.view.scale * JUMP;
        let short = |step: &Vec2| step.length() > f32::EPSILON && step.length() <= jump;
        let place = |body: &[Node], at: usize| body.get(at).and_then(|node| self.part_at(node));
        let step = |to: Option<Pos2>, from: Option<Pos2>| Some(to? - from?).filter(short);
        let point = |at: usize| points.get(at).copied().flatten().map(|(p, _)| p);
        step(place(&glide.body, 0), place(&glide.before, 0))
            .or_else(|| step(point(0), point(1)))
            .or_else(|| step(place(&glide.before, 0), place(&glide.before, 1)))
    }

    /// The head, a little wider than the body and over it, so that its outline parts it from the neck.
    pub(super) fn head_parts(&self, front: Pos2, toward: Option<Vec2>) -> Parts {
        let size = self.cell_size * self.view.scale;
        let paint = color(self.scheme.color_snake_head);
        let toward = toward.map(Vec2::normalized);
        if self.detail == Detail::Locator {
            return self.locator(front, toward, paint, &self.dress.snake, Part::Head);
        }
        let reach = self.dress.snake.reach(self.detail, self.density);
        let share = match self.detail {
            Detail::Full => 0.58,
            Detail::Plain => 0.64,
            _ => 0.75,
        };
        let r = (size * share - reach).max(2.0 / self.density);
        let mut parts: Parts = (self.dress.snake.lines(self.detail, self.density))
            .map(|(grow, line)| (Part::Head, Shape::circle_filled(front, r + grow, line)))
            .collect();
        parts.push((Part::Head, Shape::circle_filled(front, r, paint)));
        let ink = ink(paint, self.scheme);
        let Some(ahead) = toward else {
            // Which way is not known: a dot looks nowhere.
            parts.push((Part::Eyes, Shape::circle_filled(front, r * 0.3, ink)));
            return parts;
        };
        let side = ahead.rot90();
        if self.detail == Detail::Bold {
            // Too few pixels for eyes: an open mouth.
            let mouth = vec![front, front + (ahead + side * 0.55) * r, front + (ahead - side * 0.55) * r];
            parts.push((Part::Eyes, Shape::convex_polygon(mouth, ink, Stroke::NONE)));
            return parts;
        }
        // At least a pixel each, or they blur away.
        let eye = (r * 0.2).max(1.2 / self.density);
        let apart = (r * 0.47).max(eye + 0.4 / self.density);
        for left in [-1.0, 1.0] {
            let at = front + ahead * 0.35 * r + side * left * apart;
            parts.push((Part::Eyes, Shape::circle_filled(at, eye, ink)));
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

    /// The food on its cells.
    fn food_parts(&self) -> Parts {
        let mut parts = vec![];
        for (index, mark) in self.marks.iter().enumerate() {
            let Some(Mark::Food(reached)) = *mark else { continue };
            let Some(&at) = self.centres.get(index) else { continue };
            self.food_piece(self.to_screen(at), reached, &mut parts);
        }
        parts
    }

    /// A round piece of food on `at` inside an outline, with a shine; out of reach it is faded, outline and all.
    pub(super) fn food_piece(&self, at: Pos2, reached: bool, parts: &mut Parts) {
        let part = if reached { Part::Food } else { Part::Stranded };
        let reach = self.dress.food.reach(self.detail, self.density);
        let r = (self.cell_size * self.view.scale * 0.56 - reach).max(1.5 / self.density);
        for (grow, line) in self.dress.food.lines(self.detail, self.density) {
            let line = if reached {
                line
            } else {
                mix(line, color(self.scheme.color_open), STRANDED)
            };
            parts.push((part, Shape::circle_filled(at, r + grow, line)));
        }
        let paint = fill(self.scheme, OPEN, Some(Mark::Food(reached)));
        parts.push((part, Shape::circle_filled(at, r, paint)));
        if self.detail >= Detail::Plain {
            let shine = mix(paint, Color32::WHITE, 0.55);
            parts.push((part, Shape::circle_filled(at + vec2(-0.35, -0.35) * r, r * 0.28, shine)));
        }
    }
}

impl Canvas {
    /// Draws the snake gliding, or on its cells when given none; the cells it is on are recoloured when that changes.
    pub(in crate::gui) fn set_glide(&mut self, glide: Option<Glide>) {
        let changed = self.glide.is_some() != glide.is_some();
        self.glide = glide;
        if changed {
            let snake = (self.marks.iter().enumerate())
                .filter(|(_, mark)| {
                    matches!(mark, Some(Mark::SnakeHead | Mark::Mouse | Mark::SnakeBody(_) | Mark::Food(_)))
                })
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            self.repaint(snake);
        }
    }
}
