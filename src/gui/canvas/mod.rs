use crate::cli::{self, ColorScheme, apart};
use crate::engine::{Mark, Share};
use crate::geometry::walls::{self, Segment};
use crate::geometry::{BORDER, Point, perimeter_inset, soften};
use crate::gui::effects::{self, MOST_PULSES, PULSE_GAP, PULSE_SECONDS, Sizes, fade};
use crate::gui::hit_grid::{HitGrid, distance_to};
use crate::gui::lighting::{EffectOptions, FADE_OUT_SECONDS, Finale, Light, Lit, MOST_BENT_CELLS, Pulse};
use crate::gui::text;
use crate::gui::viewport::Viewport;
use crate::maze::{BLOCK, Maze, Node, OPEN, Rank, Terrain, Topology, UnitShape};
use crate::svg::{GROUND_SHOWS, WALL_ONLY_TINT, blend, open_color};
use eframe::egui::{
    self, Color32, Mesh, PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2, epaint, vec2,
};
use std::sync::Arc;

#[doc(hidden)]
pub(crate) mod bench;
mod draw;
mod paint;
mod pins;
#[cfg(test)]
mod tests;

pub(super) use paint::contrast;
use paint::*;

/// Scroll distance to zoom factor.
const SCROLL_ZOOM: f32 = 0.002;

pub(super) fn color(hex: u32) -> Color32 {
    let [_, r, g, b] = hex.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// Shades between the newest visited cell and older ones, by trace rank.
const GRADIENT_STEPS: f32 = crate::maze::steps::SHOWN_DEPTH as f32;

/// Screen distance between the samples of a fast paint stroke.
const STROKE_SPACING: f32 = 3.0;

/// A cell, by its index, and what was highlighted on it before and after a step.
pub(super) type Change = (usize, Option<Mark>, Option<Mark>);

/// What the pointer did on the canvas this frame.
#[derive(Default)]
pub(super) struct Pointed {
    pub(super) hovered: Option<(usize, usize)>,
    pub(super) clicked: Option<(usize, usize)>,
    /// Cells the pointer was dragged over while painting.
    pub(super) painted: Vec<(usize, usize)>,
    pub(super) stroke_ended: bool,
    /// A second finger came down during a stroke, which was the start of a pinch: undo the stroke.
    pub(super) stroke_cancelled: bool,
    /// The way of each step a swipe made this frame, as an angle (y down).
    pub(super) swiped: Vec<f32>,
}

/// How the canvas should treat this frame.
#[derive(Clone)]
pub(super) struct View {
    pub(super) perimeter: bool,
    /// Bars marking passages across a wrapped grid's joined edges.
    pub(super) seam_marks: bool,
    /// Passages drawn grown until they meet, and walls as lines.
    pub(super) thin_walls: bool,
    pub(super) walls_only: bool,
    /// Show the uncarved units while a new grid awaits generation.
    pub(super) draft: bool,
    /// How thick thin walls are, in maze units.
    pub(super) wall_width: f32,
    /// The primary button paints cells instead of panning.
    pub(super) painting: bool,
    /// Pan and zoom are locked, while a video is recorded.
    pub(super) locked: bool,
    /// A one-finger drag swipes, a step for each cell it crosses, instead of panning: Play on a phone.
    pub(super) swipes: bool,
    /// Room Fit leaves around the maze while the recorder is on, as a share of its shorter side,
    /// so a video of the maze keeps the same room. None fits the maze edge to edge.
    pub(super) margin: Option<f32>,
    pub(super) effects: EffectOptions,
    pub(super) light: Option<Light>,
    /// Drawn over the maze in this order, the last on top.
    pub(super) pins: Vec<(Node, Pin)>,
}

/// Something drawn over a cell so that it shows at any zoom. A cell with room for it holds the
/// whole pin. A smaller cell is highlighted instead, inside a border whose colour shifts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Pin {
    Start,
    Goal,
}

/// The radius of a pin on screen, in points.
pub(super) const PIN_RADIUS: f32 = 5.0;
/// How much of the room in a cell a pin may fill, leaving a rim of the cell around it.
const PIN_SHARE: f32 = 0.8;
/// How far a pin's outline reaches past its radius, in points.
const PIN_OUTLINE: f32 = 1.0;
/// How long a highlighted cell's border takes to shift from the pin's colour and back, in seconds.
const SHIFT_PERIOD: f64 = 1.2;
/// How long the ring that draws the eye to a new end lasts, in seconds.
const FLASH_TIME: f64 = 1.5;
/// How much wider than where it settles that ring starts, in points.
const FLASH_REACH: f32 = 30.0;
/// Room left between a cell's neighbours and that ring once it settles, in points.
const RING_GAP: f32 = 1.5;

/// The most cells of the floor below that are ghosted over the floor shown.
const GHOST_CELLS: usize = 40_000;
/// How strongly the floor below shows through.
const GHOST_ALPHA: f32 = 0.3;

