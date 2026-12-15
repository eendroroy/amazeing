use crate::cli::{self, ColorScheme, apart};
use crate::engine::{Mark, Share};
use crate::geometry::walls::{self, Segment};
use crate::geometry::{BORDER, Point, perimeter_inset, soften};
use crate::gui::effects::{self, MOST_PULSES, PULSE_GAP, PULSE_SECONDS, Sizes, fade};
use crate::gui::hit_grid::{HitGrid, distance_to};
use crate::gui::lighting::{EffectOptions, FADE_OUT_SECONDS, Finale, Light, Lit, MOST_BENT_CELLS, Pulse};
use crate::gui::viewport::Viewport;
use crate::maze::{BLOCK, Maze, Node, NodeFactory, OPEN, Rank, Terrain, Topology, UnitShape};
use crate::svg::{GROUND_SHOWS, blend, open_color};
use eframe::egui::{
    self, Color32, Mesh, PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2, epaint, vec2,
};
use std::sync::Arc;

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
}

/// How the canvas should treat this frame.
#[derive(Clone)]
pub(super) struct View {
    pub(super) perimeter: bool,
    /// Passages drawn grown until they meet, and walls as lines.
    pub(super) thin_walls: bool,
    /// How thick thin walls are, in maze units.
    pub(super) wall_width: f32,
    /// The primary button paints cells instead of panning.
    pub(super) painting: bool,
    /// Pan and zoom are locked, while a video is recorded.
    pub(super) locked: bool,
    /// Room Fit leaves around the maze while the recorder is on, as a share of its shorter side,
    /// so a video of the maze keeps the same room. None fits the maze edge to edge.
    pub(super) margin: Option<f32>,
    pub(super) effects: EffectOptions,
    pub(super) light: Option<Light>,
    /// Drawn over the maze in this order, the last on top.
    pub(super) pins: Vec<(Node, Pin)>,
    /// A picture stretched over the maze's area, and how strongly it shows: a map built from.
    pub(super) under: Option<(egui::TextureId, f32)>,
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
    /// The maze drawn in maze coordinates, kept until its cells come or go.
    world: Option<Painted>,
    /// The mesh last drawn, reused while nothing moves.
    mesh: Option<(Viewport, Pos2, Arc<Mesh>)>,
    /// Kept while walls are drawn thin.
    thin: Option<Thin>,
    /// The thin walls last drawn and how thick, reused while nothing moves.
    walls_mesh: Option<(Viewport, Pos2, f32, Arc<Mesh>)>,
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
    /// The walls around each passage, in maze coordinates.
    walls: Vec<Vec<Segment>>,
}

/// A mesh with a triangle fan per drawn cell, and where each cell's vertices are.
struct Painted {
    mesh: Mesh,
    /// The first vertex of each cell and how many it has; none for cells left out.
    cells: Vec<(u32, u32)>,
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
            world: None,
            mesh: None,
            thin: None,
            walls_mesh: None,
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

