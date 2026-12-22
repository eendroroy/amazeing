use crate::maze::ammann_beenker::AmmannBeenker;
use crate::maze::penrose::Penrose;
use crate::maze::voronoi::Voronoi;
use crate::maze::wrap::{Wrap, along};
use crate::maze::{BLOCK, Maze, OPEN, UnitShape, circular};
use crate::util::IsDivisible;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use std::ops::{Add, Sub};

#[derive(Debug, Copy, Clone)]
pub struct NodeFactory {
    pub rows: usize,
    pub cols: usize,
    /// Which edges join; the nodes made here step across them.
    pub wrap: Wrap,
}

impl NodeFactory {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self { rows, cols, wrap: Wrap::None }
    }

    /// Nodes of a grid whose edges join as `wrap` says.
    pub fn wrapped(rows: usize, cols: usize, wrap: Wrap) -> Self {
        Self { rows, cols, wrap }
    }

    pub fn at(&self, row: usize, col: usize) -> Option<Node> {
        if row >= self.rows || col >= self.cols {
            None
        } else {
            Some(Node {
                row,
                col,
                rows: self.rows,
                cols: self.cols,
                wrap: self.wrap,
            })
        }
    }
}

/// A cell of a grid. Two nodes are the same cell when their place and grid size match; whether
/// the grid wraps only decides where their steps lead.
#[derive(Default, Debug, Copy, Clone)]
pub struct Node {
    pub row: usize,
    pub col: usize,
    rows: usize,
    cols: usize,
    wrap: Wrap,
}

