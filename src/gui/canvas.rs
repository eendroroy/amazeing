use crate::cli::{self, ColorScheme, apart};
use crate::engine::{Mark, Share};
use crate::geometry::walls::{self, Segment};
use crate::geometry::{BORDER, Point, perimeter_inset};
use crate::gui::hit_grid::{HitGrid, distance_to};
use crate::gui::lighting::{EffectOptions, Light, deform, light_cell};
use crate::gui::viewport::Viewport;
use crate::maze::{BLOCK, Maze, Node, NodeFactory, OPEN, Rank, Terrain, Topology, UnitShape};
use crate::svg::{blend, open_color};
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

/// Red in every theme, so that a chaser is never mistaken.
pub(super) const ENEMY: u32 = 0xe5_39_35;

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
}

/// How the canvas should treat this frame.
pub(super) struct View {
    pub(super) perimeter: bool,
    /// Passages drawn grown until they meet, and walls as lines.
    pub(super) thin_walls: bool,
    /// How thick thin walls are, in maze units.
    pub(super) wall_width: f32,
    /// The primary button paints cells instead of panning.
    pub(super) painting: bool,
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
    Key,
    Rival,
    Chaser,
    Walker,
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
    /// What is highlighted on every cell, row by row.
    marks: Vec<Option<Mark>>,
    /// Cells hidden by fog, row by row; empty when everything is shown.
    hidden: Vec<bool>,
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
        Self {
            maze,
            marks,
            hidden: vec![],
            stroke: None,
            scheme: scheme.clone(),
            size: vec2(width as f32, height as f32),
            polygons,
            hit_grid,
            view: Viewport { scale: 1.0, offset: Vec2::ZERO },
            follow_fit: true,
            world: None,
            mesh: None,
            thin: None,
            walls_mesh: None,
            ends: vec![],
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

    fn is_hidden(&self, index: usize) -> bool {
        self.hidden.get(index) == Some(&true)
    }

    /// Finds the walls again around `cells` and their neighbours. A cell under fog has none,
    /// and none is drawn toward it, so that fog gives nothing away.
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
        let covers = |cell: usize| drawn(cell) && (self.is_hidden(cell) || self.passage(cell));
        let mut moved = false;
        for cell in changed {
            let walls = if drawn(cell) && self.passage(cell) && !self.is_hidden(cell) {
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

    pub(super) fn reset_colors(&mut self) {
        self.marks.fill(None);
        self.repaint_all();
        self.refresh_walls(0..self.polygons.len());
    }

    /// Shows only the cells marked true; none shows everything.
    pub(super) fn set_fog(&mut self, visible: Option<Vec<bool>>) {
        let hidden: Vec<bool> = visible.into_iter().flatten().map(|seen| !seen).collect();
        if hidden != self.hidden {
            let changed: Vec<usize> = (0..self.polygons.len())
                .filter(|&i| hidden.get(i).copied().unwrap_or(false) != self.is_hidden(i))
                .collect();
            self.hidden = hidden;
            self.repaint_all();
            self.refresh_walls(changed);
        }
    }

    pub(super) fn set_scheme(&mut self, scheme: &ColorScheme) {
        self.scheme = scheme.clone();
        self.repaint_all();
        self.walls_mesh = None;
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
        } else {
            changes.iter().for_each(|&(index, _, new)| self.marks[index] = new);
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
            self.marks[node.row * cols + node.col] = Some(mark);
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
        let cols = self.maze.cols();
        let (row, col) = (index / cols, index % cols);
        let cell = self.maze.data[row][col];
        match self.marks[index] {
            _ if self.is_hidden(index) => color(self.scheme.color_block),
            // Thin walls leave everything but the passages to the background.
            _ if self.thin.is_some() && !self.passage(index) => color(self.scheme.color_bg),
            // Unmarked open ground shows its terrain.
            None | Some(Mark::Open) if cell == OPEN => color(open_color(&self.scheme, self.maze.terrain(row, col))),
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
        centre(&self.polygons[node.row * self.maze.cols() + node.col])
    }

    pub(super) fn node(&self, row: usize, col: usize) -> Option<Node> {
        NodeFactory::new(self.maze.rows(), self.maze.cols()).at(row, col)
    }

    pub(super) fn fit(&mut self) {
        self.follow_fit = true;
    }

    pub(super) fn scale(&self) -> f32 {
        self.view.scale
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
        let corners = self.thin.as_ref().map_or(&self.polygons[index], |thin| &thin.outlines[index]);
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
        let fitted = Viewport::fit(self.size, area.size());
        if self.follow_fit {
            self.view = fitted;
        }

        let pans = if options.painting {
            response.dragged_by(PointerButton::Secondary) || response.dragged_by(PointerButton::Middle)
        } else {
            response.dragged()
        };
        if pans {
            self.view.offset += response.drag_delta();
            self.follow_fit = false;
        }
        let pointer = response.hover_pos();
        if let Some(pointer) = pointer {
            let factor = ui.input(|i| i.zoom_delta() * (i.smooth_scroll_delta().y * SCROLL_ZOOM).exp());
            if factor != 1.0 {
                self.view.zoom_at(factor, pointer - area.min, fitted.scale);
                self.follow_fit = false;
            }
        }

        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, color(self.scheme.color_bg));
        painter.add(Shape::Mesh(match options.light {
            Some(light) => Arc::new(
                self.build_mesh(|point| self.to_screen(area.min, point), Some((&options.effects, light)))
                    .mesh,
            ),
            None => self.mesh(area.min),
        }));
        if let Some(walls) = self.walls_shape(area.min, options) {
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
        let (painted, stroke_ended) = self.paint_stroke(ui, &response, area, options.painting);
        Pointed {
            hovered,
            clicked: hovered.filter(|_| response.clicked()),
            painted,
            stroke_ended,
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
    }

    /// Draws the pins at their cells' centres, outlined in black or white, whichever stands out
    /// from the theme's background, so that they read on any cell. A pin under fog is left out,
    /// except the walker's.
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
            if self.is_hidden(index) && pin != Pin::Walker {
                continue;
            }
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
            Pin::Key => fill(&self.scheme, OPEN, Some(Mark::Key)),
            Pin::Rival => fill(&self.scheme, OPEN, Some(Mark::Rival)),
            Pin::Chaser => color(ENEMY),
            Pin::Walker => color(self.scheme.color_visiting_peak),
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
            Pin::Start | Pin::Chaser => {
                painter.circle(at, radius, paint, outline);
            }
            Pin::Goal => {
                // A target: a ring and a dot, unlike the start's solid disc.
                band((radius * 0.4).max(2.0));
                painter.circle(at, radius * 0.35, paint, outline);
            }
            Pin::Key => {
                let size = radius * 0.9;
                let corners = [vec2(0.0, -size), vec2(size, 0.0), vec2(0.0, size), vec2(-size, 0.0)];
                painter.add(Shape::convex_polygon(corners.map(|c| at + c).to_vec(), paint, outline));
            }
            Pin::Rival => band(radius * 0.4),
            Pin::Walker => {
                painter.circle(at, radius, paint, Stroke::new(2.0, edge));
            }
        }
    }

    /// Fills a cell too small for its pin in a lighter shade of the pin's colour, inside a border
    /// that shifts between that colour and `edge` every [`SHIFT_PERIOD`] seconds. The border lies
    /// on the cell's sides and reaches no further than the gap around the cell.
    fn draw_highlight(&self, painter: &egui::Painter, origin: Pos2, index: usize, pin: Pin, edge: Color32, time: f64) {
        let paint = self.pin_color(pin);
        let corners = self.thin.as_ref().map_or(&self.polygons[index], |thin| &thin.outlines[index]);
        let points: Vec<Pos2> = corners.iter().map(|&corner| self.to_screen(origin, corner)).collect();
        let mut mesh = Mesh::default();
        let light = shade(paint, &self.scheme);
        mesh.vertices.extend(points.iter().map(|&pos| epaint::Vertex {
            pos,
            uv: epaint::WHITE_UV,
            color: light,
        }));
        triangulate(self.is_ring_cell(index), 0, points.len() as u32, &mut mesh.indices);
        painter.add(Shape::mesh(mesh));
        let phase = (time / SHIFT_PERIOD * std::f64::consts::TAU).sin() * 0.5 + 0.5;
        let border = mix(paint, edge, phase as f32);
        let width = if pin == Pin::Walker { 2.0 } else { 1.5 };
        painter.add(Shape::closed_line(points, Stroke::new(width, border)));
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
    fn build_mesh(&self, place: impl Fn(Point) -> Pos2, light: Option<(&EffectOptions, Light)>) -> Painted {
        let focus = light.map(|(_, light)| centre(&self.polygons[light.cell.row * self.maze.cols() + light.cell.col]));
        let mut mesh = Mesh::default();
        let mut cells = vec![(0, 0); self.polygons.len()];
        let mut corners = vec![];
        for (index, (cell, polygon)) in self.maze.data.iter().flatten().zip(&self.polygons).enumerate() {
            if !matches!(*cell, OPEN | BLOCK) {
                continue;
            }
            let mut fill = self.fill_of(index);
            corners.clone_from(self.thin.as_ref().map_or(polygon, |thin| &thin.outlines[index]));
            if let (Some((effects, light)), Some(focus)) = (light, focus) {
                let position = (index / self.maze.cols(), index % self.maze.cols());
                fill = light_cell(effects, light, focus, position, fill, &mut corners);
            }
            let base = mesh.vertices.len() as u32;
            mesh.vertices.extend(corners.iter().map(|&point| epaint::Vertex {
                pos: place(point),
                uv: epaint::WHITE_UV,
                color: fill,
            }));
            let count = corners.len() as u32;
            cells[index] = (base, count);
            triangulate(self.is_ring_cell(index), base, count, &mut mesh.indices);
        }
        Painted { mesh, cells }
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
            None => self.build_mesh(|(x, y)| Pos2::new(x, y), None),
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
    fn walls_shape(&mut self, origin: Pos2, options: &View) -> Option<Arc<Mesh>> {
        self.thin.as_ref()?;
        let width = options.wall_width;
        if let Some(light) = options.light {
            return Some(Arc::new(self.build_walls(origin, width, Some((&options.effects, light)))));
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

    /// A bar `width` maze units thick along every thin wall, and at least a point thick, moved as
    /// the light moves its cell.
    fn build_walls(&self, origin: Pos2, width: f32, light: Option<(&EffectOptions, Light)>) -> Mesh {
        let mut mesh = Mesh::default();
        let Some(thin) = &self.thin else { return mesh };
        let cols = self.maze.cols();
        let focus = light.map(|(_, light)| self.centre_of(light.cell));
        let width = (width * self.view.scale).max(1.0);
        let fill = color(self.scheme.color_block);
        for (index, segments) in thin.walls.iter().enumerate() {
            for &(a, b) in segments {
                let mut ends = [a, b];
                if let (Some((effects, light)), Some(focus)) = (light, focus) {
                    deform(effects, light, focus, (index / cols, index % cols), &mut ends);
                }
                bar(&mut mesh, self.to_screen(origin, ends[0]), self.to_screen(origin, ends[1]), width, fill);
            }
        }
        mesh
    }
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
        Mark::Key => shade(color(scheme.color_destination), scheme),
        Mark::Enemy => color(ENEMY),
        Mark::Rival => shade(color(scheme.color_source), scheme),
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
fn triangulate(ring: bool, base: u32, count: u32, indices: &mut Vec<u32>) {
    if ring {
        for i in 0..(count / 2).saturating_sub(1) {
            let (outer, inner) = (base + i, base + count - 1 - i);
            indices.extend([outer, outer + 1, inner - 1, outer, inner - 1, inner]);
        }
    } else {
        for i in 1..count.saturating_sub(1) {
            indices.extend([base, base + i, base + i + 1]);
        }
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
    use crate::maze::{UnitShape, VOID};
    use clap::ValueEnum;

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
    fn shaded_marks_stand_apart_from_passages_walls_and_their_own_colour_in_every_theme() {
        let hex = |c: Color32| u32::from_be_bytes([0, c.r(), c.g(), c.b()]);
        for name in crate::gui::themes::names() {
            let scheme = crate::gui::themes::bundled(name).unwrap();
            for (mark, base) in [
                (Mark::BestPath, scheme.color_path),
                (Mark::Key, scheme.color_destination),
                (Mark::Rival, scheme.color_source),
            ] {
                let shade = hex(fill(&scheme, OPEN, Some(mark)));
                assert!(cli::contrast(shade, scheme.color_open) >= 2.0, "{name} {mark:?} on passages");
                assert!(cli::contrast(shade, scheme.color_block) >= 2.0, "{name} {mark:?} by walls");
                assert!(apart(shade, base) >= 0.08, "{name} {mark:?} against its own colour");
            }
        }
        // Dark schemes keep their lighter shades; light ones darken a colour that is lighter than walls.
        let twilight = crate::gui::themes::bundled("twilight-aurora").unwrap();
        let parchment = crate::gui::themes::bundled("parchment").unwrap();
        let key = |scheme: &ColorScheme| hex(fill(scheme, OPEN, Some(Mark::Key)));
        assert!(cli::contrast(key(&twilight), 0xffffff) < cli::contrast(twilight.color_destination, 0xffffff));
        assert!(cli::contrast(key(&parchment), 0xffffff) > cli::contrast(parchment.color_destination, 0xffffff));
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
        let fresh = canvas.build_mesh(|point| canvas.to_screen(origin, point), None).mesh;
        let shown = canvas.mesh(origin);
        assert_eq!((&shown.vertices, &shown.indices), (&fresh.vertices, &fresh.indices), "after {after}");
        let Some(kept) = canvas.thin.as_ref().map(|thin| thin.walls.clone()) else {
            return;
        };
        let shown = canvas.walls_shape(origin, &view()).unwrap();
        canvas.refresh_walls(0..canvas.polygons.len());
        assert_eq!(kept, canvas.thin.as_ref().unwrap().walls, "walls after {after}");
        let fresh = canvas.walls_shape(origin, &view()).unwrap();
        assert_eq!((&shown.vertices, &shown.indices), (&fresh.vertices, &fresh.indices), "wall bars after {after}");
    }

    fn view() -> View {
        View {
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
        canvas.set_fog(Some((0..20).map(|i| i % 3 != 0).collect()));
        assert_fresh(&mut canvas, origin, "fog");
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
            let painted = canvas.build_mesh(|(x, y)| Pos2::new(x, y), None);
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
    fn thin_walls_follow_carved_cells_and_hide_under_fog() {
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
        canvas.set_fog(Some(vec![true, true, false]));
        // Fog shows no wall toward a hidden cell, and none around it.
        assert_eq!(edge(&canvas), (2, 0));
        canvas.set_cell((0, 2), BLOCK);
        assert_eq!(edge(&canvas), (2, 0));
        canvas.set_fog(None);
        assert_eq!(edge(&canvas), (3, 0));

        // A new thickness draws the bars again, that thick.
        let thick = View { wall_width: 7.0, ..view() };
        let before = canvas.walls_shape(Pos2::ZERO, &view()).unwrap();
        let after = canvas.walls_shape(Pos2::ZERO, &thick).unwrap();
        assert!(!Arc::ptr_eq(&before, &after));
        let across = |mesh: &Mesh| mesh.vertices[0].pos.distance(mesh.vertices[3].pos);
        assert!((across(&before) - walls::WALL_WIDTH).abs() < 0.01 && (across(&after) - 7.0).abs() < 0.01);

        // A solver's marks change no wall, so the bars on screen are kept.
        let bars = canvas.walls_shape(Pos2::ZERO, &view()).unwrap();
        canvas.apply(&[(canvas.node(0, 0).unwrap(), Mark::Path)]);
        assert!(Arc::ptr_eq(&bars, &canvas.walls_shape(Pos2::ZERO, &view()).unwrap()));
        canvas.set_cell((0, 1), BLOCK);
        assert!(!Arc::ptr_eq(&bars, &canvas.walls_shape(Pos2::ZERO, &view()).unwrap()));
    }

    #[test]
    fn open_terrain_has_its_own_colour_until_marked() {
        let scheme = ColorScheme::default();
        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 2, OPEN), &scheme);
        canvas.set_terrain((0, 1), Terrain::Mud);
        assert_eq!(canvas.fills(), [color(scheme.color_open), color(scheme.color_mud)]);
        canvas.apply(&[(canvas.node(0, 1).unwrap(), Mark::Path)]);
        assert_eq!(canvas.fills()[1], color(scheme.color_path));
    }

    #[test]
    fn fog_hides_cells_until_lifted() {
        let scheme = ColorScheme::default();
        let mut canvas = Canvas::new(Maze::new(UnitShape::Square, 1, 2, OPEN), &scheme);
        canvas.set_fog(Some(vec![true, false]));
        assert_eq!(canvas.fills(), [color(scheme.color_open), color(scheme.color_block)]);
        canvas.set_fog(None);
        assert_eq!(canvas.fills(), [color(scheme.color_open); 2]);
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
            let mesh = canvas.build_mesh(|(x, y)| Pos2::new(x, y), None).mesh;
            let visible: usize = canvas.polygons[1..].iter().map(Vec::len).sum();
            assert_eq!(mesh.vertices.len(), visible, "{shape}");
            assert!(mesh.is_valid(), "{shape}");

            let at = |i: usize| canvas.cell_at(centre(&canvas.polygons[i]));
            assert_eq!(at(5), Some((1, 1)), "{shape}");
            assert_ne!(at(0), Some((0, 0)), "{shape}");

            let light = Light {
                cell: canvas.node(1, 1).unwrap(),
                time: 1.0,
                glow: Color32::WHITE,
            };
            let effects = EffectOptions::from_args(ArgEffect::value_variants());
            let lit = canvas.build_mesh(|(x, y)| Pos2::new(x, y), Some((&effects, light))).mesh;
            assert!(lit.is_valid(), "{shape}");
            assert_eq!(lit.vertices.len(), mesh.vertices.len(), "{shape}");
            assert_ne!(lit.vertices, mesh.vertices, "{shape}");
        }
    }
}
