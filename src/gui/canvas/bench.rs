//! The canvas drawn without a window, for the benchmarks.

use super::*;
use crate::gui::lighting::{Along, Effects};
use crate::maze::weave::Axis;
use crate::maze::{Random, Wrap, generator};

/// How many cells [`Frames::recolour`] marks.
const RECOLOURED: usize = 1000;

/// A canvas of a fixed size showing one maze, drawn a frame at a time.
pub struct Frames {
    canvas: Canvas,
    area: Rect,
    width: f32,
    /// Seconds the lit frames have run.
    clock: f32,
    /// The marks [`Self::recolour`] puts on, turn by turn.
    marks: [Vec<(Node, Mark)>; 2],
    ctx: egui::Context,
}

impl Frames {
    /// `maze` on a `width` × `height` canvas, at `zoom` times the fitted scale, with walls thin or not.
    pub fn new(maze: Maze, width: f32, height: f32, zoom: f32, thin: bool) -> Self {
        let mut canvas = Canvas::new(maze, &ColorScheme::default());
        let area = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
        canvas.view = Viewport::fit(canvas.size, area.size());
        let fitted = canvas.view.scale;
        canvas.view.zoom_at(zoom, area.size() * 0.5, fitted);
        canvas.set_thin(thin);
        let cells = canvas.marks.len();
        let every = (cells / RECOLOURED).max(1);
        let cols = canvas.maze.cols();
        let marks = [Mark::Traversed, Mark::Path].map(|mark| {
            let spots = (0..cells).step_by(every).take(RECOLOURED);
            spots
                .filter_map(|cell| Some((canvas.node(cell / cols, cell % cols)?, mark)))
                .collect()
        });
        Self {
            canvas,
            area,
            width: 0.1,
            clock: 0.0,
            marks,
            ctx: egui::Context::default(),
        }
    }

    /// A fitted `side` × `side` torus, walls as blocks.
    pub fn torus(side: usize, width: f32, height: f32) -> Self {
        let mut maze = Maze::new(UnitShape::Square, side, side, BLOCK);
        maze.set_wrap(Wrap::Both);
        let start = maze.factory().at(side / 2, side / 2).expect("the middle is on the grid");
        generator::dfs(&mut maze, &mut Random::new(7), &[start]).run();
        Self::new(maze, width, height, 1.0, false)
    }

    /// A fitted flat `side` × `side` maze of passages crossing at every fourth cell, each crossing a bridge over a
    /// tunnel, walls as blocks. Weaving a maze this large takes minutes.
    pub fn woven(side: usize, width: f32, height: f32) -> Self {
        let mut maze = Maze::new(UnitShape::Square, side, side, BLOCK);
        let factory = maze.factory();
        for node in (0..side * side).filter_map(|cell| factory.at(cell / side, cell % side)) {
            let (across, down) = (node.row % 4 == 2, node.col % 4 == 2);
            if across || down {
                maze[node] = OPEN;
            }
            if across && down {
                maze.set_crossing(node, Some(Axis::Down));
            }
        }
        Self::new(maze, width, height, 1.0, false)
    }

    /// Moves the view `by` points and draws a frame; the vertices drawn.
    pub fn pan(&mut self, by: f32) -> usize {
        self.canvas.view.offset += vec2(by, by * 0.5);
        self.draw()
    }

    /// Draws a frame with every effect on, a sixtieth of a second after the last; the vertices drawn.
    pub fn lit(&mut self) -> usize {
        self.clock += 1.0 / 60.0;
        self.canvas.set_clocks(self.clock, self.clock);
        let along = Along {
            trail: true,
            transitions: false,
            pop: true,
            reveal: true,
            flow: true,
            frontier: true,
            backtrack: true,
            beacon: true,
        };
        let effects = Effects {
            torch: true,
            ripple: true,
            along,
            calm: false,
        }
        .options(1.0);
        let light = Light {
            cell: self.marks[0][RECOLOURED / 2].0,
            time: self.clock,
            motion: self.clock,
            accent: Color32::WHITE,
            trail: None,
            background: Color32::BLACK,
            finale: None,
            fade: 1.0,
            breath: 1.0,
        };
        let width = self.width;
        self.canvas.refresh_effects(&effects);
        self.canvas.with_cache(self.area, |scene, cache| {
            let lit = scene.lit(&effects, light, cache.world());
            let mesh = scene.lit_mesh(cache, &lit);
            let walls = scene.walls(cache, width, Some(&lit));
            mesh.vertices.len() + walls.map_or(0, |walls| walls.vertices.len())
        })
    }

    /// Moves the view `by` points and draws the bridges, stairs and stubs over the maze; the shapes drawn.
    pub fn overlays(&mut self, by: f32) -> usize {
        self.canvas.view.offset += vec2(by, by * 0.5);
        let (canvas, area) = (&mut self.canvas, self.area);
        let output = self.ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.painter().with_clip_rect(area);
            canvas.with_cache(area, |scene, cache| {
                scene.draw_bridges(cache, &painter);
                scene.draw_stairs(cache, &painter);
                scene.draw_seam_stubs(cache, &painter);
            });
        });
        output.shapes.len()
    }

    /// Marks a thousand cells, as Traversed and Path by turns, and draws a frame; the vertices drawn.
    pub fn recolour(&mut self) -> usize {
        self.canvas.apply(&self.marks[0]);
        self.marks.swap(0, 1);
        self.draw()
    }

    fn draw(&mut self) -> usize {
        let width = self.width;
        self.canvas.with_cache(self.area, |scene, cache| {
            let mesh = scene.mesh(cache);
            let walls = scene.walls(cache, width, None);
            mesh.vertices.len() + walls.map_or(0, |walls| walls.vertices.len())
        })
    }
}
