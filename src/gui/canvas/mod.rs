use crate::cli::{self, ColorScheme, apart};
use crate::engine::{Mark, Share};
use crate::geometry::centres::Seam;
use crate::geometry::walls::{self, Segment};
use crate::geometry::{BORDER, Point, perimeter_inset, soften};
use crate::gui::effects::{self, MOST_PULSES, PULSE_GAP, PULSE_SECONDS, Sizes, fade};
use crate::gui::hit_grid::{HitGrid, distance_to};
use crate::gui::lighting::{Along, EffectOptions, FADE_OUT_SECONDS, Finale, Light, Lit, MOST_BENT_CELLS, Pulse};
use crate::gui::text;
use crate::gui::viewport::Viewport;
use crate::gui::work::{Work, note};
use crate::maze::{BLOCK, Maze, Node, OPEN, Rank, Terrain, Topology, UnitShape};
use crate::micromouse::Pieces;
use crate::svg::{GROUND_SHOWS, WALL_ONLY_TINT, blend, open_color};
use eframe::egui::{
    self, Color32, Mesh, PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2, epaint, vec2,
};
use std::sync::Arc;

#[doc(hidden)]
pub(crate) mod bench;
mod cache;
mod draw;
mod layout;
mod letters;
mod marks;
mod mouse;
mod paint;
mod pins;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod portrait;
mod rim;
mod run;
mod run_state;
mod sample;
mod scene;
mod show;
mod sides;
#[cfg(test)]
pub(in crate::gui) mod sight;
mod snake;
#[cfg(test)]
mod tests;

use cache::{Bars, Coat, MeshCache, Painted, Span};
pub(super) use paint::contrast;
use paint::*;
use rim::{Detail, Dress, Rim, ink};
use run::Run;
pub(super) use sample::paint_sample;
use scene::{Scene, on_screen};
use sides::Sides;
pub(super) use sides::{SeenSide, SideLook};
#[cfg(test)]
pub(in crate::gui) use snake::Part;
pub(super) use snake::body_level;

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
    /// A micromouse map's text, shown instead of walls and passages.
    pub(super) text: Option<Arc<Pieces>>,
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
    /// How much of the canvas something hides along its bottom, in points: a fitted maze keeps clear of it.
    pub(super) covered: f32,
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
    /// The maze drawn.
    maze: Maze,
    /// The user's maze, while a copy of it that changes is drawn in its place.
    own: Option<Maze>,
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
    /// The lines around the snake, the mouse and the food in this scheme.
    dress: Dress,
    /// How much of them the cells had room for when last drawn, and the pixels in a point then.
    detail: Option<Detail>,
    density: f32,
    hit_grid: HitGrid,
    view: Viewport,
    /// Keeps the maze fitted to the window until the user pans or zooms.
    follow_fit: bool,
    /// How far the swipe has gone since its last step, in points.
    swipe: Vec2,
    /// The one floor shown of a maze of floors, the one below it ghosted; none shows them all.
    floor: Option<usize>,
    /// The drawing kept between frames.
    cache: MeshCache,
    /// Kept while walls are drawn thin.
    thin: Option<Thin>,
    walls_only: bool,
    /// Shown instead of walls and passages.
    text: Option<Arc<Pieces>>,
    /// How far unmarked passages are dimmed toward the background, from 0 to 1.
    dim: f32,
    /// The snake drawn gliding over its cells, which then show the ground beneath.
    glide: Option<Glide>,
    /// The start and goal last drawn, each with when it came there.
    ends: Vec<(Node, Pin, f64)>,
    /// The open cells beside the start or the goal, where Beacon's halo shows.
    halo: Halo,
    /// What the effects along the run remember of it.
    run: Run,
    /// The sides of rooms the mouse has just come to know.
    sides: Sides,
}

