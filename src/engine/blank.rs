use crate::geometry::{factory_for, perimeter_inset};
use crate::maze::circular::ring_cells;
use crate::maze::penrose::COLUMN;
use crate::maze::{BLOCK, Maze, Node, NodeFactory, UnitShape};
use crate::util::IsDivisible;

/// An empty grid ready for generation. Cells whose centre falls inside the perimeter are
/// blocked; the rest stay outside the maze.
///
/// Some shapes need a different grid than requested to cover a `rows` x `cols` area.
pub(crate) fn blank_maze(shape: UnitShape, rows: usize, cols: usize, zoom: f32) -> Maze {
    let (rows, cols) = match shape {
        UnitShape::Triangle | UnitShape::OctagonSquare => ((rows * 2).odd_floor(), cols),
        UnitShape::Herringbone => (rows, cols * 2),
        // Columns are narrower than the rows are high.
        UnitShape::Penrose => (rows, (cols as f64 / COLUMN).round() as usize),
        // The shorter side is about the width of the circle, in cells.
        UnitShape::Circular => {
            let rings = (rows.min(cols) / 2 + 1).max(2);
            (rings, ring_cells(rings - 1))
        }
        _ => (rows, cols),
    };
    let factory = factory_for(shape, zoom);
    let (width, height) = factory.wh_for(rows, cols);
    let inset = perimeter_inset(zoom);
    let mut maze = Maze::new_void(shape, rows, cols);
    for (r, row) in maze.data.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            let points = factory.polygon_in(r, c, rows, cols);
            let x = points.iter().map(|p| p.0).sum::<f32>() / points.len() as f32;
            let y = points.iter().map(|p| p.1).sum::<f32>() / points.len() as f32;
            if x >= inset && x <= width as f32 - inset && y >= inset && y <= height as f32 - inset {
                *cell = BLOCK;
            }
        }
    }
    maze
}

/// How far `node` lies from the middle row and column, squared.
pub(crate) fn from_middle(maze: &Maze, node: Node) -> usize {
    node.row.abs_diff(maze.rows() / 2).pow(2) + node.col.abs_diff(maze.cols() / 2).pow(2)
}

/// Blank cells whose neighbours are all blank too. Some generators can only start from one.
pub(crate) fn inner_cells(maze: &Maze) -> Vec<Node> {
    let factory = NodeFactory::new(maze.rows(), maze.cols());
    (0..maze.rows() * maze.cols())
        .filter_map(|index| factory.at(index / maze.cols(), index % maze.cols()))
        .filter(|&node| {
            maze[node] == BLOCK
                && node.neighbours_block_iter(maze, &maze.unit_shape).count() == maze.unit_shape.sides(node)
        })
        .collect()
}

/// Where a generation starts unless told otherwise: the inner cell nearest the middle, or else
/// the blank cell nearest it.
pub(crate) fn start_cell(maze: &Maze) -> Option<Node> {
    let inner = inner_cells(maze);
    inner
        .into_iter()
        .min_by_key(|&node| from_middle(maze, node))
        .or_else(|| middle_cell(maze))
}

/// The blank cell closest to the middle of the grid.
pub(crate) fn middle_cell(maze: &Maze) -> Option<Node> {
    let (row, col) = match maze.unit_shape {
        UnitShape::Circular => (0, 0),
        _ => (maze.rows() / 2, maze.cols() / 2),
    };
    (0..maze.rows())
        .flat_map(|r| (0..maze.cols()).map(move |c| (r, c)))
        .filter(|&(r, c)| maze.data[r][c] == BLOCK)
        .min_by_key(|&(r, c)| r.abs_diff(row).pow(2) + c.abs_diff(col).pow(2))
        .and_then(|(r, c)| NodeFactory::new(maze.rows(), maze.cols()).at(r, c))
}