impl Node {
    fn key(&self) -> (usize, usize, usize, usize) {
        (self.row, self.col, self.rows, self.cols)
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Node {}

impl Hash for Node {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}

impl Add<(usize, usize)> for Node {
    type Output = Option<Self>;

    fn add(self, (dr, dc): (usize, usize)) -> Self::Output {
        self.offset(dr as isize, dc as isize)
    }
}

impl Sub<(usize, usize)> for Node {
    type Output = Option<Self>;

    fn sub(self, (dr, dc): (usize, usize)) -> Self::Output {
        self.offset(-(dr as isize), -(dc as isize))
    }
}

/// Herringbone bricks: `[row % 4][col % 2]`.
const HERRINGBONE_OFFSETS: [[&[(isize, isize)]; 2]; 4] = [
    [
        &[(-1, -2), (-3, 1), (-2, 1), (1, 0), (0, 1), (-1, -1)],
        &[(-1, -2), (0, -1), (1, -1), (1, 0), (3, -3), (2, -3)],
    ],
    [
        &[(-1, 0), (-3, 1), (-2, 1), (1, 0), (0, 1), (-1, 1)],
        &[(-1, 0), (0, -1), (1, -1), (1, 0), (3, -1), (2, -3)],
    ],
    [
        &[(-1, 0), (-3, 1), (-2, 3), (1, 0), (0, 1), (-1, 1)],
        &[(-1, 0), (0, -1), (1, -1), (1, 0), (3, -1), (2, -1)],
    ],
    [
        &[(-1, 0), (-3, 3), (-2, 3), (1, 2), (0, 1), (-1, 1)],
        &[(-1, 0), (0, -1), (1, 1), (1, 2), (3, -1), (2, -1)],
    ],
];

/// The most neighbours any cell has, on any shape.
pub const MOST_NEIGHBOURS: usize = 12;

impl Node {
    #[inline]
    fn left(self, steps: usize) -> Option<Self> {
        self - (0, steps)
    }
    #[inline]
    fn right(self, steps: usize) -> Option<Self> {
        self + (0, steps)
    }
    #[inline]
    fn up(self, steps: usize) -> Option<Self> {
        self - (steps, 0)
    }
    #[inline]
    fn down(self, steps: usize) -> Option<Self> {
        self + (steps, 0)
    }
    #[inline]
    fn left_up(self, steps: usize) -> Option<Self> {
        self - (steps, steps)
    }
    #[inline]
    fn right_down(self, steps: usize) -> Option<Self> {
        self + (steps, steps)
    }

    #[inline]
    fn left_down(self, steps: usize) -> Option<Self> {
        (self + (steps, 0))? - (0, steps)
    }

    #[inline]
    fn right_up(self, steps: usize) -> Option<Self> {
        (self - (steps, 0))? + (0, steps)
    }

    fn offset(self, dr: isize, dc: isize) -> Option<Self> {
        let row = along(self.row, dr, self.rows, self.wrap.rows())?;
        let col = along(self.col, dc, self.cols, self.wrap.columns())?;
        Some(Self { row, col, ..self })
    }

    /// Which edges of its grid join.
    pub fn wrap(&self) -> Wrap {
        self.wrap
    }

    fn lookup(self, offsets: &[(isize, isize)]) -> [Option<Node>; 8] {
        let mut out = [None; 8];
        for (slot, &(dr, dc)) in out.iter_mut().zip(offsets) {
            *slot = self.offset(dr, dc);
        }
        out
    }

    pub fn neighbours_iter(self, unit_shape: &UnitShape) -> impl Iterator<Item = Node> + 'static {
        let mut all = [None; MOST_NEIGHBOURS];
        if let Some(tiling) = unit_shape.tiling() {
            for (slot, &(dr, dc)) in all.iter_mut().zip(tiling.neighbours(self.row, self.col)) {
                *slot = self.offset(dr, dc);
            }
        } else if let UnitShape::Voronoi(seed) = *unit_shape {
            let layout = Voronoi::of(self.rows, self.cols, seed);
            for (slot, &next) in all.iter_mut().zip(layout.neighbours(self.row * self.cols + self.col)) {
                *slot = Some(Self {
                    row: next / self.cols,
                    col: next % self.cols,
                    ..self
                });
            }
        } else if *unit_shape == UnitShape::AmmannBeenker {
            let layout = AmmannBeenker::of(self.rows, self.cols);
            for (slot, &next) in all.iter_mut().zip(layout.neighbours(self.row * self.cols + self.col)) {
                *slot = Some(Self {
                    row: next / self.cols,
                    col: next % self.cols,
                    ..self
                });
            }
        } else if *unit_shape == UnitShape::Penrose {
            let layout = Penrose::of(self.rows, self.cols);
            for (slot, &next) in all.iter_mut().zip(layout.neighbours(self.row * self.cols + self.col)) {
                *slot = Some(Self {
                    row: next / self.cols,
                    col: next % self.cols,
                    ..self
                });
            }
        } else if *unit_shape == UnitShape::Circular {
            let around = circular::neighbours(self.row, self.col, self.rows);
            for (slot, (row, col)) in all.iter_mut().zip(around) {
                *slot = (col < self.cols).then_some(Self { row, col, ..self });
            }
        } else {
            all[..8].copy_from_slice(&self.regular_neighbours(*unit_shape));
        }
        all.into_iter().flatten()
    }

    fn regular_neighbours(self, unit_shape: UnitShape) -> [Option<Node>; 8] {
        let opts: [Option<Node>; 8] = match &unit_shape {
            UnitShape::Triangle => match self.row % 4 {
                0 => [self.down(1), self.left_down(1), self.up(1), None, None, None, None, None],
                1 => [self.right_up(1), self.down(1), self.up(1), None, None, None, None, None],
                2 => [self.right_down(1), self.down(1), self.up(1), None, None, None, None, None],
                3 => [self.up(1), self.down(1), self.left_up(1), None, None, None, None, None],
                _ => unreachable!(),
            },
            UnitShape::Square => [self.right(1), self.down(1), self.left(1), self.up(1), None, None, None, None],
            UnitShape::Rhombus => {
                if self.row.is_even() {
                    [self.down(1), self.left_down(1), self.left_up(1), self.up(1), None, None, None, None]
                } else {
                    [self.right_down(1), self.down(1), self.up(1), self.right_up(1), None, None, None, None]
                }
            }
            UnitShape::Hexagon | UnitShape::Brick => {
                if self.row.is_even() {
                    [
                        self.right(1),
                        self.down(1),
                        self.left_down(1),
                        self.left(1),
                        self.left_up(1),
                        self.up(1),
                        None,
                        None,
                    ]
                } else {
                    [
                        self.right(1),
                        self.right_down(1),
                        self.down(1),
                        self.left(1),
                        self.up(1),
                        self.right_up(1),
                        None,
                        None,
                    ]
                }
            }
            UnitShape::Herringbone => self.lookup(HERRINGBONE_OFFSETS[self.row % 4][self.col % 2]),
            _ => unreachable!("tilings are looked up from their description"),
        };
        opts
    }

    pub fn neighbours(self, unit_shape: &UnitShape) -> Vec<Node> {
        self.neighbours_iter(unit_shape).collect()
    }

    pub fn neighbours_open_iter<'a>(self, maze: &'a Maze, unit_shape: &UnitShape) -> impl Iterator<Item = Node> + 'a {
        // Tunnels lead under bridges to the cell beyond.
        self.neighbours_iter(unit_shape)
            .filter_map(move |next| maze.step_through(self, next))
            // Stairs lead to the same place on the next floor.
            .chain(maze.stair_from(self))
            .filter(move |node| maze[*node] == OPEN)
    }

    pub fn neighbours_block_iter<'a>(self, maze: &'a Maze, unit_shape: &UnitShape) -> impl Iterator<Item = Node> + 'a {
        // A wall by a bridge stays, whichever cells are opened.
        self.neighbours_iter(unit_shape)
            .filter(move |node| maze[*node] == BLOCK && !maze.walled_off(self, *node))
    }

    pub fn neighbours_open(self, maze: &Maze, unit_shape: &UnitShape) -> Vec<Node> {
        self.neighbours_open_iter(maze, unit_shape).collect()
    }

    pub fn neighbours_block(self, maze: &Maze, unit_shape: &UnitShape) -> Vec<Node> {
        self.neighbours_block_iter(maze, unit_shape).collect()
    }
}