/// Where Beacon's halo shows.
#[derive(Default)]
struct Halo {
    /// How strongly, on each cell.
    shown: Vec<f32>,
    /// The cells it shows on.
    cells: Vec<usize>,
    /// The starts and the goals it was worked out for.
    ends: [Vec<usize>; 2],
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

/// A snake, or a mouse, drawn on its way from one step to the next.
pub(super) struct Glide {
    /// Its body now, the head first.
    pub(super) body: Vec<Node>,
    /// Its body before the last step, the head first; empty when it stands still.
    pub(super) before: Vec<Node>,
    /// How far from `before` to `body`, from 0 to 1.
    pub(super) along: f32,
    /// Which way a mouse looks, as it turns on the spot; none for a snake, which looks where it goes.
    pub(super) look: Option<egui::Vec2>,
}

impl Canvas {
    /// The user's maze. It changes only through the canvas, which keeps its drawing in step.
    pub(in crate::gui) fn maze(&self) -> &Maze {
        self.own.as_ref().unwrap_or(&self.maze)
    }

    /// The maze drawn: the user's, or the changing copy of it that Play shows for a while.
    pub(in crate::gui) fn shown_maze(&self) -> &Maze {
        &self.maze
    }

    /// Whether a changing copy is drawn in place of the user's maze.
    pub(in crate::gui) fn is_lent(&self) -> bool {
        self.own.is_some()
    }

    pub(super) fn new(maze: Maze, scheme: &ColorScheme) -> Self {
        let ((width, height), polygons) = maze.grid().layout(1.0);
        let hit_grid = HitGrid::new(polygons.iter().map(Vec::as_slice), BORDER);
        let marks = vec![None; polygons.len()];
        let run = Run::new(marks.len());
        let shapes = soften(&polygons, 1.0);
        let centres = polygons
            .iter()
            .map(|polygon| if polygon.is_empty() { (0.0, 0.0) } else { centre(polygon) })
            .collect();
        let cell_size = typical_size(&polygons);
        let seam = Seam::of(&maze, &polygons);
        Self {
            maze,
            own: None,
            marks,
            stroke: None,
            scheme: scheme.clone(),
            dress: Dress::new(scheme),
            detail: None,
            density: 1.0,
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
            cache: MeshCache::default(),
            thin: None,
            walls_only: false,
            text: None,
            dim: 0.0,
            glide: None,
            ends: vec![],
            halo: Halo::default(),
            run,
            sides: Sides::default(),
        }
    }

    /// The canvas as it is now, shown in `area`; anywhere will do to ask how cells look.
    fn scene(&self, area: Rect) -> Scene<'_> {
        Scene {
            maze: &self.maze,
            marks: &self.marks,
            polygons: &self.polygons,
            shapes: &self.shapes,
            centres: &self.centres,
            thin: self.thin.as_ref(),
            scheme: &self.scheme,
            dress: &self.dress,
            detail: self.detail.unwrap_or(Detail::Full),
            density: self.density,
            run: &self.run,
            glide: self.glide.as_ref(),
            sides: &self.sides,
            halo: &self.halo,
            size: self.size,
            cell_size: self.cell_size,
            seam: self.seam,
            view: self.view,
            area,
            floor: self.floor(),
            dim: self.dim,
            walls_only: self.walls_only,
            text: self.text.as_deref(),
        }
    }

    /// Lets `draw` use what is kept between frames beside the scene in `area`.
    fn with_cache<T>(&mut self, area: Rect, draw: impl FnOnce(&Scene, &mut MeshCache) -> T) -> T {
        let mut cache = std::mem::take(&mut self.cache);
        let drawn = draw(&self.scene(area), &mut cache);
        self.cache = cache;
        drawn
    }

    /// Changes rendering without changing maze cells or editing history.
    pub(super) fn set_walls_only(&mut self, on: bool) {
        if self.walls_only != on {
            self.walls_only = on;
            self.cache.cells_changed();
            self.cache.walls_changed();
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
        self.cache.cells_changed();
        self.cache.walls_changed();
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
        let scene = self.scene(Rect::ZERO);
        let covers = |cell: usize| drawn(cell) && scene.passage(cell);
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
            self.cache.walls_changed();
        }
    }

    /// Replaces the maze with another of the same shape and size, keeping the view.
    pub(super) fn set_maze(&mut self, maze: Maze) {
        debug_assert_eq!((maze.rows(), maze.cols()), (self.maze.rows(), self.maze.cols()));
        let reshaped = maze.unit_shape != self.maze.unit_shape;
        self.maze = maze;
        self.own = None;
        self.seam = Seam::of(&self.maze, &self.polygons);
        self.marks.fill(None);
        self.halo = Halo::default();
        self.run.forget();
        self.unsee(None);
        self.cache.maze_changed();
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
