use crate::cli::ColorScheme;
use crate::engine::Mark;
use crate::geometry::{BORDER, Point, perimeter_inset};
use crate::gui::hit_grid::HitGrid;
use crate::gui::lighting::{EffectOptions, Light, light_cell};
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
const ENEMY: u32 = 0xe5_39_35;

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
    /// The primary button paints cells instead of panning.
    pub(super) painting: bool,
    pub(super) effects: EffectOptions,
    pub(super) light: Option<Light>,
    /// Drawn over the maze in this order, the last on top.
    pub(super) pins: Vec<(Node, Pin)>,
}

/// Something drawn over a cell no smaller than [`PIN_RADIUS`], so that it shows at any zoom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Pin {
    Start,
    Goal,
    Key,
    Rival,
    Chaser,
    Walker,
}

/// The least radius of a pin on screen, in points.
pub(super) const PIN_RADIUS: f32 = 5.0;
/// A pin's radius as a share of a cell, once cells are big enough to hold it.
const PIN_SHARE: f32 = 0.35;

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
        }
    }

    /// Replaces the maze with another of the same shape and size, keeping the view.
    pub(super) fn set_maze(&mut self, maze: Maze) {
        debug_assert_eq!((maze.rows(), maze.cols()), (self.maze.rows(), self.maze.cols()));
        self.maze = maze;
        self.marks.fill(None);
        self.world = None;
        self.mesh = None;
    }

    pub(super) fn reset_colors(&mut self) {
        self.marks.fill(None);
        self.repaint_all();
    }

    /// Shows only the cells marked true; none shows everything.
    pub(super) fn set_fog(&mut self, visible: Option<Vec<bool>>) {
        let hidden: Vec<bool> = visible.into_iter().flatten().map(|seen| !seen).collect();
        if hidden != self.hidden {
            self.hidden = hidden;
            self.repaint_all();
        }
    }

    pub(super) fn set_scheme(&mut self, scheme: &ColorScheme) {
        self.scheme = scheme.clone();
        self.repaint_all();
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
    }

    /// The colour of a cell, by its index.
    fn fill_of(&self, index: usize) -> Color32 {
        let cols = self.maze.cols();
        let (row, col) = (index / cols, index % cols);
        let cell = self.maze.data[row][col];
        match self.marks[index] {
            _ if self.hidden.get(index) == Some(&true) => color(self.scheme.color_block),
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

    /// Row and column of the cell at a maze position, if it is part of the maze.
    fn cell_at(&self, point: Point) -> Option<(usize, usize)> {
        let index = self.hit_grid.query(point, |i| self.polygons[i].as_slice())?;
        let (row, col) = (index / self.maze.cols(), index % self.maze.cols());
        matches!(self.maze.data[row][col], OPEN | BLOCK).then_some((row, col))
    }

    /// Draws the maze into the remaining space, handling pan, zoom and painting.
    pub(super) fn show(&mut self, ui: &mut egui::Ui, options: &View) -> Pointed {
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
        self.draw_pins(&painter, area.min, &options.pins);

        let hovered = pointer.and_then(|p| self.cell_under(area, p));
        let (painted, stroke_ended) = self.paint_stroke(ui, &response, area, options.painting);
        Pointed {
            hovered,
            clicked: hovered.filter(|_| response.clicked()),
            painted,
            stroke_ended,
        }
    }

    /// Draws the pins at their cells' centres, each outlined in black or white, whichever stands
    /// out from the theme's background, so that it reads on any cell. A pin under fog is left out,
    /// except the walker's.
    fn draw_pins(&self, painter: &egui::Painter, origin: Pos2, pins: &[(Node, Pin)]) {
        let radius = (self.view.scale * PIN_SHARE).max(PIN_RADIUS);
        let edge = contrast(color(self.scheme.color_bg));
        let outline = Stroke::new(1.5, edge);
        for &(node, pin) in pins {
            let hidden = self.hidden.get(node.row * self.maze.cols() + node.col) == Some(&true);
            if hidden && pin != Pin::Walker {
                continue;
            }
            let at = self.to_screen(origin, self.centre_of(node));
            match pin {
                Pin::Start => {
                    painter.circle(at, radius, color(self.scheme.color_source), outline);
                }
                Pin::Goal => {
                    // A target: a ring and a dot, unlike the start's solid disc.
                    let goal = color(self.scheme.color_destination);
                    let width = (radius * 0.4).max(2.0);
                    painter.circle_stroke(at, radius, Stroke::new(width + 3.0, edge));
                    painter.circle_stroke(at, radius, Stroke::new(width, goal));
                    painter.circle(at, radius * 0.35, goal, outline);
                }
                Pin::Key => {
                    let size = radius * 0.9;
                    let corners = [vec2(0.0, -size), vec2(size, 0.0), vec2(0.0, size), vec2(-size, 0.0)];
                    let fill = fill(&self.scheme, OPEN, Some(Mark::Key));
                    painter.add(Shape::convex_polygon(corners.map(|c| at + c).to_vec(), fill, outline));
                }
                Pin::Rival => {
                    let rival = fill(&self.scheme, OPEN, Some(Mark::Rival));
                    painter.circle_stroke(at, radius * 0.8, Stroke::new(radius * 0.4 + 3.0, edge));
                    painter.circle_stroke(at, radius * 0.8, Stroke::new(radius * 0.4, rival));
                }
                Pin::Chaser => {
                    painter.circle(at, radius, color(ENEMY), outline);
                }
                Pin::Walker => {
                    let walker = color(self.scheme.color_visiting_peak);
                    painter.circle(at, radius, walker, Stroke::new(2.0, edge));
                }
            }
        }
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
            corners.clone_from(polygon);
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
            if self.maze.unit_shape == UnitShape::Circular && index >= self.maze.cols() {
                // A ring cell is not convex: join its two arcs piece by piece.
                for i in 0..(count / 2).saturating_sub(1) {
                    let (outer, inner) = (base + i, base + count - 1 - i);
                    mesh.indices.extend([outer, outer + 1, inner - 1, outer, inner - 1, inner]);
                }
            } else {
                for i in 1..count.saturating_sub(1) {
                    mesh.indices.extend([base, base + i, base + i + 1]);
                }
            }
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
        Mark::BestPath => mix(color(scheme.color_path), Color32::WHITE, 0.55),
        Mark::Key => mix(color(scheme.color_destination), Color32::WHITE, 0.55),
        Mark::Enemy => color(ENEMY),
        Mark::Rival => mix(color(scheme.color_source), Color32::WHITE, 0.55),
        Mark::Heat(level) => color(blend(scheme.color_heat_low, scheme.color_heat_high, level)),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::ArgEffect;
    use crate::maze::{UnitShape, VOID};
    use clap::ValueEnum;

    /// Run with `cargo test --release -- --ignored --nocapture race_frame`.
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

    /// The mesh on screen must be the one a fresh build would give.
    fn assert_fresh(canvas: &mut Canvas, origin: Pos2, after: &str) {
        let fresh = canvas.build_mesh(|point| canvas.to_screen(origin, point), None).mesh;
        let shown = canvas.mesh(origin);
        assert_eq!((&shown.vertices, &shown.indices), (&fresh.vertices, &fresh.indices), "after {after}");
    }

    #[test]
    fn a_recoloured_or_moved_mesh_matches_one_built_afresh() {
        let scheme = ColorScheme::default();
        let mut maze = Maze::new(UnitShape::Hexagon, 4, 5, OPEN);
        maze.data[0][0] = VOID;
        let mut canvas = Canvas::new(maze, &scheme);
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
