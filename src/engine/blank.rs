use super::GridError;
use crate::geometry::{factory_for, perimeter_inset};
use crate::maze::ammann_beenker::COLUMN as AMMANN_BEENKER_COLUMN;
use crate::maze::circular::ring_cells;
use crate::maze::penrose::COLUMN;
use crate::maze::{BLOCK, Maze, Node, UnitShape, VOID, Wrap};
use crate::util::IsDivisible;

/// The rows and columns a grid of `shape` lays out to cover a `rows` x `cols` area.
pub(super) fn laid_out(shape: UnitShape, rows: usize, cols: usize) -> (usize, usize) {
    match shape {
        UnitShape::Triangle | UnitShape::OctagonSquare => ((rows * 2).odd_floor(), cols),
        UnitShape::Herringbone => (rows, cols * 2),
        // Columns are narrower than the rows are high.
        UnitShape::Penrose => (rows, (cols as f64 / COLUMN).round() as usize),
        UnitShape::AmmannBeenker => (rows, (cols as f64 / AMMANN_BEENKER_COLUMN).round() as usize),
        // The shorter side is about the width of the circle, in cells.
        UnitShape::Circular => {
            let rings = (rows.min(cols) / 2 + 1).max(2);
            (rings, ring_cells(rings - 1))
        }
        _ => (rows, cols),
    }
}

/// An empty grid ready for generation. Cells whose centre falls inside the perimeter are
/// blocked; the rest stay outside the maze.
///
/// Some shapes need a different grid than requested to cover a `rows` x `cols` area.
pub(crate) fn blank_maze(shape: UnitShape, rows: usize, cols: usize, zoom: f32) -> Maze {
    let (rows, cols) = laid_out(shape, rows, cols);
    laid_blank(shape, rows, cols, zoom)
}

/// As [`blank_maze`], with the rows and columns as laid out.
pub(super) fn laid_blank(shape: UnitShape, rows: usize, cols: usize, zoom: f32) -> Maze {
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

/// An empty grid whose edges join as `wrap` says. A joined grid has no edge to leave out, so
/// every cell is in it; one wrapped top to bottom keeps whole repeats of its shape's rows.
pub(crate) fn wrapped_blank(
    shape: UnitShape,
    rows: usize,
    cols: usize,
    wrap: Wrap,
    zoom: f32,
) -> Result<Maze, GridError> {
    let mut maze = blank_maze(shape, rows, cols, zoom);
    if wrap == Wrap::None {
        return Ok(maze);
    }
    if wrap.rows() {
        let period = Wrap::row_period(shape);
        let keep = maze.rows() / period * period;
        if keep < maze.rows() && Wrap::allows(shape) {
            maze.data.truncate(keep);
        }
    }
    if let Some(refusal) = wrap.refusal(shape, maze.rows(), maze.cols()) {
        return Err(GridError::Wrap(refusal));
    }
    for cell in maze.data.iter_mut().flatten() {
        if *cell == VOID {
            *cell = BLOCK;
        }
    }
    maze.set_wrap(wrap);
    Ok(maze)
}

/// How far `node` lies from the middle row and column, squared.
fn from_middle(maze: &Maze, node: Node) -> usize {
    node.row.abs_diff(maze.rows() / 2).pow(2) + node.col.abs_diff(maze.cols() / 2).pow(2)
}

/// Blank cells whose neighbours are all blank too. Some generators can only start from one.
fn inner_cells(maze: &Maze) -> Vec<Node> {
    let factory = maze.factory();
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
        .and_then(|(r, c)| maze.factory().at(r, c))
}

/// An empty grid of `floors` floors of `rows` by `cols`, stacked top to bottom, each split from
/// the next by a row outside the maze; one floor is [`wrapped_blank`].
pub(crate) fn stacked_blank(
    shape: UnitShape,
    rows: usize,
    cols: usize,
    wrap: Wrap,
    floors: usize,
    zoom: f32,
) -> Result<Maze, GridError> {
    if floors <= 1 {
        return wrapped_blank(shape, rows, cols, wrap, zoom);
    }
    if let Some(refusal) = crate::maze::floors::refusal(shape, wrap, floors) {
        return Err(GridError::Floors(refusal));
    }
    let mut maze = wrapped_blank(shape, crate::maze::floors::stacked_rows(shape, rows, floors), cols, wrap, zoom)?;
    maze.set_floors(floors);
    Ok(maze)
}
