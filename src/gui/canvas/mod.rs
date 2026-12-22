use crate::cli::{self, ColorScheme, apart};
use crate::engine::{Mark, Share};
use crate::geometry::centres::Seam;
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
mod layout;
mod marks;
mod paint;
mod pins;
mod run_state;
mod show;
mod snake;
#[cfg(test)]
mod tests;

pub(super) use paint::contrast;
use paint::*;

/// Scroll distance to zoom factor.
const SCROLL_ZOOM: f32 = 0.002;

/// A `0xRRGGBB` colour for egui; `look::packed` turns it back.
pub(in crate::gui) fn color(hex: u32) -> Color32 {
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
    maze: Maze,
    size: Vec2,
    polygons: Vec<Vec<Point>>,
    /// Each cell as drawn: its polygon with softened corners.
    shapes: Vec<Vec<Point>>,
    /// The middle of each cell, in maze coordinates.
    centres: Vec<Point>,
    /// How far the drawing repeats across the grid's joined edges.
    seam: Seam,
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
    seam: Seam,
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
pub(super) struct Glide {
    /// Its body now, the head first.
    pub(super) body: Vec<Node>,
    /// Its body before the last step, the head first; empty when it stands still.
    pub(super) before: Vec<Node>,
    /// How far from `before` to `body`, from 0 to 1.
    pub(super) along: f32,
}

impl Shown {
    fn spot(&self, world: &Painted, index: usize) -> (u32, u32) {
        self.cells.as_ref().map_or(world.cells[index], |cells| cells[index])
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
    /// The maze drawn. It changes only through the canvas, which keeps its drawing in step.
    pub(in crate::gui) fn maze(&self) -> &Maze {
        &self.maze
    }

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
        let seam = Seam::of(&maze, &polygons);
        Self {
            maze,
            marks,
            stroke: None,
            scheme: scheme.clone(),
            size: vec2(width as f32, height as f32),
            polygons,
            shapes,
            centres,
            seam,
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
                seam: Seam::of(&self.maze, &outlines),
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
        self.seam = Seam::of(&self.maze, &self.polygons);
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
}

/// The shortest swipe that steps, in points, however small the cells are drawn.
const SWIPE_LEAST: f32 = 24.0;