    /// Draws walls thin, or as cells again.
    fn set_thin(&mut self, on: bool) {
        if on == self.thin.is_some() {
            return;
        }
        self.thin = on.then(|| {
            let grid = self.maze.grid();
            Thin {
                outlines: walls::outlines(&self.maze, 1.0),
                neighbours: (0..self.polygons.len()).map(|cell| grid.neighbours(cell)).collect(),
                walls: vec![vec![]; self.polygons.len()],
            }
        });
        self.refresh_walls(0..self.polygons.len());
        // The cells change shape, and wall cells colour.
        self.world = None;
        self.mesh = None;
        self.walls_mesh = None;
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
                walls::cell_walls(&thin.outlines, &thin.neighbours[cell], cell, covers, 1.0)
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
        let visiting = |mark: Option<Mark>| matches!(mark, Some(Mark::Visiting(_)));
        if visiting(new) && !visiting(old) {
            self.reached[index] = self.clock;
            self.born[index] = self.motion;
            if self.pulses.last().is_none_or(|&(_, born)| self.motion - born >= PULSE_GAP) {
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

    /// How far each open cell lies from `start`, in steps through open cells, as a share of the
    /// farthest; NaN for the rest.
    fn distances_from(&self, start: Node) -> Vec<f32> {
        let cols = self.maze.cols();
        let open = |cell: usize| self.maze.data[cell / cols][cell % cols] != BLOCK;
        let grid = self.maze.grid();
        let mut steps = vec![f32::NAN; self.marks.len()];
        let first = start.row * cols + start.col;
        steps[first] = 0.0;
        let mut queue = std::collections::VecDeque::from([first]);
        while let Some(cell) = queue.pop_front() {
            for next in grid.neighbours(cell) {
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
    }

    /// Whether a run has marked any cell, or a build just finished.
    pub(super) fn is_marked(&self) -> bool {
        self.left.is_some() || self.marks.iter().any(Option::is_some)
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

    /// A cell's colour from its kind, terrain and mark.
    fn own_fill(&self, index: usize) -> Color32 {
        let cols = self.maze.cols();
        let (row, col) = (index / cols, index % cols);
        let cell = self.maze.data[row][col];
        match self.marks[index] {
            // Thin walls leave everything but the passages to the background.
            _ if self.thin.is_some() && !self.passage(index) => color(self.scheme.color_bg),
            // Unmarked open ground shows its terrain.
            None | Some(Mark::Open) if cell == OPEN => color(open_color(&self.scheme, self.maze.terrain(row, col))),
            // A run's mark on mud or water lets the ground show through.
            Some(
                mark @ (Mark::Visiting(_)
                | Mark::Traversed
                | Mark::Path
                | Mark::BestPath
                | Mark::Heat(_)
                | Mark::Reached(_)),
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
        let Some(mut world) = self.world.take() else {
            return;
        };
        let mut screen = self.mesh.take();
        for index in cells {
            let fill = self.fill_of(index);
            world.paint(index, fill);
            if let Some((_, _, mesh)) = &mut screen {
                paint(Arc::make_mut(mesh), world.cells[index], fill);
            }
        }
        self.world = Some(world);
        self.mesh = screen;
    }

    /// Recolours every cell; the screen mesh is made again from the recoloured one.
    fn repaint_all(&mut self) {
        self.mesh = None;
        if let Some(mut world) = self.world.take() {
            for index in 0..self.marks.len() {
                world.paint(index, self.fill_of(index));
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
        NodeFactory::new(self.maze.rows(), self.maze.cols()).at(row, col)
    }

    /// The maze's size in maze units, before zooming.
    pub(super) fn extent(&self) -> Vec2 {
        self.size
    }

    pub(super) fn fit(&mut self) {
        self.follow_fit = true;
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
        let far = self
            .maze
            .grid()
            .neighbours(index)
            .into_iter()
            .flat_map(|cell| self.polygons[cell].iter());
        far.map(|c| (c.0 - middle.0).hypot(c.1 - middle.1)).fold(0.0, f32::max) * self.view.scale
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
        matches!(self.maze.data[row][col], OPEN | BLOCK).then_some((row, col))
    }

    /// Draws the maze into the remaining space, handling pan, zoom and painting.
    pub(super) fn show(&mut self, ui: &mut egui::Ui, options: &View) -> Pointed {
        self.set_thin(options.thin_walls);
        let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        // No room at all unless a video is being framed.
        let fitted = match options.margin {
            Some(margin) => Viewport::fit_with_margin(self.size, area.size(), margin),
            None => Viewport::fit(self.size, area.size()),
        };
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
        let pans = if touching {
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
        painter.add(Shape::Mesh(match &lit {
            Some(lit) => self.lit_mesh(area.min, lit),
            None => self.mesh(area.min),
        }));
        if let Some((texture, alpha)) = options.under {
            // Cells are opaque, so the picture goes over them, faintly, below the walls.
            let inset = Vec2::splat(perimeter_inset(1.0));
            let corner = |world: Vec2| area.min + self.view.offset + world * self.view.scale;
            let rect = Rect::from_min_max(corner(inset), corner(self.size - inset));
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.image(texture, rect, uv, Color32::WHITE.gamma_multiply(alpha));
        }
        if let Some(walls) = self.walls_shape(area.min, options, lit.as_ref()) {
            painter.add(Shape::Mesh(walls));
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
        }
    }

    /// Notes when the start or goal came to its cell, so that a new one can be pointed out.
    fn note_ends(&mut self, pins: &[(Node, Pin)], time: f64) {
        let ends = pins.iter().filter(|(_, pin)| matches!(pin, Pin::Start | Pin::Goal));
        self.ends = ends
            .map(|&(node, pin)| {
                let seen = self.ends.iter().find(|&&(n, p, _)| (n, p) == (node, pin));
                (node, pin, seen.map_or(time, |&(_, _, since)| since))
            })
            .collect();
        let cols = self.maze.cols();
        let ends: Vec<usize> = self.ends.iter().map(|(node, _, _)| node.row * cols + node.col).collect();
        if self.halo.0.len() != self.marks.len() || self.halo.1 != ends {
            self.refresh_halo(ends);
        }
    }

    /// Works out the cells around the start and the goal that Beacon's halo covers.
    fn refresh_halo(&mut self, ends: Vec<usize>) {
        let cols = self.maze.cols();
        let grid = self.maze.grid();
        let open = |cell: usize| {
            grid.neighbours(cell)
                .into_iter()
                .filter(|&next| self.maze.data[next / cols][next % cols] != BLOCK)
                .collect()
        };
        let halo = effects::halo(self.marks.len(), &ends, open);
        self.halo = (halo, ends);
    }

    /// Draws the pins at their cells' centres, outlined in black or white, whichever stands out
    /// from the theme's background, so that they read on any cell.
    ///
    /// A cell with room for a whole pin, outline and all, holds it. A smaller cell is filled in a
    /// lighter shade of the pin's colour instead, inside a border that shifts between that colour
    /// and black or white, so that it catches the eye without covering any other cell. For a moment
    /// after a start or goal comes to such a cell, a ring closes in on it and fades. Returns whether
    /// such a border is shifting and the canvas needs drawing again.
    fn draw_pins(&self, painter: &egui::Painter, origin: Pos2, pins: &[(Node, Pin)], time: f64) -> bool {
        let edge = contrast(color(self.scheme.color_bg));
        let mut shifting = false;
        for &(node, pin) in pins {
            let index = node.row * self.maze.cols() + node.col;
            if self.room(node) * PIN_SHARE >= PIN_RADIUS + PIN_OUTLINE {
                let at = self.to_screen(origin, self.centre_of(node));
                self.draw_pin(painter, at, pin, PIN_RADIUS, edge);
            } else {
                self.draw_highlight(painter, origin, index, pin, edge, time);
                shifting = true;
                let since = self
                    .ends
                    .iter()
                    .find(|&&(n, p, _)| (n, p) == (node, pin))
                    .map(|&(_, _, since)| since);
                if let Some(age) = since.map(|since| time - since).filter(|&age| age < FLASH_TIME) {
                    let at = self.to_screen(origin, self.centre_of(node));
                    let settle = self.neighbours_reach(node) + RING_GAP;
                    draw_flash(painter, at, self.pin_color(pin), edge, settle, (age / FLASH_TIME) as f32);
                }
            }
        }
        shifting
    }

    /// The colour a pin is drawn in.
    fn pin_color(&self, pin: Pin) -> Color32 {
        match pin {
            Pin::Start => color(self.scheme.color_source),
            Pin::Goal => color(self.scheme.color_destination),
        }
    }

    /// Draws a whole pin within `radius` of `at`, its outline reaching [`PIN_OUTLINE`] past it.
    fn draw_pin(&self, painter: &egui::Painter, at: Pos2, pin: Pin, radius: f32, edge: Color32) {
        let paint = self.pin_color(pin);
        let outline = Stroke::new(1.5, edge);
        // A band whose outer side lies on `radius`, set on a wider band of the edge colour.
        let band = |width: f32| {
            let middle = radius - width / 2.0;
            painter.circle_stroke(at, middle, Stroke::new(width + 1.5, edge));
            painter.circle_stroke(at, middle, Stroke::new(width, paint));
        };
        match pin {
            Pin::Start => {
                painter.circle(at, radius, paint, outline);
            }
            Pin::Goal => {
                // A target: a ring and a dot, unlike the start's solid disc.
                band((radius * 0.4).max(2.0));
                painter.circle(at, radius * 0.35, paint, outline);
            }
        }
    }

    /// Fills a cell too small for its pin in a lighter shade of the pin's colour, inside a border
    /// that shifts between that colour and `edge` every [`SHIFT_PERIOD`] seconds. The border lies
    /// on the cell's sides and reaches no further than the gap around the cell.
    fn draw_highlight(&self, painter: &egui::Painter, origin: Pos2, index: usize, pin: Pin, edge: Color32, time: f64) {
        let paint = self.pin_color(pin);
        let corners = self.thin.as_ref().map_or(&self.shapes[index], |thin| &thin.outlines[index]);
        let points: Vec<Pos2> = corners.iter().map(|&corner| self.to_screen(origin, corner)).collect();
        let mut mesh = Mesh::default();
        let light = shade(paint, &self.scheme);
        mesh.vertices.extend(points.iter().map(|&pos| epaint::Vertex {
            pos,
            uv: epaint::WHITE_UV,
            color: light,
        }));
        triangulate(self.is_ring_cell(index), 0, corners, &mut mesh.indices);
        painter.add(Shape::mesh(mesh));
        let phase = (time / SHIFT_PERIOD * std::f64::consts::TAU).sin() * 0.5 + 0.5;
        let border = mix(paint, edge, phase as f32);
        painter.add(Shape::closed_line(points, Stroke::new(1.5, border)));
    }

    /// Whether a cell is one of a circular maze's ring cells, which are not convex.
    fn is_ring_cell(&self, index: usize) -> bool {
        self.maze.unit_shape == UnitShape::Circular && index >= self.maze.cols()
    }

    fn cell_under(&self, area: Rect, pointer: Pos2) -> Option<(usize, usize)> {
        self.cell_at(self.view.to_world(pointer - area.min))
    }

    /// Cells crossed since the last frame while the primary button is held.
    fn paint_stroke(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        area: Rect,
        painting: bool,
    ) -> (Vec<(usize, usize)>, bool) {
        let down = painting && response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
        let Some(now) = response.interact_pointer_pos().filter(|_| down) else {
            // A press and release within one frame arrives only as a click.
            if painting && response.clicked() && self.stroke.is_none() {
                let cell = response.interact_pointer_pos().and_then(|p| self.cell_under(area, p));
                return (cell.into_iter().collect(), true);
            }
            return (vec![], self.stroke.take().is_some());
        };
        let from = self.stroke.replace(now).unwrap_or(now);
        let samples = (from.distance(now) / STROKE_SPACING).ceil().max(1.0) as usize;
        let mut cells: Vec<_> = (1..=samples)
            .filter_map(|i| self.cell_under(area, from.lerp(now, i as f32 / samples as f32)))
            .collect();
        cells.dedup();
        (cells, false)
    }

    /// Where a point of the maze is on screen.
    fn to_screen(&self, origin: Pos2, (x, y): Point) -> Pos2 {
        origin + self.view.offset + vec2(x, y) * self.view.scale
    }

    /// A triangle fan per cell; void cells are left to the background.
    fn build_mesh(&self, place: impl Fn(Point) -> Pos2) -> Painted {
        let mut mesh = Mesh::default();
        let mut cells = vec![(0, 0); self.polygons.len()];
        let mut corners = vec![];
        for (index, (cell, polygon)) in self.maze.data.iter().flatten().zip(&self.shapes).enumerate() {
            if !matches!(*cell, OPEN | BLOCK) {
                continue;
            }
            let fill = self.fill_of(index);
            corners.clone_from(self.thin.as_ref().map_or(polygon, |thin| &thin.outlines[index]));
            let base = mesh.vertices.len() as u32;
            mesh.vertices.extend(corners.iter().map(|&point| epaint::Vertex {
                pos: place(point),
                uv: epaint::WHITE_UV,
                color: fill,
            }));
            let count = corners.len() as u32;
            cells[index] = (base, count);
            triangulate(self.is_ring_cell(index), base, &corners, &mut mesh.indices);
        }
        Painted { mesh, cells }
    }

    /// The light for this frame on a canvas of `area` points, with sizes from its shorter side.
    fn lit<'a>(&self, effects: &'a EffectOptions, light: Light, area: Vec2) -> Lit<'a> {
        let index = light.cell.row * self.maze.cols() + light.cell.col;
        let sizes = Sizes::new(area.min_elem(), self.cell_size * self.view.scale, effects.strength);
        let mut lit = Lit {
            effects,
            light,
            sizes,
            focus: self.centres.get(index).copied().unwrap_or_default(),
            scale: self.view.scale,
            bends: true,
            pulses: vec![],
        };
        if effects.effects.ripple {
            lit.pulses = self
                .pulses
                .iter()
                .map(|&(at, born)| Pulse { at, age: light.motion - born })
                .filter(|pulse| (0.0..PULSE_SECONDS).contains(&pulse.age))
                .collect();
        }
        lit.bends = self.in_reach(&lit).count() <= MOST_BENT_CELLS;
        lit
    }

    /// The drawn cells an effect around the lit cell, or a ripple, reaches.
    fn in_reach<'a>(&'a self, lit: &'a Lit) -> impl Iterator<Item = usize> + 'a {
        let cells = self.world.as_ref().map(|world| world.cells.as_slice());
        self.centres.iter().enumerate().filter_map(move |(index, &centre)| {
            let drawn = cells.is_none_or(|cells| cells.get(index).is_some_and(|&(_, count)| count > 0));
            (drawn && lit.touches(centre)).then_some(index)
        })
    }

    /// The maze on screen with the light on: the cached drawing, faded by the torch, with only
    /// the cells in the effects' reach, and the cells the effects along the run change, drawn
    /// again.
    fn lit_mesh(&mut self, origin: Pos2, lit: &Lit) -> Arc<Mesh> {
        if lit.effects.along().frontier {
            self.refresh_frontier();
        }
        let base = self.mesh(origin);
        let mut mesh = (*base).clone();
        let ambient = lit.ambient();
        let background = lit.light.background;
        if ambient < 1.0 {
            for vertex in &mut mesh.vertices {
                vertex.color = toward(vertex.color, background, ambient);
            }
        }
        let Some(world) = &self.world else { return Arc::new(mesh) };
        let cells: Box<dyn Iterator<Item = usize>> = if lit.effects.reaches_every_cell() || lit.finale().is_some() {
            Box::new(0..self.centres.len())
        } else {
            Box::new(self.in_reach(lit))
        };
        let mut corners = vec![];
        for index in cells {
            let (start, count) = world.cells[index];
            if count == 0 {
                continue;
            }
            let centre = self.centres[index];
            let near = lit.touches(centre);
            let (along, scale, door) = self.run_look(index, lit);
            if !near && along.is_none() && scale == 1.0 && door == 0.0 {
                continue;
            }
            corners.clone_from(self.thin.as_ref().map_or(&self.shapes[index], |thin| &thin.outlines[index]));
            if corners.len() != count as usize {
                continue;
            }
            if scale != 1.0 {
                for point in &mut corners {
                    *point = (centre.0 + (point.0 - centre.0) * scale, centre.1 + (point.1 - centre.1) * scale);
                }
            }
            let fill = along.unwrap_or_else(|| self.fill_of(index));
            let fill = if near {
                lit.light_cell(centre, fill, &mut corners)
            } else {
                toward(fill, background, ambient)
            };
            for (vertex, &point) in mesh.vertices[start as usize..(start + count) as usize].iter_mut().zip(&corners) {
                vertex.pos = self.to_screen(origin, point);
                vertex.color = fill;
            }
            if door > 0.0 {
                self.draw_door(&mut mesh, origin, centre, &corners, fill, door);
            }
        }
        Arc::new(mesh)
    }

    /// Adds a frontier door to `mesh`: the cell with corners `corners` around `centre`, drawn smaller
    /// over it, its colour `fill` moved `amount` of the way toward the colour opposite its lightness,
    /// so that a ring of the cell's own colour frames it.
    fn draw_door(&self, mesh: &mut Mesh, origin: Pos2, centre: Point, corners: &[Point], fill: Color32, amount: f32) {
        let fill = fill.to_array();
        let [r, g, b, a] = effects::mix(fill, effects::frontier_mark(fill), amount);
        let colour = Color32::from_rgba_premultiplied(r, g, b, a);
        let inset = effects::FRONTIER_INSET;
        let door: Vec<Point> = corners
            .iter()
            .map(|point| (centre.0 + (point.0 - centre.0) * inset, centre.1 + (point.1 - centre.1) * inset))
            .collect();
        let base = mesh.vertices.len() as u32;
        for &point in &door {
            mesh.colored_vertex(self.to_screen(origin, point), colour);
        }
        clip_ears(base, &door, &mut mesh.indices);
    }

    /// How the effects along the run show a cell: its colour, when they change it, how large it is
    /// drawn, and how strongly a frontier door shows on it (0 = none).
    fn run_look(&self, index: usize, lit: &Lit) -> (Option<Color32>, f32, f32) {
        let along = lit.effects.along();
        let sizes = &lit.sizes;
        let rgb = |colour: Color32| [colour.r(), colour.g(), colour.b()];
        let background = rgb(lit.light.background);
        // Halfway from the accent to white, so the effects stand out on what they cross.
        let bright = effects::bright(rgb(lit.light.accent));
        // After a build, the marks it left, until a new run marks the cell.
        let mark = self.marks[index].or_else(|| self.left.as_ref().and_then(|left| left[index]));
        let mut fill: Option<[u8; 4]> = None;
        let own = |fill: Option<[u8; 4]>| fill.unwrap_or_else(|| self.fill_of(index).to_array());
        if along.reveal && mark.is_none() {
            fill = Some(effects::unreached(own(fill), background, sizes));
        }
        if along.backtrack && matches!(mark, Some(Mark::Open | Mark::Traversed)) {
            fill = Some(effects::left_behind(own(fill), background, sizes));
        }
        // Drawn over the cell after everything else, so that a fresh trail does not hide it.
        let mut door = if along.frontier && self.frontier.as_ref().is_some_and(|frontier| frontier[index]) {
            effects::frontier(lit.light.motion, lit.effects.effects.calm, sizes)
        } else {
            0.0
        };
        let mut scale = 1.0;
        // The trail holds while the run is paused; a cell still growing finishes.
        let trail = if along.trail {
            effects::trail(lit.light.time - self.reached[index], sizes)
        } else {
            0.0
        };
        if trail > 0.0 {
            fill = Some(effects::mix(own(fill), bright, trail));
        }
        if along.pop {
            scale = effects::pop(lit.light.motion - self.born[index], sizes);
        }
        if along.beacon
            && let Some(&ring) = self.halo.0.get(index).filter(|&&ring| ring > 0.0)
        {
            let still = lit.effects.effects.calm;
            let amount = ring * effects::beacon(lit.light.motion, still, sizes);
            fill = Some(effects::mix(own(fill), bright, amount));
        }
        // These come and go with the run.
        let fade = lit.light.fade;
        if fade < 1.0 {
            fill = fill.map(|[r, g, b, _]| effects::mix(own(None), [r, g, b], fade));
            scale = 1.0 + (scale - 1.0) * fade;
            door *= fade;
        }
        // After a watched build, one wave crosses the new maze by distance from the start.
        if along.flow
            && let (Some(flood), Some((_, start))) = (&self.flood, &self.settling)
            && let Some(&share) = flood.get(index).filter(|share| !share.is_nan())
        {
            let amount = effects::flood((lit.light.motion - start) / FADE_OUT_SECONDS, share, sizes);
            if amount > 0.0 {
                fill = Some(effects::mix(own(fill), bright, amount));
            }
        }
        let route_at = self.flow_at.get(index).copied().filter(|at| !at.is_nan());
        let route_length = self.flow.last().map_or(0.0, |&(_, along)| along) * lit.scale;
        if along.flow
            && let Some(&place) = self.flow_index.get(index).filter(|place| !place.is_nan())
        {
            let (head, speed) = self.flow_head;
            let amount = effects::flow(head, place, self.flow.len() as f32, speed, sizes);
            if amount > 0.0 {
                fill = Some(effects::mix(own(fill), bright, amount));
            }
        }
        if let Some(finale) = lit.finale() {
            let age = finale.age(lit.light.motion);
            // How far the band has gone past this cell, from where it started.
            let Finale::Burst(_) = finale;
            let behind = route_at.and_then(|at| {
                let from_goal = route_length - at * lit.scale;
                effects::finale_front(age, route_length, sizes).map(|front| front - from_goal)
            });
            let amount = behind.map_or(0.0, |behind| effects::finale(behind, sizes));
            if amount > 0.0 {
                fill = Some(effects::mix(own(fill), bright, amount));
            }
        }
        (fill.map(|[r, g, b, a]| Color32::from_rgba_premultiplied(r, g, b, a)), scale, door)
    }

    /// The maze on screen: the mesh in maze coordinates, moved to where the view puts it.
    fn mesh(&mut self, origin: Pos2) -> Arc<Mesh> {
        if let Some((view, at, mesh)) = &self.mesh
            && *view == self.view
            && *at == origin
        {
            return mesh.clone();
        }
        let world = match self.world.take() {
            Some(world) => world,
            None => self.build_mesh(|(x, y)| Pos2::new(x, y)),
        };
        let mut mesh = world.mesh.clone();
        for vertex in &mut mesh.vertices {
            vertex.pos = self.to_screen(origin, (vertex.pos.x, vertex.pos.y));
        }
        self.world = Some(world);
        let mesh = Arc::new(mesh);
        self.mesh = Some((self.view, origin, mesh.clone()));
        mesh
    }

    /// The thin walls on screen, if walls are thin, kept while nothing moves and no light is on.
    fn walls_shape(&mut self, origin: Pos2, options: &View, lit: Option<&Lit>) -> Option<Arc<Mesh>> {
        self.thin.as_ref()?;
        let width = options.wall_width;
        if let Some(lit) = lit {
            return Some(Arc::new(self.build_walls(origin, width, Some(lit))));
        }
        if let Some((view, at, drawn, mesh)) = &self.walls_mesh
            && *view == self.view
            && *at == origin
            && *drawn == width
        {
            return Some(mesh.clone());
        }
        let mesh = Arc::new(self.build_walls(origin, width, None));
        self.walls_mesh = Some((self.view, origin, width, mesh.clone()));
        Some(mesh)
    }

    /// A bar `width` maze units thick along every thin wall, and at least a point thick, moved and
    /// lit as the light moves and lights its cell. Exports use the same units, so they match.
    fn build_walls(&self, origin: Pos2, width: f32, lit: Option<&Lit>) -> Mesh {
        let mut mesh = Mesh::default();
        let Some(thin) = &self.thin else { return mesh };
        let width = (width * self.view.scale).max(1.0);
        let plain = color(self.scheme.color_block);
        let ambient = lit.map_or(1.0, Lit::ambient);
        for (index, segments) in thin.walls.iter().enumerate() {
            if segments.is_empty() {
                continue;
            }
            let centre = self.centres[index];
            let near = lit.filter(|lit| lit.touches(centre));
            let fill = match (near, lit) {
                (Some(lit), _) => lit.colour(centre, plain),
                (None, Some(lit)) => toward(plain, lit.light.background, ambient),
                (None, None) => plain,
            };
            for &(a, b) in segments {
                let mut ends = [a, b];
                if let Some(lit) = near {
                    lit.deform(centre, &mut ends);
                }
                bar(&mut mesh, self.to_screen(origin, ends[0]), self.to_screen(origin, ends[1]), width, fill);
            }
        }
        mesh
    }
}

/// `fill` moved toward `background`, keeping `kept` of the way from it; colours are premultiplied,
/// so the background is taken at the fill's alpha.
fn toward(fill: Color32, background: Color32, kept: f32) -> Color32 {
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
fn bar(mesh: &mut Mesh, a: Pos2, b: Pos2, width: f32, fill: Color32) {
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

fn fill(scheme: &ColorScheme, cell: i8, mark: Option<Mark>) -> Color32 {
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
    }
}

/// Draws the ring that points out a new end at `at`, `progress` of the way through its time: it
/// closes in from [`FLASH_REACH`] points out, slowing as it comes, and settles with its inner side
/// `settle` points from the middle, past the cells next to the end, fading as it goes.
fn draw_flash(painter: &egui::Painter, at: Pos2, paint: Color32, edge: Color32, settle: f32, progress: f32) {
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
fn triangulate(ring: bool, base: u32, corners: &[Point], indices: &mut Vec<u32>) {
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
fn clip_ears(base: u32, corners: &[Point], indices: &mut Vec<u32>) {
    let cross = |a: Point, b: Point, c: Point| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let area: f32 = (0..corners.len())
        .map(|i| cross((0.0, 0.0), corners[i], corners[(i + 1) % corners.len()]))
        .sum();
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
            let twice: f32 = (0..polygon.len())
                .map(|i| {
                    let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
                    a.0 * b.1 - b.0 * a.1
                })
                .sum();
            twice.abs() / 2.0
        })
        .collect();
    if areas.is_empty() {
        1.0
    } else {
        (areas.iter().sum::<f32>() / areas.len() as f32).sqrt()
    }
}

fn centre(points: &[Point]) -> Point {
    let sum = points.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
    (sum.0 / points.len() as f32, sum.1 / points.len() as f32)
}

/// Black or white, whichever reads on `background`.
pub(super) fn contrast(background: Color32) -> Color32 {
    if egui::Rgba::from(background).intensity() > 0.18 {
        Color32::BLACK
    } else {
        Color32::WHITE
    }
}

fn mix(from: Color32, to: Color32, amount: f32) -> Color32 {
    from.lerp_to_gamma(to, amount.clamp(0.0, 1.0))
}

/// A shade of `paint` that tells apart a mark drawn from it, such as the best path from the path:
/// `paint` mixed towards white or black, whichever leaves it further from both passages and walls,
/// while still visibly different from `paint`. In a dark scheme that is lighter, and in a light
/// one usually darker; a colour between the passages and the walls goes towards the one it is
/// further from.
fn shade(paint: Color32, scheme: &ColorScheme) -> Color32 {
    let hex = |c: Color32| u32::from_be_bytes([0, c.r(), c.g(), c.b()]);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::ArgEffect;

    /// The zoom at which `shape` at `rows` × `cols` fits `area`.
    fn fitted_zoom(shape: UnitShape, rows: usize, cols: usize, area: Vec2) -> f32 {
        let mut canvas = Canvas::new(crate::engine::blank_maze(shape, rows, cols, 1.0), &ColorScheme::default());
        canvas.view = Viewport::fit(canvas.size, area);
        canvas.zoom()
    }

    #[test]
    fn a_hexagon_maze_of_45_by_56_fits_a_typical_canvas_at_about_100_percent() {
        let zoom = fitted_zoom(UnitShape::Hexagon, 45, 56, vec2(1041.0, 780.0));
        assert!((0.95..=1.05).contains(&zoom), "{zoom}");
    }

    #[test]
    fn a_square_maze_of_the_same_size_fits_at_about_the_same_zoom() {
        // Today's square unit is not the hexagon's, but 100% means the same cell size.
        let square = fitted_zoom(UnitShape::Square, 45, 56, vec2(1041.0, 780.0));
        assert!((0.9..=1.05).contains(&square), "{square}");
    }
    use crate::gui::effects::{MOST_PULSES, PULSE_GAP};
    use crate::maze::{BLOCK, UnitShape, VOID};

    /// Run with `cargo test --release -- --ignored --nocapture race_frame`.

    #[test]
    fn overlay_shares_stand_apart_from_each_other_passages_and_walls_in_every_theme() {
        let hex = |c: Color32| u32::from_be_bytes([0, c.r(), c.g(), c.b()]);
        for name in crate::gui::themes::names() {
            let scheme = crate::gui::themes::bundled(name).unwrap();
            let shares = [Share::First, Share::Second, Share::Both]
                .map(|share| hex(fill(&scheme, OPEN, Some(Mark::Reached(share)))));
            for (index, &share) in shares.iter().enumerate() {
                assert!(cli::contrast(share, scheme.color_open) >= 1.4, "{name} {index} on passages");
                assert!(cli::contrast(share, scheme.color_block) >= 1.4, "{name} {index} by walls");
                for &other in &shares[index + 1..] {
                    assert!(apart(share, other) >= 0.1, "{name} {index} against another share");
                }
            }
        }
    }

    #[test]
    fn the_best_path_stands_apart_from_passages_walls_and_the_path_in_every_theme() {
        let hex = |c: Color32| u32::from_be_bytes([0, c.r(), c.g(), c.b()]);
        for name in crate::gui::themes::names() {
            let scheme = crate::gui::themes::bundled(name).unwrap();
            let shade = hex(fill(&scheme, OPEN, Some(Mark::BestPath)));
            assert!(cli::contrast(shade, scheme.color_open) >= 2.0, "{name} on passages");
            assert!(cli::contrast(shade, scheme.color_block) >= 2.0, "{name} by walls");
            assert!(apart(shade, scheme.color_path) >= 0.08, "{name} against the path");
        }
        // Dark schemes keep their lighter shades; light ones darken a colour that is lighter than walls.
        let twilight = crate::gui::themes::bundled("twilight-aurora").unwrap();
        let parchment = cli::light_example();
        let best = |scheme: &ColorScheme| hex(fill(scheme, OPEN, Some(Mark::BestPath)));
        assert!(cli::contrast(best(&twilight), 0xffffff) < cli::contrast(twilight.color_path, 0xffffff));
        assert!(cli::contrast(best(&parchment), 0xffffff) > cli::contrast(parchment.color_path, 0xffffff));
    }

    #[test]
    #[ignore = "a measurement, not a check"]
    fn race_frame_cost() {
        let mut canvases: Vec<Canvas> = (0..4)
            .map(|_| Canvas::new(Maze::new(UnitShape::Square, 300, 500, OPEN), &ColorScheme::default()))
            .collect();
        canvases.iter_mut().for_each(|canvas| drop(canvas.mesh(Pos2::ZERO)));
        let started = std::time::Instant::now();
        for frame in 0..10 {
            for canvas in &mut canvases {
                // Each lane shows a step: a few cells change.
                let marks: Vec<_> = (0..4).map(|i| (canvas.node(frame, i).unwrap(), Mark::Traversed)).collect();
                canvas.apply(&marks);
                canvas.mesh(Pos2::ZERO);
            }
        }
        println!("four 300x500 lanes, marked: {:.2} ms per frame", started.elapsed().as_secs_f64() * 100.0);
        let started = std::time::Instant::now();
        for _ in 0..10 {
            for canvas in &mut canvases {
                canvas.view.offset += vec2(1.0, 0.0);
                canvas.mesh(Pos2::ZERO);
            }
        }
        println!("four 300x500 lanes, panned: {:.1} ms per frame", started.elapsed().as_secs_f64() * 100.0);
    }

    /// Run with `cargo test --release -- --ignored --nocapture pan_and_mark_frame_cost`.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn pan_and_mark_frame_cost() {
        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 300, 500, OPEN), &ColorScheme::default());
        canvas.mesh(Pos2::ZERO);
        let started = std::time::Instant::now();
        for _ in 0..20 {
            canvas.view.offset += vec2(1.0, 0.0);
            canvas.mesh(Pos2::ZERO);
        }
        println!("300x500 panned: {:.2} ms per frame", started.elapsed().as_secs_f64() * 50.0);
        let node = canvas.node(10, 10).unwrap();
        let started = std::time::Instant::now();
        for rank in 0..20 {
            canvas.apply(&[(node, Mark::Visiting(Rank::MAX - rank))]);
            canvas.mesh(Pos2::ZERO);
        }
        println!("300x500 one cell marked: {:.2} ms per frame", started.elapsed().as_secs_f64() * 50.0);
    }

    /// The mesh on screen must be the one a fresh build would give, and so must the walls.
    fn assert_fresh(canvas: &mut Canvas, origin: Pos2, after: &str) {
        let fresh = canvas.build_mesh(|point| canvas.to_screen(origin, point)).mesh;
        let shown = canvas.mesh(origin);
        assert_eq!((&shown.vertices, &shown.indices), (&fresh.vertices, &fresh.indices), "after {after}");
        let Some(kept) = canvas.thin.as_ref().map(|thin| thin.walls.clone()) else {
            return;
        };
        let shown = canvas.walls_shape(origin, &view(), None).unwrap();
        canvas.refresh_walls(0..canvas.polygons.len());
        assert_eq!(kept, canvas.thin.as_ref().unwrap().walls, "walls after {after}");
        let fresh = canvas.walls_shape(origin, &view(), None).unwrap();
        assert_eq!((&shown.vertices, &shown.indices), (&fresh.vertices, &fresh.indices), "wall bars after {after}");
    }

    fn view() -> View {
        View {
            under: None,
            locked: false,
            margin: None,
            perimeter: false,
            thin_walls: true,
            wall_width: walls::WALL_WIDTH,
            painting: false,
            effects: EffectOptions::default(),
            light: None,
            pins: vec![],
        }
    }

    #[test]
    fn a_recoloured_or_moved_mesh_matches_one_built_afresh() {
        for thin in [false, true] {
            recoloured_or_moved(thin);
        }
    }

    fn recoloured_or_moved(thin: bool) {
        let scheme = ColorScheme::default();
        let mut maze = Maze::new(UnitShape::Hexagon, 4, 5, OPEN);
        maze.data[0][0] = VOID;
        let mut canvas = Canvas::new(maze, &scheme);
        canvas.set_thin(thin);
        let origin = Pos2::new(3.0, 4.0);
        let node = |canvas: &Canvas, row, col| canvas.node(row, col).unwrap();
        assert_fresh(&mut canvas, origin, "the first build");

        canvas.view.offset += vec2(5.0, -2.0);
        canvas.view.scale = 3.0;
        assert_fresh(&mut canvas, origin, "a pan and zoom");
        canvas.apply(&[(node(&canvas, 1, 1), Mark::Visiting(Rank::MAX))]);
        assert_fresh(&mut canvas, origin, "a mark");
        let marks = [(node(&canvas, 1, 2), Mark::Path), (node(&canvas, 1, 1), Mark::Traversed)];
        let changes = canvas.apply_recorded(&marks);
        assert_fresh(&mut canvas, origin, "recorded marks");
        canvas.replay(&changes, true);
        assert_fresh(&mut canvas, origin, "a step back");
        canvas.set_cell((2, 2), BLOCK);
        assert_fresh(&mut canvas, origin, "a wall");
        canvas.set_cell((0, 0), OPEN);
        assert_fresh(&mut canvas, origin, "a void cell opened");
        canvas.set_cell((2, 3), VOID);
        assert_fresh(&mut canvas, origin, "a cell made void");
        canvas.set_terrain((1, 3), Terrain::Mud);
        assert_fresh(&mut canvas, origin, "terrain");
        let other = ColorScheme {
            color_open: 0x12_34_56,
            ..scheme.clone()
        };
        canvas.set_scheme(&other);
        assert_fresh(&mut canvas, origin, "a theme");
        canvas.reset_colors();
        assert_fresh(&mut canvas, origin, "a reset");
        let mut maze = Maze::new(UnitShape::Hexagon, 4, 5, BLOCK);
        maze.data[3][4] = VOID;
        canvas.set_maze(maze);
        assert_fresh(&mut canvas, origin, "a new maze");
        canvas.apply(&[(node(&canvas, 2, 2), Mark::Visiting(Rank::MAX))]);
        assert_fresh(&mut canvas, origin, "a cell carved out of walls");
    }

    /// The segments of an SVG path's `M x,y L x,y` pieces.
    fn svg_walls(svg: &str) -> Vec<Segment> {
        let Some(start) = svg.find("<path d=\"") else {
            return vec![];
        };
        let path = &svg[start + 9..];
        let path = &path[..path.find('"').unwrap()];
        let point = |text: &str| {
            let (x, y) = text.split_once(',').unwrap();
            (x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap())
        };
        path.split('M')
            .filter(|piece| !piece.is_empty())
            .map(|piece| {
                let (a, b) = piece.trim().split_once('L').unwrap();
                (point(a), point(b))
            })
            .collect()
    }

    #[test]
    fn thin_walls_agree_on_the_canvas_in_svg_and_in_png() {
        let scheme = ColorScheme::default();
        for shape in UnitShape::ALL {
            let (rows, cols) = if shape == UnitShape::Penrose { (14, 14) } else { (6, 7) };
            let mut maze = Maze::new(shape, rows, cols, OPEN);
            for index in (0..rows * cols).filter(|i| i % 3 == 1) {
                maze.data[index / cols][index % cols] = BLOCK;
            }
            maze.data[0][0] = VOID;
            let mut canvas = Canvas::new(maze.clone(), &scheme);
            canvas.set_thin(true);
            let thin = canvas.thin.as_ref().unwrap();
            let walls: Vec<Segment> = thin.walls.concat();
            assert!(!walls.is_empty(), "{shape}");

            // The canvas draws passages as their grown outlines and wall cells as the background.
            let painted = canvas.build_mesh(|(x, y)| Pos2::new(x, y));
            for (index, &(start, count)) in painted.cells.iter().enumerate().filter(|(_, cell)| cell.1 > 0) {
                let vertices = &painted.mesh.vertices[start as usize..(start + count) as usize];
                let corners: Vec<Point> = vertices.iter().map(|v| (v.pos.x, v.pos.y)).collect();
                assert_eq!(corners, thin.outlines[index], "{shape} {index}");
                let open = maze.data[index / cols][index % cols] == OPEN;
                let background = vertices[0].color == color(scheme.color_bg);
                assert_eq!(open, !background, "{shape} {index}");
            }

            // The SVG draws the same walls and only the passages.
            let look = crate::svg::Look {
                thin_walls: true,
                ..Default::default()
            };
            let svg = crate::svg::to_svg(&maze, &scheme, look, &[], &vec![]);
            let drawn = svg_walls(&svg);
            assert_eq!(drawn.len(), walls.len(), "{shape}");
            for (&(a, b), &(c, d)) in walls.iter().zip(&drawn) {
                let near = |p: Point, q: Point| (p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01;
                assert!(near(a, c) && near(b, d), "{shape}: {a:?} {b:?} against {c:?} {d:?}");
            }
            let passages = (0..rows * cols)
                .filter(|&i| maze.data[i / cols][i % cols] == OPEN && !thin.outlines[i].is_empty())
                .count();
            assert_eq!(svg.matches("<polygon").count(), passages, "{shape}");

            // The PNG draws a wall across the middle of every wall the canvas draws.
            let picture = crate::raster::Painter::new(shape, rows, cols, 1.0)
                .unwrap()
                .with_thin_walls(&maze, scheme.color_block, walls::WALL_WIDTH)
                .draw(&crate::svg::cell_colors(&maze, &scheme, &[], &vec![]), scheme.color_bg, None);
            let pixel = |(x, y): Point| crate::raster::rgb_of(*picture.get_pixel(x as u32, y as u32));
            for &(a, b) in &walls {
                let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                assert_eq!(pixel(middle), scheme.color_block, "{shape}: no wall at {middle:?}");
            }
            for (index, outline) in thin.outlines.iter().enumerate().filter(|(_, o)| !o.is_empty()) {
                let open = maze.data[index / cols][index % cols] == OPEN;
                let at = pixel(centre(outline));
                assert!(if open { at != scheme.color_bg } else { at != scheme.color_open }, "{shape} {index}");
            }

            // On the smallest GIF, walls stay a pixel thick, so they still show.
            let zoom = 0.1;
            let small = crate::raster::Painter::new(shape, rows, cols, zoom)
                .unwrap()
                .with_thin_walls(&maze, scheme.color_block, walls::WALL_WIDTH)
                .draw(&crate::svg::cell_colors(&maze, &scheme, &[], &vec![]), scheme.color_bg, None);
            let tiles = walls::outlines(&maze, zoom);
            for (a, b) in walls::maze_walls(&maze, &tiles, zoom) {
                let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
                // A wall along the outer edge may lie on the picture's last column or row.
                let (x, y) = ((middle.0 as u32).min(small.width() - 1), (middle.1 as u32).min(small.height() - 1));
                let at = crate::raster::rgb_of(*small.get_pixel(x, y));
                assert!(at != scheme.color_bg && at != scheme.color_open, "{shape}: wall at {middle:?} faded");
            }
        }
    }

    #[test]
    fn thin_walls_leave_hit_testing_to_the_cells() {
        for shape in UnitShape::ALL {
            let (rows, cols) = if shape == UnitShape::Penrose { (14, 14) } else { (4, 5) };
            let mut canvas = Canvas::new(Maze::new(shape, rows, cols, OPEN), &ColorScheme::default());
            // The first cell past the top row; the irregular grids leave some places empty.
            let wall = (cols..rows * cols).find(|&i| !canvas.polygons[i].is_empty()).unwrap();
            canvas.set_cell((wall / cols, wall % cols), BLOCK);
            let before: Vec<_> = (0..rows * cols)
                .filter(|&i| !canvas.polygons[i].is_empty())
                .map(|i| canvas.cell_at(centre(&canvas.polygons[i])))
                .collect();
            canvas.set_thin(true);
            let after: Vec<_> = (0..rows * cols)
                .filter(|&i| !canvas.polygons[i].is_empty())
                .map(|i| canvas.cell_at(centre(&canvas.polygons[i])))
                .collect();
            assert_eq!(before, after, "{shape}");
            // A wall cell, drawn as nothing, can still be picked to open it.
            let picked = canvas.cell_at(centre(&canvas.polygons[wall]));
            assert_eq!(picked, Some((wall / cols, wall % cols)), "{shape}");
        }
    }

    #[test]
    fn thin_walls_follow_carved_cells() {
        let scheme = ColorScheme::default();
        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 5, 5, BLOCK), &scheme);
        canvas.set_thin(true);
        let walls = |canvas: &Canvas, row: usize, col: usize| canvas.thin.as_ref().unwrap().walls[row * 5 + col].len();
        assert_eq!(canvas.thin.as_ref().unwrap().walls.concat(), vec![]);
        // A generator carving through walls opens cells by marking them.
        canvas.apply(&[(canvas.node(2, 2).unwrap(), Mark::Visiting(Rank::MAX))]);
        assert_eq!(walls(&canvas, 2, 2), 4);
        canvas.apply(&[(canvas.node(2, 3).unwrap(), Mark::Open)]);
        assert_eq!((walls(&canvas, 2, 2), walls(&canvas, 2, 3)), (3, 3));
        assert_eq!(canvas.fills()[0], color(scheme.color_bg));

        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 3, OPEN), &scheme);
        canvas.set_thin(true);
        let edge = |canvas: &Canvas| {
            let walls = &canvas.thin.as_ref().unwrap().walls;
            (walls[1].len(), walls[2].len())
        };
        // The middle cell has walls above and below; the last one has three.
        assert_eq!(edge(&canvas), (2, 3));
        canvas.set_cell((0, 2), BLOCK);
        assert_eq!(edge(&canvas), (3, 0));

        // A new thickness draws the bars again, that thick.
        let thick = View { wall_width: 7.0, ..view() };
        let before = canvas.walls_shape(Pos2::ZERO, &view(), None).unwrap();
        let after = canvas.walls_shape(Pos2::ZERO, &thick, None).unwrap();
        assert!(!Arc::ptr_eq(&before, &after));
        let across = |mesh: &Mesh| mesh.vertices[0].pos.distance(mesh.vertices[3].pos);
        assert!((across(&before) - walls::WALL_WIDTH).abs() < 0.01 && (across(&after) - 7.0).abs() < 0.01);

        // A solver's marks change no wall, so the bars on screen are kept.
        let bars = canvas.walls_shape(Pos2::ZERO, &view(), None).unwrap();
        canvas.apply(&[(canvas.node(0, 0).unwrap(), Mark::Path)]);
        assert!(Arc::ptr_eq(&bars, &canvas.walls_shape(Pos2::ZERO, &view(), None).unwrap()));
        canvas.set_cell((0, 1), BLOCK);
        assert!(!Arc::ptr_eq(&bars, &canvas.walls_shape(Pos2::ZERO, &view(), None).unwrap()));
    }

    #[test]
    fn open_terrain_has_its_own_colour_and_shows_through_marks() {
        let scheme = ColorScheme::default();
        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 3, OPEN), &scheme);
        canvas.set_terrain((0, 1), Terrain::Mud);
        canvas.set_terrain((0, 2), Terrain::Water);
        let fills = canvas.fills();
        assert_eq!(fills, [color(scheme.color_open), color(scheme.color_mud), color(scheme.color_water)]);
        let path = [0, 1, 2].map(|col| (canvas.node(0, col).unwrap(), Mark::Path));
        canvas.apply(&path);
        let [plain, mud, water] = canvas.fills()[..] else { unreachable!() };
        // Plain ground takes the mark; mud and water mix theirs in, and stay apart.
        assert_eq!(plain, color(scheme.color_path));
        assert!(mud != plain && water != plain && mud != water);
        let amount = f32::from(GROUND_SHOWS) / 255.0;
        assert_eq!(mud, mix(color(scheme.color_path), color(scheme.color_mud), amount));
    }

    #[test]
    fn rounded_cells_keep_their_size_and_ring_cells_are_covered_whole() {
        let canvas = Canvas::new(Maze::new(UnitShape::Square, 3, 3, OPEN), &ColorScheme::default());
        let (polygon, shape) = (&canvas.polygons[4], &canvas.shapes[4]);
        assert_eq!(shape.len(), polygon.len() * 5);
        let span = |points: &[Point]| {
            points.iter().map(|p| p.0).fold(f32::MIN, f32::max) - points.iter().map(|p| p.0).fold(f32::MAX, f32::min)
        };
        assert!((span(shape) - span(polygon)).abs() < 0.01, "rounding trims corners, not sides");

        let area = |points: &[Point]| {
            (0..points.len())
                .map(|i| {
                    let (a, b) = (points[i], points[(i + 1) % points.len()]);
                    a.0 * b.1 - b.0 * a.1
                })
                .sum::<f32>()
                .abs()
                / 2.0
        };
        let circle = Canvas::new(Maze::new(UnitShape::Circular, 4, 8, OPEN), &ColorScheme::default());
        let mesh = circle.build_mesh(|(x, y)| Pos2::new(x, y)).mesh;
        let covered = mesh
            .indices
            .chunks(3)
            .map(|t| {
                area(&[t[0], t[1], t[2]].map(|i| (mesh.vertices[i as usize].pos.x, mesh.vertices[i as usize].pos.y)))
            })
            .sum::<f32>();
        let drawn: f32 = circle.shapes.iter().map(|shape| area(shape)).sum();
        let sharp: f32 = circle.polygons.iter().map(|polygon| area(polygon)).sum();
        assert!((covered - drawn).abs() < drawn * 1e-3, "triangles {covered} cover the cells {drawn}");
        assert!(drawn < sharp * 0.995, "ring cells lose their corners: {drawn} of {sharp}");
    }

    #[test]
    fn mesh_and_hit_test_skip_void_cells() {
        for shape in UnitShape::ALL {
            // A small Penrose grid is mostly void places; it is covered by its own tests.
            if shape == UnitShape::Penrose {
                continue;
            }
            let mut maze = Maze::new(shape, 3, 4, OPEN);
            maze.data[0][0] = VOID;
            let canvas = Canvas::new(maze, &ColorScheme::default());
            let mesh = canvas.build_mesh(|(x, y)| Pos2::new(x, y)).mesh;
            let visible: usize = canvas.shapes[1..].iter().map(Vec::len).sum();
            assert_eq!(mesh.vertices.len(), visible, "{shape}");
            assert!(mesh.is_valid(), "{shape}");

            let at = |i: usize| canvas.cell_at(centre(&canvas.polygons[i]));
            assert_eq!(at(5), Some((1, 1)), "{shape}");
            assert_ne!(at(0), Some((0, 0)), "{shape}");

            let light = Light {
                cell: canvas.node(1, 1).unwrap(),
                time: 1.0,
                motion: 1.0,
                accent: Color32::WHITE,
                background: Color32::BLACK,
                finale: None,
                fade: 1.0,
                breath: 1.0,
            };
            let effects = EffectOptions::from_args(&[ArgEffect::Torch, ArgEffect::Ripple], 1.0);
            let mut canvas = canvas;
            let lit = canvas.lit(&effects, light, vec2(200.0, 150.0));
            let lit = canvas.lit_mesh(Pos2::ZERO, &lit);
            assert!(lit.is_valid(), "{shape}");
            assert_eq!(lit.vertices.len(), mesh.vertices.len(), "{shape}");
            assert_ne!(lit.vertices, mesh.vertices, "{shape}");
        }
    }

    /// A canvas of `side`² cells, fitted to a 600-point square, with the light on its middle cell.
    fn lit_square(side: usize) -> Canvas {
        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, side, side, OPEN), &ColorScheme::default());
        canvas.view = Viewport::fit(canvas.size, vec2(600.0, 600.0));
        canvas
    }