/// A maze laid out for drawing, with the current pan and zoom.
pub(super) struct Canvas {
    pub(super) maze: Maze,
    size: Vec2,
    polygons: Vec<Vec<Point>>,
    /// Each cell as drawn: its polygon with softened corners.
    shapes: Vec<Vec<Point>>,
    /// The middle of each cell, in maze coordinates.
    centres: Vec<Point>,
    /// How wide a typical cell is, in maze units.
    cell_size: f32,
    /// What is highlighted on every cell, row by row.
    marks: Vec<Option<Mark>>,
    /// Where the current paint stroke was last seen.
    stroke: Option<Pos2>,
    scheme: ColorScheme,
    hit_grid: HitGrid,
    view: Viewport,
    /// Keeps the maze fitted to the window until the user pans or zooms.
    follow_fit: bool,
    /// How far the swipe has gone since its last step, in points.
    swipe: Vec2,
    /// The one floor shown of a maze of floors, the one below it ghosted; none shows them all.
    floor: Option<usize>,
    /// The maze drawn in maze coordinates, kept until its cells come or go.
    world: Option<Painted>,
    /// The mesh last drawn, reused while nothing moves.
    mesh: Option<Shown>,
    /// Kept while walls are drawn thin.
    thin: Option<Thin>,
    walls_only: bool,
    /// How far unmarked passages are dimmed toward the background, from 0 to 1.
    dim: f32,
    /// The snake drawn gliding over its cells, which then show the ground beneath.
    glide: Option<Glide>,
    /// The thin walls last drawn and how thick, reused while nothing moves.
    walls_mesh: Option<(Viewport, Rect, f32, Arc<Mesh>)>,
    /// The thin walls in maze coordinates, kept while they and their thickness stay.
    bars: Option<Bars>,
    /// The start and goal last drawn, each with when it came there.
    ends: Vec<(Node, Pin, f64)>,
    /// The open cells beside the start or the goal, where Beacon's halo shows, and the cells of
    /// the ends it was worked out for.
    halo: (Vec<f32>, Vec<usize>),
    /// The run's clock, in seconds: it stands still while the run is paused. Marks applied now
    /// arrive at this time.
    clock: f32,
    /// The motion clock, in seconds: it keeps running while the run is paused, so what moves
    /// finishes or goes on.
    motion: f32,
    /// When the run last reached each cell, on the run's clock, for Trail.
    reached: Vec<f32>,
    /// When the run last reached each cell, on the motion clock, for Pop.
    born: Vec<f32>,
    /// Which cells a solve may grow from next, worked out again once the marks change.
    frontier: Option<Vec<bool>>,
    /// The ripples newly reached cells started: where, and when on the motion clock.
    pulses: Vec<(Point, f32)>,
    /// The marks a build left when it finished, which the effects along the run go on reading
    /// while they fade, so Reveal and Backtrack go out as gently as the rest.
    left: Option<Vec<Option<Mark>>>,
    /// Each cell's colour as a watched build finished, and when on the motion clock: the cells
    /// turn from it to their own over a second.
    settling: Option<(Vec<Color32>, f32)>,
    /// How far each cell of a just-built maze lies from the start, as a share of the farthest, or
    /// NaN where it cannot be reached: Flow's flood crosses the maze by it while the cells settle.
    flood: Option<Vec<f32>>,
    /// The route the flow band travels: each cell on it and how far along it lies, in maze units.
    flow: Vec<(usize, f32)>,
    /// How far along that route each cell lies, or NaN off it; empty without a route.
    flow_at: Vec<f32>,
    /// Each cell's place on that route, counted in cells from the start, or NaN off it.
    flow_index: Vec<f32>,
    /// Where the flow band's head is, in route cells since the route was set, and how fast it
    /// moves, in cells a second: the run's speed.
    flow_head: (f32, f32),
}

/// What thin walls are drawn from.
struct Thin {
    /// Every cell grown until it meets its neighbours.
    outlines: Vec<Vec<Point>>,
    neighbours: Vec<Vec<usize>>,
    /// How far a neighbour across a joined edge lies from where it is drawn.
    seam: crate::geometry::centres::Seam,
    /// The walls around each passage, in maze coordinates.
    walls: Vec<Vec<Segment>>,
}

/// A mesh with a triangle fan per drawn cell, and where each cell's vertices are.
struct Painted {
    mesh: Mesh,
    /// The first vertex of each cell and how many it has; none for cells left out.
    cells: Vec<(u32, u32)>,
    /// The first index of each cell's triangles and how many there are.
    triangles: Vec<(u32, u32)>,
    /// Each cell's outline as laid out, boxed; nothing for a cell without one.
    bounds: Vec<Rect>,
    /// The box around each row of cells.
    rows: Vec<Rect>,
    /// The box around every drawn cell.
    extent: Rect,
}

/// The thin walls in maze coordinates, as `Painted` keeps the cells.
struct Bars {
    /// How thick, in maze units.
    width: f32,
    mesh: Mesh,
    cells: Vec<(u32, u32)>,
    triangles: Vec<(u32, u32)>,
}

/// The maze mesh on screen, for one view of one area.
struct Shown {
    view: Viewport,
    area: Rect,
    mesh: Arc<Mesh>,
    /// Where each cell's vertices are in `mesh`, when only the cells in sight were drawn; the
    /// world's own places when every cell was.
    cells: Option<Vec<(u32, u32)>>,
}

/// A snake drawn on its way from one step to the next.
pub(crate) struct Glide {
    /// Its body now, the head first.
    pub(crate) body: Vec<Node>,
    /// Its body before the last step, the head first; empty when it stands still.
    pub(crate) before: Vec<Node>,
    /// How far from `before` to `body`, from 0 to 1.
    pub(crate) along: f32,
}

impl Shown {
    fn spot(&self, world: &Painted, index: usize) -> (u32, u32) {
        self.cells.as_ref().map_or(world.cells[index], |cells| cells[index])
    }
}