pub trait DNodeWeighted: Ord {
    fn new(node: Node, cost: u32, heu_cost: u32) -> Self;
    fn node(&self) -> Node;
    fn cost(&self) -> u32;
    fn heu_cost(&self) -> u32;
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DNodeWeightedForward {
    pub(super) node: Node,
    pub(super) cost: u32,
    pub(super) heu_cost: u32,
}

impl PartialOrd for DNodeWeightedForward {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DNodeWeightedForward {
    fn cmp(&self, other: &Self) -> Ordering {
        other.heu_cost.cmp(&self.heu_cost)
    }
}

impl DNodeWeighted for DNodeWeightedForward {
    fn new(node: Node, cost: u32, heu_cost: u32) -> Self {
        Self { node, cost, heu_cost }
    }
    fn node(&self) -> Node {
        self.node
    }
    fn cost(&self) -> u32 {
        self.cost
    }
    fn heu_cost(&self) -> u32 {
        self.heu_cost
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct DNodeWeightedBackward {
    pub(super) node: Node,
    pub(super) cost: u32,
    pub(super) heu_cost: u32,
}

impl PartialOrd for DNodeWeightedBackward {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for DNodeWeightedBackward {
    fn cmp(&self, other: &Self) -> Ordering {
        other.heu_cost.cmp(&self.heu_cost).reverse()
    }
}

impl DNodeWeighted for DNodeWeightedBackward {
    fn new(node: Node, cost: u32, heu_cost: u32) -> Self {
        Self { node, cost, heu_cost }
    }
    fn node(&self) -> Node {
        self.node
    }
    fn cost(&self) -> u32 {
        self.cost
    }
    fn heu_cost(&self) -> u32 {
        self.heu_cost
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum WeightDirection {
    Forward,
    Backward,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, Maze, UnitShape};
    use std::collections::BinaryHeap;

    #[test]
    fn node_factory_bounds_are_enforced() {
        let f = NodeFactory::new(2, 3);
        assert!(f.at(1, 2).is_some());
        assert!(f.at(2, 0).is_none());
        assert!(f.at(0, 3).is_none());
    }

    #[test]
    fn node_add_and_sub_respect_grid_bounds() {
        let f = NodeFactory::new(3, 3);
        let n = f.at(1, 1).unwrap();
        assert_eq!((n + (1, 1)).unwrap(), f.at(2, 2).unwrap());
        assert!((n + (2, 0)).is_none());
        assert_eq!((n - (1, 1)).unwrap(), f.at(0, 0).unwrap());
        assert!((n - (2, 0)).is_none());
    }

    #[test]
    fn neighbours_cover_shape_specific_rules() {
        let f = NodeFactory::new(5, 5);
        let center_even = f.at(2, 2).unwrap();
        let center_odd = f.at(3, 2).unwrap();

        assert_eq!(center_even.neighbours(&UnitShape::Square).len(), 4);
        assert_eq!(center_even.neighbours(&UnitShape::Rhombus).len(), 4);
        assert_eq!(center_odd.neighbours(&UnitShape::Rhombus).len(), 4);
        assert_eq!(center_even.neighbours(&UnitShape::Hexagon).len(), 6);
        assert_eq!(center_odd.neighbours(&UnitShape::Hexagon).len(), 6);
        assert_eq!(center_even.neighbours(&UnitShape::OctagonSquare).len(), 8);
        assert_eq!(center_odd.neighbours(&UnitShape::OctagonSquare).len(), 4);

        assert_eq!(
            center_even.neighbours(&UnitShape::Rhombus),
            vec![f.at(3, 2).unwrap(), f.at(3, 1).unwrap(), f.at(1, 1).unwrap(), f.at(1, 2).unwrap()]
        );
        assert_eq!(
            center_odd.neighbours(&UnitShape::Rhombus),
            vec![f.at(4, 3).unwrap(), f.at(4, 2).unwrap(), f.at(2, 2).unwrap(), f.at(2, 3).unwrap()]
        );
    }

    #[test]
    fn neighbour_iterators_match_allocating_helpers() {
        let factory = NodeFactory::new(5, 5);
        for shape in UnitShape::ALL {
            for row in 0..5 {
                for col in 0..5 {
                    let node = factory.at(row, col).unwrap();
                    assert_eq!(node.neighbours_iter(&shape).collect::<Vec<_>>(), node.neighbours(&shape));
                }
            }
        }
    }

    #[test]
    fn neighbours_open_and_block_filter_cells() {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, BLOCK);
        let f = NodeFactory::new(3, 3);
        let c = f.at(1, 1).unwrap();
        maze[f.at(1, 2).unwrap()] = OPEN;
        maze[f.at(0, 1).unwrap()] = OPEN;

        let open = c.neighbours_open(&maze, &UnitShape::Square);
        let block = c.neighbours_block(&maze, &UnitShape::Square);

        assert_eq!(open.len(), 2);
        assert_eq!(block.len(), 2);
    }

    #[test]
    fn weighted_node_ordering_works_for_heap() {
        let f = NodeFactory::new(2, 2);
        let a = f.at(0, 0).unwrap();
        let b = f.at(0, 1).unwrap();

        let mut forward = BinaryHeap::new();
        forward.push(DNodeWeightedForward::new(a, 0, 1));
        forward.push(DNodeWeightedForward::new(b, 0, 5));
        assert_eq!(forward.pop().unwrap().heu_cost(), 1);

        let mut backward = BinaryHeap::new();
        backward.push(DNodeWeightedBackward::new(a, 0, 1));
        backward.push(DNodeWeightedBackward::new(b, 0, 5));
        assert_eq!(backward.pop().unwrap().heu_cost(), 5);
    }
}