    fn light_at(canvas: &Canvas, side: usize) -> Light {
        Light {
            cell: canvas.node(side / 2, side / 2).unwrap(),
            time: 0.7,
            motion: 0.7,
            accent: Color32::WHITE,
            background: Color32::BLACK,
            finale: None,
            fade: 1.0,
            breath: 1.0,
        }
    }

    #[test]
    fn effects_cover_the_same_share_of_the_canvas_at_any_cell_count() {
        let effects = EffectOptions::from_args(&[ArgEffect::Torch], 1.0);
        let shares: Vec<f32> = [20, 60]
            .into_iter()
            .map(|side| {
                let canvas = lit_square(side);
                let lit = canvas.lit(&effects, light_at(&canvas, side), vec2(600.0, 600.0));
                canvas.in_reach(&lit).count() as f32 / (side * side) as f32
            })
            .collect();
        assert!((shares[0] - shares[1]).abs() < 0.08, "share of cells in reach: {shares:?}");
        assert!(shares[1] > 0.1 && shares[1] < 0.4, "{shares:?}");
    }

    #[test]
    fn zooming_keeps_the_effects_size_on_screen() {
        let effects = EffectOptions::from_args(&[ArgEffect::Torch], 1.0);
        let mut canvas = lit_square(30);
        let light = light_at(&canvas, 30);
        let before = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let (screen, cells) = (before.reach() * before.scale, canvas.in_reach(&before).count());
        canvas.view.scale *= 2.0;
        let after = canvas.lit(&effects, light, vec2(600.0, 600.0));
        assert!((after.reach() * after.scale - screen).abs() < 1e-3, "the same size on screen");
        assert!(canvas.in_reach(&after).count() < cells / 2, "fewer, larger cells inside it");
    }

