use crate::geometry::{factory_for, perimeter_inset};
use crate::maze::{BLOCK, Maze, UnitShape};
use crate::util::IsDivisible;

/// An empty grid ready for generation. Cells whose centre falls inside the perimeter are
/// blocked; the rest stay outside the maze.
///
/// Some shapes need a different grid than requested to cover a `rows` x `cols` area.
pub(crate) fn blank_maze(shape: UnitShape, rows: usize, cols: usize, zoom: f32) -> Maze {
    let (rows, cols) = match shape {
        UnitShape::Triangle | UnitShape::OctagonSquare => ((rows * 2).odd_floor(), cols),
        UnitShape::Herringbone => (rows, cols * 2),
        _ => (rows, cols),
    };
    let factory = factory_for(shape, zoom);
    let (width, height) = factory.wh_for(rows, cols);
    let inset = perimeter_inset(zoom);
    let mut maze = Maze::new_void(shape, rows, cols);
    for (r, row) in maze.data.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            let points = factory.polygon(r, c);
            let x = points.iter().map(|p| p.0).sum::<f32>() / points.len() as f32;
            let y = points.iter().map(|p| p.1).sum::<f32>() / points.len() as f32;
            if x >= inset && x <= width as f32 - inset && y >= inset && y <= height as f32 - inset {
                *cell = BLOCK;
            }
        }
    }
    maze
}
