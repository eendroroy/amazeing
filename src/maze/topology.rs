//! What a maze is laid out on: its cells, which of them touch and where each is drawn.
//!
//! A cell is known by its number. Every shape offered today is a grid, whose cells are numbered
//! row by row.

use crate::geometry::{Point, cell_layout};
use crate::maze::{NodeFactory, UnitShape, Wrap};

pub trait Topology {
    fn cells(&self) -> usize;

    /// The cells touching `cell`, in the order the shape lists them.
    fn neighbours(&self, cell: usize) -> Vec<usize>;

    /// Width and height of the drawing at `zoom`, and the corners of every cell.
    fn layout(&self, zoom: f32) -> ((u32, u32), Vec<Vec<Point>>);

    /// The corners of one cell at `zoom`.
    fn polygon(&self, cell: usize, zoom: f32) -> Vec<Point> {
        self.layout(zoom).1.swap_remove(cell)
    }
}

/// A grid of `rows` by `cols` cells of one shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    pub shape: UnitShape,
    pub rows: usize,
    pub cols: usize,
    pub wrap: Wrap,
}

impl Topology for Grid {
    fn cells(&self) -> usize {
        self.rows * self.cols
    }

    fn neighbours(&self, cell: usize) -> Vec<usize> {
        let factory = NodeFactory::wrapped(self.rows, self.cols, self.wrap);
        factory
            .at(cell / self.cols, cell % self.cols)
            .into_iter()
            .flat_map(|node| node.neighbours_iter(&self.shape))
            .map(|node| node.row * self.cols + node.col)
            .collect()
    }

    fn layout(&self, zoom: f32) -> ((u32, u32), Vec<Vec<Point>>) {
        cell_layout(self.shape, self.rows, self.cols, zoom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_is_a_topology_with_mutual_neighbours() {
        for shape in UnitShape::ALL {
            let grid = Grid {
                shape,
                rows: 12,
                cols: 12,
                wrap: Wrap::None,
            };
            let (_, polygons) = grid.layout(1.0);
            assert_eq!(polygons.len(), grid.cells(), "{shape}");
            assert_eq!(grid.polygon(13, 1.0), polygons[13], "{shape}");
            for cell in 0..grid.cells() {
                for next in grid.neighbours(cell) {
                    assert!(next < grid.cells() && grid.neighbours(next).contains(&cell), "{shape} {cell} {next}");
                }
            }
        }
    }
}