    #[test]
    fn only_cells_in_reach_are_drawn_again() {
        let effects = EffectOptions::from_args(&[ArgEffect::Ripple], 1.0);
        let mut canvas = lit_square(40);
        let plain = canvas.mesh(Pos2::ZERO);
        let lit = canvas.lit(&effects, light_at(&canvas, 40), vec2(600.0, 600.0));
        assert!(lit.bends);
        let reached: std::collections::HashSet<usize> = canvas.in_reach(&lit).collect();
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        let world = canvas.world.as_ref().unwrap();
        for (index, &(start, count)) in world.cells.iter().enumerate() {
            let range = start as usize..(start + count) as usize;
            if !reached.contains(&index) {
                assert_eq!(drawn.vertices[range.clone()], plain.vertices[range], "cell {index} is out of reach");
            }
        }
        assert!(reached.len() < world.cells.len() / 2);
    }

    #[test]
    fn too_many_cells_in_reach_keep_cells_still() {
        let effects = EffectOptions::from_args(&[ArgEffect::Torch, ArgEffect::Ripple], 2.0);
        let canvas = lit_square(400);
        let lit = canvas.lit(&effects, light_at(&canvas, 400), vec2(600.0, 600.0));
        assert!(canvas.in_reach(&lit).count() > MOST_BENT_CELLS);
        assert!(!lit.bends, "only colours change");
    }