impl Canvas {
    /// The snake and its food a point bigger than their cells, drawn over their neighbours: the body, then the food,
    /// then the head on top; each from its cell as drawn, so the effects still show.
    fn draw_snake(&self, painter: &egui::Painter, mesh: &Mesh, origin: Pos2) {
        let (Some(world), Some(shown)) = (&self.world, &self.mesh) else { return };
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
            let inradius = points
                .iter()
                .zip(points.iter().cycle().skip(1))
                .map(|(&a, &b)| {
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
        if let Some(glide) = &self.glide {
            self.draw_glide(painter, glide, origin);
        }
    }

    /// The snake as one rounded body riding its own track at a steady pace: each part slides along the line from
    /// where it was to where it is, and the body bends only at the cells it passes through, so it never cuts a
    /// corner or wobbles. The head's colour turns to the body's along it, thinning to the tail; parts that jump,
    /// across a wrapped edge or a shortcut, do not slide.
    fn draw_glide(&self, painter: &egui::Painter, glide: &Glide, origin: Pos2) {
        let cols = self.maze.cols();
        let size = self.cell_size * self.view.scale;
        let jump = size * 1.6;
        let centre = |node: &Node| {
            let at = self.centres.get(node.row * cols + node.col)?;
            Some(self.to_screen(origin, *at))
        };
        let t = glide.along.clamp(0.0, 1.0);
        // Each point with how far down the body it is, in parts; none where the body breaks.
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
        // The food as round pieces under the snake, with a shine, out-of-reach food faded as on its cell.
        for (index, mark) in self.marks.iter().enumerate() {
            let Some(mark @ Mark::Food(_)) = *mark else { continue };
            let Some(&at) = self.centres.get(index) else { continue };
            let (at, r) = (self.to_screen(origin, at), size * 0.52);
            let paint = fill(&self.scheme, OPEN, Some(mark));
            painter.circle_filled(at, r, paint);
            painter.circle_filled(at + vec2(-0.35, -0.35) * r, r * 0.28, mix(paint, Color32::WHITE, 0.55));
        }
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
            painter.circle_filled(a, radius(ua), colour(ua));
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
        painter.add(Shape::mesh(tube));
        // The head a little bigger, over the body, with eyes looking where it goes.
        let Some(Some((front, _))) = points.first() else { return };
        let r = size * 0.48;
        painter.circle_filled(*front, r, colour(0.0));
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
            let (ahead, side) = (toward.normalized(), toward.normalized().rot90());
            for eye in [-1.0, 1.0] {
                painter.circle_filled(
                    *front + ahead * r * 0.35 + side * eye * r * 0.45,
                    r * 0.18,
                    color(self.scheme.color_bg),
                );
            }
        }
    }

    /// Draws the snake gliding, or on its cells when given none; the cells it is on are recoloured when that changes.
    pub(super) fn set_glide(&mut self, glide: Option<Glide>) {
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

impl Painted {
    fn paint(&mut self, index: usize, fill: Color32) {
        paint(&mut self.mesh, self.cells[index], fill);
    }
}

/// Colours the vertices `start..start + count`.
fn paint(mesh: &mut Mesh, (start, count): (u32, u32), fill: Color32) {
    for vertex in &mut mesh.vertices[start as usize..(start + count) as usize] {
        vertex.color = fill;
    }
}

impl Canvas {
    pub(super) fn new(maze: Maze, scheme: &ColorScheme) -> Self {
        let ((width, height), polygons) = maze.grid().layout(1.0);
        let hit_grid = HitGrid::new(polygons.iter().map(Vec::as_slice), BORDER);
        let marks = vec![None; polygons.len()];
        let marks_len = marks.len();
        let shapes = soften(&polygons, 1.0);
        let centres = polygons
            .iter()
            .map(|polygon| if polygon.is_empty() { (0.0, 0.0) } else { centre(polygon) })
            .collect();
        let cell_size = typical_size(&polygons);
        Self {
            maze,
            marks,
            stroke: None,
            scheme: scheme.clone(),
            size: vec2(width as f32, height as f32),
            polygons,
            shapes,
            centres,
            cell_size,
            hit_grid,
            view: Viewport { scale: 1.0, offset: Vec2::ZERO },
            follow_fit: true,
            swipe: Vec2::ZERO,
            floor: None,
            world: None,
            mesh: None,
            thin: None,
            walls_only: false,
            dim: 0.0,
            glide: None,
            walls_mesh: None,
            bars: None,
            ends: vec![],
            clock: 0.0,
            reached: vec![f32::NEG_INFINITY; marks_len],
            born: vec![f32::NEG_INFINITY; marks_len],
            motion: 0.0,
            frontier: None,
            pulses: vec![],
            left: None,
            settling: None,
            flood: None,
            halo: (vec![], vec![]),
            flow: vec![],
            flow_at: vec![],
            flow_index: vec![],
            flow_head: (0.0, 0.0),
        }
    }

    /// Changes rendering without changing maze cells or editing history.
    pub(super) fn set_walls_only(&mut self, on: bool) {
        if self.walls_only != on {
            self.walls_only = on;
            self.world = None;
            self.mesh = None;
            self.walls_mesh = None;
            self.bars = None;
        }
    }

    fn surface_fill(&self, index: usize) -> Color32 {
        if self.walls_only {
            mix(color(self.scheme.color_bg), self.fill_of(index), f32::from(WALL_ONLY_TINT) / 255.0)
        } else {
            self.fill_of(index)
        }
    }

    /// Draws walls thin, or as cells again.
    pub(super) fn set_thin(&mut self, on: bool) {
        if on == self.thin.is_some() {
            return;
        }
        self.thin = on.then(|| {
            let outlines = walls::outlines(&self.maze, 1.0);
            Thin {
                seam: crate::geometry::centres::Seam::of(&self.maze, &outlines),
                outlines,
                neighbours: (0..self.polygons.len()).map(|cell| walls::touching(&self.maze, cell)).collect(),
                walls: vec![vec![]; self.polygons.len()],
            }
        });
        self.refresh_walls(0..self.polygons.len());
        // The cells change shape, and wall cells colour.
        self.world = None;
        self.mesh = None;
        self.walls_mesh = None;
        self.bars = None;
    }

    /// Whether a cell shows as a passage when walls are thin: open ground, or any cell a
    /// highlight has opened up, as the cells a generator carves are.
    fn passage(&self, index: usize) -> bool {
        match self.marks[index] {
            None => self.maze.data[index / self.maze.cols()][index % self.maze.cols()] == OPEN,
            Some(mark) => mark != Mark::Block,
        }
    }

    /// Finds the walls again around `cells` and their neighbours.
    fn refresh_walls(&mut self, cells: impl IntoIterator<Item = usize>) {
        let Some(mut thin) = self.thin.take() else {
            return;
        };
        let mut changed: Vec<usize> = cells
            .into_iter()
            .flat_map(|cell| std::iter::once(cell).chain(thin.neighbours[cell].iter().copied()))
            .collect();
        changed.sort_unstable();
        changed.dedup();
        let cols = self.maze.cols();
        let drawn = |cell: usize| matches!(self.maze.data[cell / cols][cell % cols], OPEN | BLOCK);
        let covers = |cell: usize| drawn(cell) && self.passage(cell);
        let mut moved = false;
        for cell in changed {
            let walls = if covers(cell) {
                walls::cell_walls(&thin.outlines, &thin.neighbours[cell], cell, covers, &thin.seam, 1.0)
            } else {
                vec![]
            };
            if walls != thin.walls[cell] {
                thin.walls[cell] = walls;
                moved = true;
            }
        }
        self.thin = Some(thin);
        // A solver's marks leave the walls as they are, so the bars are kept.
        if moved {
            self.walls_mesh = None;
            self.bars = None;
        }
    }

    /// Replaces the maze with another of the same shape and size, keeping the view.
    pub(super) fn set_maze(&mut self, maze: Maze) {
        debug_assert_eq!((maze.rows(), maze.cols()), (self.maze.rows(), self.maze.cols()));
        let reshaped = maze.unit_shape != self.maze.unit_shape;
        self.maze = maze;
        self.marks.fill(None);
        self.halo = (vec![], vec![]);
        self.forget_run();
        self.world = None;
        self.mesh = None;
        // The ends of a new maze are new, even where they were before.
        self.ends.clear();
        if reshaped && self.thin.is_some() {
            self.set_thin(false);
            self.set_thin(true);
        }
        self.refresh_walls(0..self.polygons.len());
    }

    /// Sets both clocks to `seconds`, as they run while nothing is paused.
    #[cfg(test)]
    pub(super) fn set_clock(&mut self, seconds: f32) {
        self.set_clocks(seconds, seconds);
    }

    /// Sets the run's clock and the motion clock, in seconds; marks applied from now on arrive at
    /// these times.
    pub(super) fn set_clocks(&mut self, run: f32, motion: f32) {
        self.clock = run;
        self.motion = motion;
        if let Some((_, start)) = self.settling {
            if motion - start >= FADE_OUT_SECONDS {
                self.settling = None;
                self.flood = None;
            }
            self.repaint_all();
        }
    }

    /// Notes a cell's mark changing from `old` to `new`, for the effects along the run.
    fn note_change(&mut self, index: usize, old: Option<Mark>, new: Option<Mark>) {
        // The snake's head reaches cells as a search does, for the same effects, but ripples start from its food.
        let visiting = |mark: Option<Mark>| matches!(mark, Some(Mark::Visiting(_) | Mark::SnakeHead));
        if visiting(new) && !visiting(old) {
            self.reached[index] = self.clock;
            self.born[index] = self.motion;
            let head = matches!(new, Some(Mark::SnakeHead));
            if !head && self.pulses.last().is_none_or(|&(_, born)| self.motion - born >= PULSE_GAP) {
                self.pulses.push((self.centres[index], self.motion));
                if self.pulses.len() > MOST_PULSES {
                    self.pulses.remove(0);
                }
            }
        }
        self.frontier = None;
    }

    /// Forgets what the effects along the run kept of the last run.
    fn forget_run(&mut self) {
        self.reached.fill(f32::NEG_INFINITY);
        self.born.fill(f32::NEG_INFINITY);
        self.frontier = None;
        self.pulses.clear();
        self.left = None;
        self.settling = None;
        self.flood = None;
    }

    /// Every cell's colour as drawn now, before the effects.
    pub(super) fn colours(&self) -> Vec<Color32> {
        (0..self.marks.len()).map(|index| self.fill_of(index)).collect()
    }

    /// Turns the cells from the colours `before` to their own over a second, as a watched build ends.
    /// Flow's flood crosses the new maze from `start` meanwhile.
    pub(super) fn settle_from(&mut self, before: Vec<Color32>, start: Option<Node>) {
        if before.len() == self.marks.len() {
            self.settling = Some((before, self.motion));
            self.flood = start.map(|start| self.distances_from(start));
            self.repaint_all();
        }
    }

    /// The cells a step from `cell` reaches, tunnels taken, by index.
    pub(super) fn links(&self, cell: usize) -> Vec<usize> {
        let cols = self.maze.cols();
        let Some(node) = self.maze.factory().at(cell / cols, cell % cols) else {
            return vec![];
        };
        self.maze.linked(node).map(|next| next.row * cols + next.col).collect()
    }

    /// How far each open cell lies from `start`, in steps through open cells, as a share of the
    /// farthest; NaN for the rest.
    fn distances_from(&self, start: Node) -> Vec<f32> {
        let cols = self.maze.cols();
        let open = |cell: usize| self.maze.data[cell / cols][cell % cols] != BLOCK;
        let mut steps = vec![f32::NAN; self.marks.len()];
        let first = start.row * cols + start.col;
        steps[first] = 0.0;
        let mut queue = std::collections::VecDeque::from([first]);
        while let Some(cell) = queue.pop_front() {
            for next in self.links(cell) {
                if steps[next].is_nan() && open(next) {
                    steps[next] = steps[cell] + 1.0;
                    queue.push_back(next);
                }
            }
        }
        let farthest = steps.iter().copied().filter(|d| !d.is_nan()).fold(0.0, f32::max).max(1.0);
        steps.into_iter().map(|d| d / farthest).collect()
    }

    /// Whether Flow's flood is crossing a just-built maze.
    pub(super) fn is_flooding(&self) -> bool {
        self.flood.is_some() && self.settling.is_some()
    }

    /// Whether the cells are still turning to their own colours.
    pub(super) fn is_settling(&self) -> bool {
        self.settling.is_some()
    }

    /// Puts in the maze a build has just made, keeping what its effects need to fade out as a
    /// solve's do: when each cell was reached, the ripples, and the marks it left.
    pub(super) fn finish_maze(&mut self, maze: Maze) {
        let left = self.marks.clone();
        let (reached, born) = (std::mem::take(&mut self.reached), std::mem::take(&mut self.born));
        let pulses = std::mem::take(&mut self.pulses);
        self.set_maze(maze);
        (self.reached, self.born, self.pulses, self.left) = (reached, born, pulses, Some(left));
    }

    /// The motion clock, in seconds.
    pub(super) fn motion(&self) -> f32 {
        self.motion
    }

    /// Keeps the paused newest cell `cell` alive: it starts a ripple as often as ripples may start
    /// and, with `pop`, grows again every [`PAUSED_POP_SECONDS`](crate::gui::lighting::PAUSED_POP_SECONDS).
    pub(super) fn pulse_at(&mut self, cell: Node, ripple: bool, pop: bool) {
        let index = cell.row * self.maze.cols() + cell.col;
        let Some(&centre) = self.centres.get(index) else { return };
        if ripple && self.pulses.last().is_none_or(|&(_, born)| self.motion - born >= PULSE_GAP) {
            self.pulses.push((centre, self.motion));
            if self.pulses.len() > MOST_PULSES {
                self.pulses.remove(0);
            }
        }
        if pop && self.motion - self.born[index] >= crate::gui::lighting::PAUSED_POP_SECONDS {
            self.born[index] = self.motion;
        }
    }

    /// Starts a ripple from one of `cells` once the last has had its gap, taking them in turn.
    pub(super) fn ripple_from(&mut self, cells: &[Node]) {
        if cells.is_empty() || self.pulses.last().is_some_and(|&(_, born)| self.motion - born < PULSE_GAP) {
            return;
        }
        let cell = cells[(self.motion / PULSE_GAP) as usize % cells.len()];
        self.pulse_at(cell, true, false);
    }

    /// Where the running ripples started.
    #[cfg(test)]
    pub(super) fn pulse_centres(&self) -> Vec<Point> {
        self.pulses.iter().map(|&(at, _)| at).collect()
    }

    /// Moves the flow band on by `seconds` at `speed` route cells a second.
    pub(super) fn advance_flow(&mut self, seconds: f32, speed: f32) {
        if !self.flow.is_empty() {
            self.flow_head = (self.flow_head.0 + seconds * speed, speed);
        }
    }

    /// Whether something drawn moves on its own while the run is paused, with `effects` at
    /// `motion` seconds of the motion clock: a ripple still running, a cell still growing, the
    /// cells settling, the band along a route, or the beacon or the frontier doors breathing.
    pub(super) fn is_moving(&self, effects: &EffectOptions, motion: f32) -> bool {
        let shown = effects.effects;
        let age = |born: f32| motion - born;
        let rippling = shown.ripple && self.pulses.iter().any(|&(_, born)| age(born) < PULSE_SECONDS);
        let popping = shown.along.pop && self.born.iter().any(|&born| (0.0..effects::POP_SECONDS).contains(&age(born)));
        let flowing = shown.along.flow && !self.flow.is_empty();
        let breathing = (shown.along.beacon || shown.along.frontier) && !shown.calm;
        rippling || popping || flowing || breathing || self.settling.is_some()
    }

    /// Works out the open doors a solve left behind: cells it is done with, not among those it is
    /// visiting now, that still have an open neighbour it has not reached.
    fn refresh_frontier(&mut self) {
        if self.frontier.is_some() {
            return;
        }
        let grid = self.maze.grid();
        let cols = self.maze.cols();
        let marks = &self.marks;
        let reached = |mark: Option<Mark>| matches!(mark, Some(Mark::Traversed));
        let unreached = |cell: usize| {
            self.maze.data[cell / cols][cell % cols] == OPEN && matches!(marks[cell], None | Some(Mark::Destination))
        };
        let frontier = (0..marks.len())
            .map(|cell| reached(marks[cell]) && grid.neighbours(cell).into_iter().any(unreached))
            .collect();
        self.frontier = Some(frontier);
    }

    /// Sets the route the flow band travels along; an empty one leaves no band. Returns whether it changed.
    pub(super) fn set_flow(&mut self, route: &[Node]) -> bool {
        let cols = self.maze.cols();
        let indices = route.iter().map(|node| node.row * cols + node.col);
        if self.flow.len() == route.len() && self.flow.iter().map(|&(index, _)| index).eq(indices.clone()) {
            return false;
        }
        let mut along = 0.0;
        let mut last: Option<usize> = None;
        self.flow = indices
            .map(|index| {
                if let Some(last) = last {
                    let ((x0, y0), (x1, y1)) = (self.centres[last], self.centres[index]);
                    along += (x1 - x0).hypot(y1 - y0);
                }
                last = Some(index);
                (index, along)
            })
            .collect();
        self.flow_at.clear();
        self.flow_index.clear();
        self.flow_head = (0.0, self.flow_head.1);
        if !self.flow.is_empty() {
            self.flow_at.resize(self.marks.len(), f32::NAN);
            self.flow_index.resize(self.marks.len(), f32::NAN);
            for (place, &(index, along)) in self.flow.iter().enumerate() {
                self.flow_at[index] = along;
                self.flow_index[index] = place as f32;
            }
        }
        true
    }

    pub(super) fn reset_colors(&mut self) {
        self.marks.fill(None);
        self.forget_run();
        self.repaint_all();
        self.refresh_walls(0..self.polygons.len());
    }

    pub(super) fn set_scheme(&mut self, scheme: &ColorScheme) {
        self.scheme = scheme.clone();
        self.repaint_all();
        self.walls_mesh = None;
        self.bars = None;
    }

    /// Whether a run has marked any cell, or a build just finished.
    pub(super) fn is_marked(&self) -> bool {
        self.left.is_some() || self.marks.iter().any(Option::is_some)
    }

    /// The mark on one cell, if any.
    pub(super) fn mark_of(&self, node: Node) -> Option<Mark> {
        self.marks[node.row * self.maze.cols() + node.col]
    }

    #[cfg(test)]
    pub(super) fn marks(&self) -> &[Option<Mark>] {
        &self.marks
    }

    /// Like [`Self::apply`], returning what changed so that it can be undone.
    pub(super) fn apply_recorded(&mut self, marks: &[(Node, Mark)]) -> Vec<Change> {
        let cols = self.maze.cols();
        let changes: Vec<Change> = marks
            .iter()
            .map(|&(node, mark)| {
                let index = node.row * cols + node.col;
                let old = self.marks[index].replace(mark);
                self.note_change(index, old, Some(mark));
                (index, old, Some(mark))
            })
            .collect();
        self.repaint(changes.iter().map(|&(index, _, _)| index));
        self.refresh_walls(changes.iter().map(|&(index, _, _)| index));
        changes
    }

    /// Undoes recorded changes, or makes them again.
    pub(super) fn replay(&mut self, changes: &[Change], backwards: bool) {
        if backwards {
            changes.iter().rev().for_each(|&(index, old, _)| self.marks[index] = old);
            changes.iter().for_each(|&(index, _, _)| {
                (self.reached[index], self.born[index]) = (f32::NEG_INFINITY, f32::NEG_INFINITY)
            });
            self.frontier = None;
            self.pulses.clear();
        } else {
            for &(index, old, new) in changes {
                self.marks[index] = new;
                self.note_change(index, old, new);
            }
        }
        self.repaint(changes.iter().map(|&(index, _, _)| index));
        self.refresh_walls(changes.iter().map(|&(index, _, _)| index));
    }

    pub(super) fn apply(&mut self, marks: &[(Node, Mark)]) {
        if marks.is_empty() {
            return;
        }
        let cols = self.maze.cols();
        for &(node, mark) in marks {
            let index = node.row * cols + node.col;
            let old = self.marks[index].replace(mark);
            self.note_change(index, old, Some(mark));
        }
        self.repaint(marks.iter().map(|(node, _)| node.row * cols + node.col));
        self.refresh_walls(marks.iter().map(|(node, _)| node.row * cols + node.col));
    }

    /// Takes the marks off `nodes`, keeping what the effects remember.
    pub(super) fn unmark(&mut self, nodes: &[Node]) {
        let cols = self.maze.cols();
        for node in nodes {
            let index = node.row * cols + node.col;
            let old = self.marks[index].take();
            self.note_change(index, old, None);
        }
        self.repaint(nodes.iter().map(|node| node.row * cols + node.col));
        self.refresh_walls(nodes.iter().map(|node| node.row * cols + node.col));
    }

    /// Dims unmarked passages `dim` of the way toward the background, repainting them if it changed.
    pub(super) fn set_dim(&mut self, dim: f32) {
        if self.dim != dim {
            self.dim = dim;
            self.repaint_all();
        }
    }

    /// Changes one cell of the maze itself.
    pub(super) fn set_cell(&mut self, (row, col): (usize, usize), value: i8) {
        let drawn = |cell| matches!(cell, OPEN | BLOCK);
        let was_drawn = drawn(self.maze.data[row][col]);
        self.maze.data[row][col] = value;
        self.marks[row * self.maze.cols() + col] = None;
        if was_drawn == drawn(value) {
            self.repaint([row * self.maze.cols() + col]);
        } else {
            // The cell comes or goes, so the mesh is laid out again.
            self.world = None;
            self.mesh = None;
        }
        self.refresh_walls([row * self.maze.cols() + col]);
    }

    /// The colour of a cell, by its index.
    fn fill_of(&self, index: usize) -> Color32 {
        let own = self.own_fill(index);
        match &self.settling {
            Some((before, start)) => mix(before[index], own, (self.motion - start) / FADE_OUT_SECONDS),
            None => own,
        }
    }

    /// Open ground's colour, dimmed as set.
    fn ground(&self, row: usize, col: usize) -> Color32 {
        let ground = color(open_color(&self.scheme, self.maze.terrain(row, col)));
        if self.dim > 0.0 {
            mix(ground, color(self.scheme.color_bg), self.dim)
        } else {
            ground
        }
    }

    /// A cell's colour from its kind, terrain and mark.
    fn own_fill(&self, index: usize) -> Color32 {
        let cols = self.maze.cols();
        let (row, col) = (index / cols, index % cols);
        let cell = self.maze.data[row][col];
        match self.marks[index] {
            // Thin walls leave everything but the passages to the background.
            _ if self.thin.is_some() && !self.passage(index) => color(self.scheme.color_bg),
            // Unmarked open ground shows its terrain, as does ground under a gliding snake.
            None | Some(Mark::Open) if cell == OPEN => self.ground(row, col),
            Some(Mark::SnakeHead | Mark::SnakeBody(_) | Mark::Food(_)) if cell == OPEN && self.glide.is_some() => {
                self.ground(row, col)
            }
            // A run's mark on mud or water lets the ground show through.
            Some(
                mark @ (Mark::Visiting(_)
                | Mark::Traversed
                | Mark::Path
                | Mark::BestPath
                | Mark::Heat(_)
                | Mark::Reached(_)
                | Mark::Measured(_)
                | Mark::Leg(_)),
            ) if cell == OPEN && self.maze.terrain(row, col) != Terrain::Plain => {
                let ground = color(open_color(&self.scheme, self.maze.terrain(row, col)));
                mix(fill(&self.scheme, cell, Some(mark)), ground, f32::from(GROUND_SHOWS) / 255.0)
            }
            mark => fill(&self.scheme, cell, mark),
        }
    }

    #[cfg(test)]
    fn fills(&self) -> Vec<Color32> {
        (0..self.marks.len()).map(|index| self.fill_of(index)).collect()
    }

    /// Recolours the given cells of the meshes already built.
    fn repaint(&mut self, cells: impl IntoIterator<Item = usize>) {
        if self.walls_only {
            self.walls_mesh = None;
            self.bars = None;
        }
        let Some(mut world) = self.world.take() else {
            return;
        };
        let mut screen = self.mesh.take();
        for index in cells {
            let fill = self.surface_fill(index);
            world.paint(index, fill);
            if let Some(shown) = &mut screen {
                let spot = shown.spot(&world, index);
                paint(Arc::make_mut(&mut shown.mesh), spot, fill);
            }
        }
        self.world = Some(world);
        self.mesh = screen;
    }

    /// Recolours every cell; the screen mesh is made again from the recoloured one.
    fn repaint_all(&mut self) {
        if self.walls_only {
            self.walls_mesh = None;
            self.bars = None;
        }
        self.mesh = None;
        if let Some(mut world) = self.world.take() {
            for index in 0..self.marks.len() {
                world.paint(index, self.surface_fill(index));
            }
            self.world = Some(world);
        }
    }

    pub(super) fn set_terrain(&mut self, (row, col): (usize, usize), terrain: Terrain) {
        self.maze.set_terrain(row, col, terrain);
        self.repaint([row * self.maze.cols() + col]);
    }

    /// The middle of a cell, in maze coordinates.
    pub(super) fn centre_of(&self, node: Node) -> Point {
        self.centres[node.row * self.maze.cols() + node.col]
    }

    pub(super) fn node(&self, row: usize, col: usize) -> Option<Node> {
        self.maze.factory().at(row, col)
    }

    /// The maze's size in maze units, before zooming.
    pub(super) fn extent(&self) -> Vec2 {
        self.size
    }

    pub(super) fn fit(&mut self) {
        self.follow_fit = true;
    }

    /// The floor shown alone, if one is.
    pub(super) fn floor(&self) -> Option<usize> {
        self.floor.filter(|&floor| floor < self.maze.floors() && self.maze.floors() > 1)
    }

    /// Shows only `floor`, fitted to the window, or every floor; a maze of one floor shows it all.
    pub(super) fn show_floor(&mut self, floor: Option<usize>) {
        let floor = floor.filter(|&floor| floor < self.maze.floors() && self.maze.floors() > 1);
        if floor != self.floor() {
            self.floor = floor;
            self.follow_fit = true;
        }
    }

    /// The part of the maze in view, in maze units: one floor's cells, or the whole maze.
    fn focus(&self) -> Rect {
        let whole = Rect::from_min_size(Pos2::ZERO, self.size);
        let Some(floor) = self.floor() else { return whole };
        let cols = self.maze.cols();
        let points = self
            .maze
            .floor_rows(floor)
            .flat_map(|row| (0..cols).map(move |col| row * cols + col))
            .flat_map(|index| self.polygons[index].iter());
        let mut rect = Rect::NOTHING;
        for &(x, y) in points {
            rect.extend_with(egui::pos2(x, y));
        }
        if rect.is_positive() { rect } else { whole }
    }

    /// How far the same cell lies from one floor to the next, in maze units.
    fn floor_step(&self) -> Vec2 {
        let cols = self.maze.cols();
        let band = self.maze.floor_band();
        let (a, b) = (0, band * cols);
        match (self.centres.get(a), self.centres.get(b)) {
            (Some(a), Some(b)) => vec2(b.0 - a.0, b.1 - a.1),
            _ => Vec2::ZERO,
        }
    }

    /// Covers every floor but the one shown, and lays the open cells of the floor below it in
    /// the stack faintly over it.
    fn draw_floor(&self, painter: &egui::Painter, area: Rect, floor: usize, width: f32) {
        let origin = area.min;
        let focus = self.focus();
        let shown = Rect::from_min_max(
            self.to_screen(origin, (focus.min.x, focus.min.y)),
            self.to_screen(origin, (focus.max.x, focus.max.y)),
        );
        let background = color(self.scheme.color_bg);
        painter.rect_filled(Rect::from_min_max(area.min, egui::pos2(area.max.x, shown.min.y)), 0.0, background);
        painter.rect_filled(Rect::from_min_max(egui::pos2(area.min.x, shown.max.y), area.max), 0.0, background);
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(area.min.x, shown.min.y), egui::pos2(shown.min.x, shown.max.y)),
            0.0,
            background,
        );
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(shown.max.x, shown.min.y), egui::pos2(area.max.x, shown.max.y)),
            0.0,
            background,
        );
        let Some(below) = floor.checked_sub(1) else { return };
        let cols = self.maze.cols();
        let rows = self.maze.floor_rows(below);
        if rows.len() * cols > GHOST_CELLS {
            return;
        }
        let step = self.floor_step();
        let ghost = color(self.scheme.color_open).gamma_multiply(GHOST_ALPHA);
        let mut mesh = Mesh::default();
        for row in rows {
            for col in 0..cols {
                if self.maze.data[row][col] != OPEN {
                    continue;
                }
                if self.walls_only {
                    if let Some(thin) = &self.thin {
                        let index = row * cols + col;
                        let stroke = egui::Stroke::new(
                            (width * self.view.scale).max(1.0),
                            self.fill_of(index).gamma_multiply(GHOST_ALPHA),
                        );
                        for &(a, b) in &thin.walls[index] {
                            painter.with_clip_rect(shown.intersect(area)).line_segment(
                                [
                                    self.to_screen(origin, (a.0 + step.x, a.1 + step.y)),
                                    self.to_screen(origin, (b.0 + step.x, b.1 + step.y)),
                                ],
                                stroke,
                            );
                        }
                    }
                    continue;
                }
                let corners = &self.shapes[row * cols + col];
                let first = mesh.vertices.len() as u32;
                for &(x, y) in corners {
                    mesh.colored_vertex(self.to_screen(origin, (x + step.x, y + step.y)), ghost);
                }
                for corner in 1..corners.len().saturating_sub(1) as u32 {
                    mesh.add_triangle(first, first + corner, first + corner + 1);
                }
            }
        }
        painter.with_clip_rect(shown.intersect(area)).add(Shape::mesh(mesh));
    }

    #[cfg(test)]
    pub(super) fn scale(&self) -> f32 {
        self.view.scale
    }

    /// The zoom as people read it: 1 draws a typical cell `CELL_UNIT` points across, whatever the
    /// shape. Shapes lay out in units of their own, so `scale` alone would differ between them.
    pub(super) fn zoom(&self) -> f32 {
        self.view.scale * self.cell_size / CELL_UNIT
    }

    /// Where the whole maze is drawn, in a canvas covering `area`.
    pub(super) fn maze_rect(&self, area: Rect) -> Rect {
        Rect::from_min_size(area.min + self.view.offset, self.size * self.view.scale)
    }

    /// Where a cell's middle is drawn, in a canvas whose corner is at `origin`.
    #[cfg(test)]
    pub(super) fn screen_of(&self, origin: Pos2, node: Node) -> Pos2 {
        self.to_screen(origin, self.centre_of(node))
    }

    /// Where a cell's corners are drawn, as a highlight follows them.
    #[cfg(test)]
    pub(super) fn screen_corners(&self, origin: Pos2, node: Node) -> Vec<Pos2> {
        let index = node.row * self.maze.cols() + node.col;
        let corners = self.thin.as_ref().map_or(&self.shapes[index], |thin| &thin.outlines[index]);
        corners.iter().map(|&corner| self.to_screen(origin, corner)).collect()
    }

    /// How far from a cell's middle the cells next to it reach on screen, in points.
    pub(super) fn neighbours_reach(&self, node: Node) -> f32 {
        let index = node.row * self.maze.cols() + node.col;
        let middle = centre(&self.polygons[index]);
        // A neighbour across a joined edge is drawn on the far side; it reaches as if beside.
        let seam = crate::geometry::centres::Seam::of(&self.maze, &self.polygons);
        let far = self.maze.grid().neighbours(index).into_iter().flat_map(|cell| {
            let (dx, dy) = seam.shift(middle, centre(&self.polygons[cell]));
            self.polygons[cell].iter().map(move |c| (c.0 + dx, c.1 + dy))
        });
        far.map(|c: Point| (c.0 - middle.0).hypot(c.1 - middle.1)).fold(0.0, f32::max) * self.view.scale
    }

    /// How far a cell reaches from its middle to its nearest side on screen, in points.
    pub(super) fn room(&self, node: Node) -> f32 {
        let corners = &self.polygons[node.row * self.maze.cols() + node.col];
        distance_to(corners, centre(corners)) * self.view.scale
    }

    /// Row and column of the cell at a maze position, if it is part of the maze.
    fn cell_at(&self, point: Point) -> Option<(usize, usize)> {
        let index = self.hit_grid.query(point, |i| self.polygons[i].as_slice())?;
        let (row, col) = (index / self.maze.cols(), index % self.maze.cols());
        let on_floor = self.floor().is_none_or(|floor| self.maze.floor_rows(floor).contains(&row));
        (on_floor && matches!(self.maze.data[row][col], OPEN | BLOCK)).then_some((row, col))
    }

    /// What a screen reader says of the canvas: the maze's shape and size, and where its ends are.
    pub(super) fn describe(&self, pins: &[(Node, Pin)]) -> String {
        let (rows, cols) = (self.maze.rows(), self.maze.cols());
        let floors = self.maze.floors();
        let mut said = match floors {
            1 => text::canvas_one_floor(&self.maze.unit_shape, rows, cols),
            _ => text::canvas_floors(&self.maze.unit_shape, floors, self.maze.floor_height(), cols),
        };
        if let Some(floor) = self.floor() {
            said.push_str(&text::canvas_floor_shown(floor + 1));
        }
        for &(node, pin) in pins {
            let name = match pin {
                Pin::Start => text::canvas_start(),
                Pin::Goal => text::canvas_goal(),
            };
            match floors {
                1 => said.push_str(&text::canvas_end(name, node.row, node.col)),
                _ => said.push_str(&text::canvas_end_on_floor(
                    name,
                    self.maze.floor_of(node) + 1,
                    node.row % self.maze.floor_band(),
                    node.col,
                )),
            }
        }
        said
    }

    /// A faint outline for each uncarved unit of a draft grid.
    fn draw_draft_units(&self, painter: &egui::Painter, origin: Pos2) {
        let background = color(self.scheme.color_bg);
        let stroke = Stroke::new(1.0, mix(background, color(self.scheme.color_block), 0.28));
        for (index, polygon) in self.shapes.iter().enumerate() {
            if self.maze.data[index / self.maze.cols()][index % self.maze.cols()] != BLOCK || polygon.len() < 3 {
                continue;
            }
            let corners = polygon.iter().map(|&point| self.to_screen(origin, point)).collect();
            painter.add(Shape::closed_line(corners, stroke));
        }
    }

    /// Draws the maze into the remaining space, handling pan, zoom and painting.
    pub(super) fn show(&mut self, ui: &mut egui::Ui, options: &View) -> Pointed {
        self.set_walls_only(options.walls_only);
        self.set_thin(options.thin_walls || options.walls_only);
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let described = self.describe(&options.pins);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &described));
        // No room at all unless a video is being framed.
        let focus = self.focus();
        let mut fitted = match options.margin {
            Some(margin) => Viewport::fit_with_margin(focus.size(), area.size(), margin),
            None => Viewport::fit(focus.size(), area.size()),
        };
        fitted.offset -= focus.min.to_vec2() * fitted.scale;
        if self.follow_fit {
            self.view = fitted;
        }

        // Two fingers pan and pinch the view, and never paint or pick a cell.
        let touch = ui
            .input(|i| i.multi_touch())
            .filter(|touch| area.contains(touch.center_pos) || response.dragged());
        if let Some(touch) = touch
            && !options.locked
        {
            self.view.offset += touch.translation_delta;
            if touch.zoom_delta != 1.0 {
                self.view.zoom_at(touch.zoom_delta, touch.center_pos - area.min, fitted.scale);
            }
            self.follow_fit = false;
        }
        let touching = touch.is_some();
        let swiped = if options.swipes && !touching { self.swiped(&response) } else { vec![] };
        let pans = if touching || options.swipes {
            false
        } else if options.painting {
            response.dragged_by(PointerButton::Secondary) || response.dragged_by(PointerButton::Middle)
        } else {
            response.dragged()
        };
        if pans && !options.locked {
            self.view.offset += response.drag_delta();
            self.follow_fit = false;
        }
        let pointer = response.hover_pos();
        if let Some(pointer) = pointer.filter(|_| !options.locked && !touching) {
            let factor = ui.input(|i| i.zoom_delta() * (i.smooth_scroll_delta().y * SCROLL_ZOOM).exp());
            if factor != 1.0 {
                self.view.zoom_at(factor, pointer - area.min, fitted.scale);
                self.follow_fit = false;
            }
        }

        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, color(self.scheme.color_bg));
        let lit = options.light.map(|light| self.lit(&options.effects, light, area.size()));
        let mesh = match &lit {
            Some(lit) => self.lit_mesh(area, lit),
            None => self.mesh(area),
        };
        painter.add(Shape::Mesh(mesh.clone()));
        if options.walls_only && options.draft {
            self.draw_draft_units(&painter, area.min);
        }
        self.draw_snake(&painter, &mesh, area.min);
        if let Some(walls) = self.walls_shape(area, options.wall_width, lit.as_ref()) {
            painter.add(Shape::Mesh(walls));
        }
        self.draw_bridges(&painter, area.min);
        self.draw_stairs(&painter, area.min);
        if let Some(floor) = self.floor() {
            self.draw_floor(&painter, area, floor, options.wall_width);
        }
        if options.seam_marks {
            self.draw_seam_stubs(&painter, area.min);
        }
        if options.perimeter {
            let inset = Vec2::splat(perimeter_inset(1.0));
            let corner = |world: Vec2| area.min + self.view.offset + world * self.view.scale;
            painter.rect_stroke(
                Rect::from_min_max(corner(inset), corner(self.size - inset)),
                0.0,
                Stroke::new(1.0, color(self.scheme.color_perimeter)),
                StrokeKind::Middle,
            );
        }
        let time = ui.input(|input| input.time);
        self.note_ends(&options.pins, time);
        if self.draw_pins(&painter, area.min, &options.pins, time) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        }

        let hovered = pointer.and_then(|p| self.cell_under(area, p));
        let stroke_cancelled = touching && self.stroke.is_some();
        let (painted, stroke_ended) = self.paint_stroke(ui, &response, area, options.painting && !touching);
        Pointed {
            hovered,
            clicked: hovered.filter(|_| response.clicked() && !touching),
            painted,
            stroke_ended,
            stroke_cancelled,
            swiped,
        }
    }

    /// A step each time a one-finger drag has crossed a cell, at least [`SWIPE_LEAST`] points, the way it went.
    fn swiped(&mut self, response: &egui::Response) -> Vec<f32> {
        if response.drag_started() || !response.dragged() {
            self.swipe = Vec2::ZERO;
        }
        if !response.dragged() {
            return vec![];
        }
        self.swipe += response.drag_delta();
        let step = (self.cell_size * self.view.scale).max(SWIPE_LEAST);
        let mut steps = vec![];
        while self.swipe.length() >= step {
            let way = self.swipe.normalized();
            steps.push(way.y.atan2(way.x));
            self.swipe -= way * step;
        }
        steps
    }
}

/// The shortest swipe that steps, in points, however small the cells are drawn.
const SWIPE_LEAST: f32 = 24.0;
