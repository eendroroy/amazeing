//! The canvas drawn without a window, for the benchmarks.

use super::*;

/// A canvas of a fixed size showing one maze, drawn a frame at a time.
pub struct Frames {
    canvas: Canvas,
    area: Rect,
    width: f32,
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
        Self { canvas, area, width: 0.1 }
    }

    /// Moves the view `by` points and draws a frame; the vertices drawn.
    pub fn pan(&mut self, by: f32) -> usize {
        self.canvas.view.offset += vec2(by, by * 0.5);
        let mesh = self.canvas.mesh(self.area);
        let walls = self.canvas.walls_shape(self.area, self.width, None);
        mesh.vertices.len() + walls.map_or(0, |walls| walls.vertices.len())
    }
}