    /// A plain 20×20 canvas and the light far from its top-left corner, for the effects along the run.
    fn along_canvas() -> (Canvas, Light) {
        let mut canvas = lit_square(20);
        canvas.mesh(Pos2::ZERO);
        let light = light_at(&canvas, 36);
        (canvas, light)
    }

    /// The cells whose drawing differs between two meshes of the same canvas.
    fn changed(canvas: &Canvas, plain: &Mesh, drawn: &Mesh) -> std::collections::BTreeSet<usize> {
        let world = canvas.world.as_ref().unwrap();
        (0..world.cells.len())
            .filter(|&index| {
                let (start, count) = world.cells[index];
                let range = start as usize..(start + count) as usize;
                drawn.vertices[range.clone()] != plain.vertices[range]
            })
            .collect()
    }

    fn visiting(canvas: &Canvas, cells: &[(usize, usize)]) -> Vec<(Node, Mark)> {
        cells
            .iter()
            .map(|&(row, col)| (canvas.node(row, col).unwrap(), Mark::Visiting(Rank::MAX)))
            .collect()
    }

    #[test]
    fn trail_and_pop_fade_out_after_a_cell_is_reached() {
        let effects = EffectOptions::from_args(&[ArgEffect::Trail, ArgEffect::Pop], 1.0);
        let (mut canvas, light) = along_canvas();
        canvas.set_clock(10.0);
        canvas.apply_recorded(&visiting(&canvas, &[(0, 0)]));
        let plain = canvas.mesh(Pos2::ZERO);
        let soon = Light {
            time: 10.05,
            motion: 10.05,
            ..light
        };
        let lit = canvas.lit(&effects, soon, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        assert!(changed(&canvas, &plain, &drawn).contains(&0), "glowing and growing at first");
        let later = Light {
            time: 12.5,
            motion: 12.5,
            ..light
        };
        let lit = canvas.lit(&effects, later, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        assert!(!changed(&canvas, &plain, &drawn).contains(&0), "full size and its own colour after");
        // A new rank for a cell already visited does not start it again.
        canvas.set_clock(12.0);
        canvas.apply_recorded(&[(canvas.node(0, 0).unwrap(), Mark::Visiting(Rank::MAX - 1))]);
        let lit = canvas.lit(&effects, later, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        let plain = canvas.mesh(Pos2::ZERO);
        assert!(!changed(&canvas, &plain, &drawn).contains(&0));
    }

    #[test]
    fn reveal_and_backtrack_change_only_the_cells_they_name() {
        let (mut canvas, light) = along_canvas();
        canvas.apply(&visiting(&canvas, &[(0, 0), (0, 1)]));
        canvas.apply(&[(canvas.node(0, 2).unwrap(), Mark::Traversed), (canvas.node(0, 3).unwrap(), Mark::Open)]);
        let plain = canvas.mesh(Pos2::ZERO);

        let effects = EffectOptions::from_args(&[ArgEffect::Reveal], 1.0);
        let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        let dimmed = changed(&canvas, &plain, &drawn);
        assert_eq!(dimmed.len(), 400 - 4, "every cell not reached");
        assert!((0..4).all(|index| !dimmed.contains(&index)));

        let effects = EffectOptions::from_args(&[ArgEffect::Backtrack], 1.0);
        let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        assert_eq!(changed(&canvas, &plain, &drawn), [2, 3].into(), "only the cells stepped back past");
    }

    #[test]
    fn a_finished_build_keeps_its_trail_and_the_marks_its_effects_read() {
        let (mut canvas, light) = along_canvas();
        canvas.apply(&visiting(&canvas, &[(0, 0), (0, 1)]));
        canvas.apply(&[(canvas.node(0, 2).unwrap(), Mark::Open)]);
        let reached = canvas.reached.clone();
        canvas.finish_maze(canvas.maze.clone());
        assert_eq!(canvas.reached, reached, "the trail fades in its own time");
        assert!(canvas.is_marked());
        let plain = canvas.mesh(Pos2::ZERO);
        let effects = EffectOptions::from_args(&[ArgEffect::Reveal], 1.0);
        let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        let dimmed = changed(&canvas, &plain, &drawn);
        assert_eq!(dimmed.len(), 400 - 3, "the cells the build showed stay lit");
        let effects = EffectOptions::from_args(&[ArgEffect::Backtrack], 1.0);
        let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        assert_eq!(changed(&canvas, &plain, &drawn), [2].into(), "the cell it stepped back past stays muted");

        canvas.reset_colors();
        assert!(!canvas.is_marked(), "a new run starts clean");
    }

    #[test]
    fn a_finished_build_turns_from_its_last_colours_to_the_maze_over_a_second() {
        let (mut canvas, _) = along_canvas();
        canvas.set_clock(5.0);
        canvas.apply(&visiting(&canvas, &[(0, 0), (0, 1)]));
        let before = canvas.colours();
        canvas.finish_maze(canvas.maze.clone());
        let own = canvas.colours();
        assert_ne!(before[0], own[0]);
        canvas.settle_from(before.clone(), None);
        assert!(canvas.is_settling());
        assert_eq!(canvas.colours()[0], before[0], "it starts where the build left off");
        canvas.set_clock(5.0 + FADE_OUT_SECONDS / 2.0);
        let halfway = canvas.colours()[0];
        assert!(halfway != before[0] && halfway != own[0], "{halfway:?}");
        canvas.set_clock(5.0 + FADE_OUT_SECONDS);
        assert!(!canvas.is_settling());
        assert_eq!(canvas.colours(), own, "and ends on the maze's own colours");
    }

    #[test]
    fn the_beacon_lights_two_rings_of_open_cells_around_the_ends_only() {
        let effects = EffectOptions::from_args(&[ArgEffect::Beacon], 1.0);
        let (mut canvas, light) = along_canvas();
        let (start, goal) = (canvas.node(0, 0).unwrap(), canvas.node(10, 10).unwrap());
        canvas.note_ends(&[(start, Pin::Start), (goal, Pin::Goal)], 0.0);
        let plain = canvas.mesh(Pos2::ZERO);
        let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
        let inner = [1, 20, 190, 209, 211, 230];
        let outer = [2, 21, 40, 170, 189, 191, 208, 212, 229, 231, 250];
        let around: std::collections::BTreeSet<usize> = inner.into_iter().chain(outer).collect();
        assert_eq!(changed(&canvas, &plain, &drawn), around, "never the ends themselves");
        let tint = |index: usize| {
            let world = canvas.world.as_ref().unwrap();
            let start = world.cells[index].0 as usize;
            let (a, b) = (plain.vertices[start].color, drawn.vertices[start].color);
            (a.r().abs_diff(b.r()) as u32) + (a.g().abs_diff(b.g()) as u32) + (a.b().abs_diff(b.b()) as u32)
        };
        assert!(tint(1) > tint(2), "the outer ring is fainter");
    }

    #[test]
    fn flow_floods_a_finished_build_outward_from_the_start() {
        let effects = EffectOptions::from_args(&[ArgEffect::Flow], 1.0);
        let (mut canvas, light) = along_canvas();
        canvas.set_clock(5.0);
        let before = canvas.colours();
        canvas.settle_from(before, canvas.node(0, 0));
        let lit_at = |canvas: &mut Canvas, seconds: f32| {
            canvas.set_clock(seconds);
            let plain = canvas.mesh(Pos2::ZERO);
            let lit = canvas.lit(
                &effects,
                Light {
                    time: seconds,
                    motion: seconds,
                    ..light
                },
                vec2(600.0, 600.0),
            );
            let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
            changed(canvas, &plain, &drawn)
        };
        let early = lit_at(&mut canvas, 5.0 + FADE_OUT_SECONDS * 0.1);
        assert!(early.contains(&0) && !early.contains(&(19 * 20 + 19)), "{early:?}");
        let late = lit_at(&mut canvas, 5.0 + FADE_OUT_SECONDS * 0.9);
        assert!(late.contains(&(19 * 20 + 19)) && !late.contains(&0), "{late:?}");
        assert!(lit_at(&mut canvas, 5.0 + FADE_OUT_SECONDS).is_empty(), "gone with the settle");
    }

    #[test]
    fn frontier_lights_the_open_doors_a_run_left_behind_not_its_edge() {
        let effects = EffectOptions::from_args(&[ArgEffect::Frontier], 1.0);
        let marked = |cells: &[((usize, usize), Mark)]| {
            let (mut canvas, light) = along_canvas();
            let marks: Vec<(Node, Mark)> = cells
                .iter()
                .map(|&((row, col), mark)| (canvas.node(row, col).unwrap(), mark))
                .collect();
            canvas.apply(&marks);
            let plain = canvas.mesh(Pos2::ZERO);
            let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
            let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
            assert!(changed(&canvas, &plain, &drawn).is_empty(), "the cells keep their colour around the doors");
            let doors: std::collections::BTreeSet<usize> = (0..canvas.centres.len())
                .filter(|&index| canvas.run_look(index, &lit).2 > 0.0)
                .collect();
            let added = drawn.vertices.len() - plain.vertices.len();
            assert_eq!(added > 0, !doors.is_empty(), "a door is drawn over each");
            doors
        };
        // Breadth first: a filled block whose edge is still being visited leaves no door open behind it.
        let block: Vec<((usize, usize), Mark)> = (0..3)
            .flat_map(|row| (0..3).map(move |col| (row, col)))
            .map(|(row, col)| {
                let mark = if row == 2 || col == 2 {
                    Mark::Visiting(Rank::MAX)
                } else {
                    Mark::Traversed
                };
                ((row, col), mark)
            })
            .collect();
        assert!(marked(&block).is_empty(), "the visiting edge is not lit");
        // Depth first: a corridor along the top passes side ways it has not taken.
        let mut corridor: Vec<((usize, usize), Mark)> = (0..5).map(|col| ((0, col), Mark::Traversed)).collect();
        corridor.push(((0, 5), Mark::Visiting(Rank::MAX)));
        assert_eq!(marked(&corridor), (0..5).collect(), "every cell passed with a way down left open");
    }

    #[test]
    fn flow_runs_on_the_route_from_the_start_at_the_runs_pace_for_as_long_as_it_shows() {
        let (mut canvas, light) = along_canvas();
        let route: Vec<Node> = (0..20).map(|col| canvas.node(0, col).unwrap()).collect();
        canvas.set_flow(&route);
        let plain = canvas.mesh(Pos2::ZERO);
        let effects = EffectOptions::from_args(&[ArgEffect::Flow], 1.0);
        let lit_now = |canvas: &mut Canvas| {
            let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
            let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
            changed(canvas, &plain, &drawn)
        };
        // At 10 cells a second, 0.25 s brings the band's head 2.5 cells in from the start.
        canvas.advance_flow(0.25, 10.0);
        assert_eq!(lit_now(&mut canvas), [0, 1, 2].into(), "it enters at the start");
        canvas.advance_flow(1.0, 10.0);
        let on = lit_now(&mut canvas);
        assert!(!on.is_empty() && on.iter().all(|&index| (6..13).contains(&index)), "{on:?}");
        // A minute later the band still runs, on the route only.
        let mut lit_any = false;
        for _ in 0..40 {
            canvas.advance_flow(60.0 / 40.0 + 0.01, 10.0);
            let on = lit_now(&mut canvas);
            assert!(on.iter().all(|&index| index < 20), "{on:?}");
            lit_any |= !on.is_empty();
        }
        assert!(lit_any, "no time limit");
        canvas.set_flow(&[]);
        assert!(lit_now(&mut canvas).is_empty(), "no route, no band");
    }

    #[test]
    fn while_paused_the_trail_holds_and_what_moves_finishes() {
        let effects = EffectOptions::from_args(&[ArgEffect::Trail, ArgEffect::Pop, ArgEffect::Ripple], 1.0);
        let (mut canvas, light) = along_canvas();
        canvas.set_clock(1.0);
        canvas.apply(&visiting(&canvas, &[(5, 5)]));
        let index = 5 * 20 + 5;
        let at = |run: f32, motion: f32| Light { time: run, motion, ..light };
        let fresh = canvas.lit(&effects, at(1.05, 1.05), vec2(600.0, 600.0));
        let (tinted, scale, _) = canvas.run_look(index, &fresh);
        assert!(tinted.is_some() && scale < 1.0 && !fresh.pulses.is_empty());
        assert!(canvas.is_moving(&effects, 1.05));
        // Paused for four seconds: the run's clock holds, the motion clock does not.
        let paused = canvas.lit(&effects, at(1.05, 5.05), vec2(600.0, 600.0));
        let (held, scale, _) = canvas.run_look(index, &paused);
        assert_eq!(held, tinted, "the trail holds");
        assert_eq!(scale, 1.0, "the cell has finished growing");
        assert!(paused.pulses.is_empty(), "the ripple has finished");
        assert!(!canvas.is_moving(&effects, 5.05), "nothing left to move");
    }

    #[test]
    fn a_paused_newest_cell_starts_ripples_and_pops_again_slowly() {
        let (mut canvas, _) = along_canvas();
        let cell = canvas.node(5, 5).unwrap();
        let index = 5 * 20 + 5;
        canvas.set_clock(1.0);
        canvas.pulse_at(cell, true, true);
        assert_eq!((canvas.pulses.len(), canvas.born[index]), (1, 1.0));
        canvas.set_clocks(1.0, 1.1);
        canvas.pulse_at(cell, true, true);
        assert_eq!((canvas.pulses.len(), canvas.born[index]), (1, 1.0), "not before the gaps are up");
        canvas.set_clocks(1.0, 2.0);
        canvas.pulse_at(cell, true, true);
        assert_eq!((canvas.pulses.len(), canvas.born[index]), (2, 2.0));
        canvas.set_clocks(1.0, 3.0);
        canvas.pulse_at(cell, false, false);
        assert_eq!((canvas.pulses.len(), canvas.born[index]), (2, 2.0), "only what is switched on");
    }

    #[test]
    fn ripples_start_at_reached_cells_a_few_at_a_time() {
        let (mut canvas, _) = along_canvas();
        canvas.set_clock(1.0);
        canvas.apply(&visiting(&canvas, &[(0, 0), (0, 1), (0, 2)]));
        assert_eq!(canvas.pulses.len(), 1, "one ripple at a time");
        for step in 0..40 {
            canvas.set_clock(2.0 + step as f32 * (PULSE_GAP + 0.001));
            canvas.apply(&visiting(&canvas, &[(1 + step / 20, step % 20)]));
        }
        assert_eq!(canvas.pulses.len(), MOST_PULSES);
        canvas.reset_colors();
        assert!(canvas.pulses.is_empty());
    }

    #[test]
    fn rings_that_meet_push_no_further_than_one() {
        let effects = EffectOptions::from_args(&[ArgEffect::Ripple], 2.0);
        let (canvas, light) = along_canvas();
        let mut lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
        let (cell, from) = (5 * 20 + 5, 5 * 20 + 3);
        let (centre, at) = (canvas.centres[cell], canvas.centres[from]);
        // Old enough for its ring to have come just to the cell.
        let age = (centre.0 - at.0).hypot(centre.1 - at.1) * lit.scale / lit.sizes.speed;
        lit.pulses = vec![Pulse { at, age }; MOST_PULSES];
        let before = canvas.shapes[cell].clone();
        let mut corners = before.clone();
        lit.deform(centre, &mut corners);
        let moved = (corners[0].0 - before[0].0).hypot(corners[0].1 - before[0].1) * lit.scale;
        assert!(moved > 0.0 && moved <= lit.sizes.push + 1e-3, "{moved} of {}", lit.sizes.push);
    }

    #[test]
    fn the_burst_runs_along_the_route_only() {
        let effects = EffectOptions::from_args(&[ArgEffect::Ripple], 1.0);
        let (mut canvas, light) = along_canvas();
        let plain = canvas.mesh(Pos2::ZERO);
        let route: Vec<Node> = (0..20).map(|col| canvas.node(0, col).unwrap()).collect();
        canvas.set_flow(&route);
        let mut lit_any = std::collections::BTreeSet::new();
        for twentieth in 0..20 {
            let lit = canvas.lit(
                &effects,
                Light {
                    time: 10.0 + twentieth as f32 * 0.05,
                    motion: 10.0 + twentieth as f32 * 0.05,
                    finale: Some(Finale::Burst(10.0)),
                    ..light
                },
                vec2(600.0, 600.0),
            );
            let drawn = canvas.lit_mesh(Pos2::ZERO, &lit);
            lit_any.extend(changed(&canvas, &plain, &drawn));
        }
        assert!(!lit_any.is_empty() && lit_any.iter().all(|&index| index < 20), "{lit_any:?}");
    }

    #[test]
    fn the_effects_of_a_run_come_and_go_with_its_fade() {
        let effects =
            EffectOptions::from_args(&[ArgEffect::Torch, ArgEffect::Trail, ArgEffect::Pop, ArgEffect::Reveal], 1.0);
        let (mut canvas, light) = along_canvas();
        canvas.set_clock(10.0);
        canvas.apply_recorded(&visiting(&canvas, &[(9, 9), (9, 10)]));
        let plain = canvas.mesh(Pos2::ZERO);
        let mut drawn = |fade| {
            let lit = canvas.lit(
                &effects,
                Light {
                    time: 10.05,
                    motion: 10.05,
                    fade,
                    ..light
                },
                vec2(600.0, 600.0),
            );
            let mesh = canvas.lit_mesh(Pos2::ZERO, &lit);
            changed(&canvas, &plain, &mesh).len()
        };
        assert_eq!(drawn(0.0), 0, "nothing shows before the run's effects come in");
        let (half, full) = (drawn(0.5), drawn(1.0));
        assert!(half > 0 && full >= half, "{half} {full}");
    }

    #[test]
    fn thin_walls_take_the_light() {
        let mut maze = Maze::new(UnitShape::Square, 20, 20, OPEN);
        (0..20).for_each(|row| maze.data[row][10] = BLOCK);
        let mut canvas = Canvas::new(maze, &ColorScheme::default());
        canvas.view = Viewport::fit(canvas.size, vec2(600.0, 600.0));
        canvas.set_thin(true);
        let (near, far) = (canvas.node(10, 9).unwrap(), canvas.node(0, 0).unwrap());
        let walls = |canvas: &Canvas, effects: &EffectOptions, cell| {
            let light = Light {
                cell,
                time: 1.0,
                motion: 1.0,
                accent: Color32::WHITE,
                background: Color32::BLACK,
                finale: None,
                fade: 1.0,
                breath: 1.0,
            };
            let lit = canvas.lit(effects, light, vec2(600.0, 600.0));
            let mesh = canvas.build_walls(Pos2::ZERO, 0.1, Some(&lit));
            mesh.vertices.iter().map(|vertex| vertex.color).collect::<Vec<_>>()
        };
        let plain: Vec<Color32> = canvas
            .build_walls(Pos2::ZERO, 0.1, None)
            .vertices
            .iter()
            .map(|vertex| vertex.color)
            .collect();
        assert!(!plain.is_empty());
        let torch = walls(&canvas, &EffectOptions::from_args(&[ArgEffect::Torch], 1.0), far);
        let sum = |colour: &Color32| colour.r() as u16 + colour.g() as u16 + colour.b() as u16;
        let dimmed = torch.iter().zip(&plain).filter(|(lit, plain)| sum(lit) < sum(plain)).count();
        assert!(dimmed > plain.len() / 2, "the torch dims walls out of its reach: {dimmed} of {}", plain.len());
        let near = walls(&canvas, &EffectOptions::from_args(&[ArgEffect::Torch], 1.0), near);
        let brighter = near.iter().zip(&torch).filter(|(near, far)| sum(near) > sum(far)).count();
        assert!(brighter > 0, "walls near the light keep more of their colour");
    }

    #[test]
    fn effects_cover_the_same_share_of_the_canvas_on_every_shape() {
        let effects = EffectOptions::from_args(&[ArgEffect::Torch], 1.0);
        for shape in UnitShape::ALL {
            let shares: Vec<f32> = [20, 50]
                .into_iter()
                .map(|side| {
                    let mut canvas = Canvas::new(Maze::new(shape, side, side, OPEN), &ColorScheme::default());
                    canvas.view = Viewport::fit(canvas.size, vec2(600.0, 600.0));
                    canvas.mesh(Pos2::ZERO);
                    let drawn = canvas
                        .world
                        .as_ref()
                        .unwrap()
                        .cells
                        .iter()
                        .filter(|&&(_, count)| count > 0)
                        .count();
                    // The drawn cell nearest the middle of the maze.
                    let middle = (canvas.size.x / 2.0, canvas.size.y / 2.0);
                    let (index, _) = canvas
                        .centres
                        .iter()
                        .enumerate()
                        .filter(|&(index, _)| canvas.world.as_ref().unwrap().cells[index].1 > 0)
                        .map(|(index, c)| (index, (c.0 - middle.0).hypot(c.1 - middle.1)))
                        .fold((0, f32::MAX), |best, next| if next.1 < best.1 { next } else { best });
                    let cell = canvas.node(index / side, index % side).unwrap();
                    let light = Light { cell, ..light_at(&canvas, 0) };
                    let lit = canvas.lit(&effects, light, vec2(600.0, 600.0));
                    // Cells in reach as a share of the canvas: each covers the maze's area on
                    // screen over the cells drawn.
                    let on_screen = canvas.size.x * canvas.size.y * canvas.view.scale.powi(2);
                    canvas.in_reach(&lit).count() as f32 / drawn as f32 * on_screen / (600.0 * 600.0)
                })
                .collect();
            assert!((shares[0] - shares[1]).abs() < 0.1, "{shape:?}: {shares:?}");
        }
    }
}
