use crate::maze::node::Node;
use crate::maze::{Grid, MazeData, NodeFactory, OPEN, Terrain, UnitShape, VOID, Wrap};
use std::collections::BTreeMap;
use std::ops::{Index, IndexMut};

#[derive(Default, Debug, Clone)]
pub struct Maze {
    pub unit_shape: UnitShape,
    pub data: MazeData,
    /// What each cell costs to cross, row by row; empty until a cell is given a terrain.
    terrain: Vec<Terrain>,
    /// Named settings of the topology, kept with the maze in its file.
    pub settings: BTreeMap<String, String>,
    /// Bridges, by (row, column), and the way the tunnel under each runs.
    crossings: BTreeMap<(usize, usize), crate::maze::weave::Axis>,
    /// Stairs, by the (row, column) of their lower end; the upper end is one floor further down.
    stairs: std::collections::BTreeSet<(usize, usize)>,
    /// Where its file asks to start and end; only micromouse maps do.
    pub(crate) ends: Option<Ends>,
    /// The text of the micromouse map it was read from, as the file has it. It stays as it was when cells change.
    pub(crate) map: Option<std::sync::Arc<str>>,
}

/// The cells a micromouse starts from and may end in, as (row, column).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ends {
    pub(crate) start: (usize, usize),
    /// The nearest to the start first.
    pub(crate) goals: Vec<(usize, usize)>,
}

impl Maze {
    /// The grid the cells lie on.
    pub fn grid(&self) -> Grid {
        Grid {
            shape: self.unit_shape,
            rows: self.rows(),
            cols: self.cols(),
            wrap: self.wrap(),
        }
    }

    /// Which edges join, from the `wrap` setting; a flat grid without it, or with a value no
    /// longer valid for its shape and size.
    pub fn wrap(&self) -> Wrap {
        let wrap = self
            .settings
            .get(WRAP_KEY)
            .and_then(|value| value.parse().ok())
            .unwrap_or_default();
        match Wrap::refusal(wrap, self.unit_shape, self.rows(), self.cols()) {
            None => wrap,
            Some(_) => Wrap::None,
        }
    }

    /// Joins the edges as `wrap` says; a flat grid keeps no setting.
    pub fn set_wrap(&mut self, wrap: Wrap) {
        if wrap == Wrap::None {
            self.settings.remove(WRAP_KEY);
        } else {
            self.settings.insert(WRAP_KEY.to_owned(), wrap.to_string());
        }
    }

    pub(super) fn crossings_map(&self) -> &BTreeMap<(usize, usize), crate::maze::weave::Axis> {
        &self.crossings
    }

    pub(super) fn crossings_mut(&mut self) -> &mut BTreeMap<(usize, usize), crate::maze::weave::Axis> {
        &mut self.crossings
    }

    pub(super) fn stairs_set(&self) -> &std::collections::BTreeSet<(usize, usize)> {
        &self.stairs
    }

    pub(super) fn stairs_mut(&mut self) -> &mut std::collections::BTreeSet<(usize, usize)> {
        &mut self.stairs
    }

    /// `node` as this maze makes it, so its steps cross the maze's joined edges.
    pub fn own(&self, node: Node) -> Node {
        self.factory().at(node.row, node.col).unwrap_or(node)
    }

    /// Makes the nodes of this maze, which step across its joined edges.
    pub fn factory(&self) -> NodeFactory {
        NodeFactory::wrapped(self.rows(), self.cols(), self.wrap())
    }
}

/// The setting in a maze file that names its joined edges.
pub const WRAP_KEY: &str = "wrap";

impl Maze {
    pub fn new(unit_shape: UnitShape, rows: usize, cols: usize, default: i8) -> Self {
        Self {
            unit_shape,
            data: vec![vec![default; cols]; rows],
            terrain: Vec::new(),
            settings: BTreeMap::new(),
            crossings: BTreeMap::new(),
            stairs: Default::default(),
            ends: None,
            map: None,
        }
    }
    pub fn new_void(unit_shape: UnitShape, rows: usize, cols: usize) -> Self {
        Maze::new(unit_shape, rows, cols, VOID)
    }

    pub fn from(unit_shape: UnitShape, data: MazeData) -> Self {
        Self {
            unit_shape,
            data,
            terrain: Vec::new(),
            settings: BTreeMap::new(),
            crossings: BTreeMap::new(),
            stairs: Default::default(),
            ends: None,
            map: None,
        }
    }

    /// The terrain of a cell; plain unless it is open and was given another.
    pub fn terrain(&self, row: usize, col: usize) -> Terrain {
        if self.data[row][col] != OPEN {
            return Terrain::Plain;
        }
        self.terrain.get(row * self.cols() + col).copied().unwrap_or_default()
    }

    /// Gives an open cell a terrain. Other cells are left plain.
    pub fn set_terrain(&mut self, row: usize, col: usize, terrain: Terrain) {
        let index = row * self.cols() + col;
        if terrain == Terrain::Plain || self.data[row][col] != OPEN {
            if let Some(kept) = self.terrain.get_mut(index) {
                *kept = Terrain::Plain;
            }
        } else {
            if self.terrain.is_empty() {
                self.terrain = vec![Terrain::Plain; self.rows() * self.cols()];
            }
            self.terrain[index] = terrain;
        }
    }

    pub fn has_terrain(&self) -> bool {
        let cells = self.data.iter().flatten();
        self.terrain
            .iter()
            .zip(cells)
            .any(|(&terrain, &cell)| terrain != Terrain::Plain && cell == OPEN)
    }

    /// What entering `node` costs.
    pub fn cost(&self, node: Node) -> u32 {
        if self.terrain.is_empty() {
            1
        } else {
            self.terrain(node.row, node.col).cost()
        }
    }

    pub fn rows(&self) -> usize {
        self.data.len()
    }

    pub fn cols(&self) -> usize {
        self.data.first().map_or(0, Vec::len)
    }
}

impl Index<Node> for Maze {
    type Output = i8;

    fn index(&self, index: Node) -> &Self::Output {
        &self.data[index.row][index.col]
    }
}

impl IndexMut<Node> for Maze {
    fn index_mut(&mut self, index: Node) -> &mut Self::Output {
        &mut self.data[index.row][index.col]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{NodeFactory, OPEN, UnitShape, VOID};

    #[test]
    fn maze_new_and_new_void_have_expected_dimensions() {
        let m = Maze::new(UnitShape::Square, 2, 3, OPEN);
        assert_eq!(m.rows(), 2);
        assert_eq!(m.cols(), 3);

        let v = Maze::new_void(UnitShape::Hexagon, 3, 2);
        assert_eq!(v.rows(), 3);
        assert_eq!(v.cols(), 2);
        assert_eq!(v.data[0][0], VOID);
    }

    #[test]
    fn maze_index_and_mut_index_work() {
        let mut m = Maze::new(UnitShape::Square, 2, 2, VOID);
        let n = NodeFactory::new(2, 2).at(1, 1).unwrap();
        m[n] = OPEN;
        assert_eq!(m[n], OPEN);
    }

    #[test]
    fn terrain_belongs_to_open_cells_only() {
        let mut maze = Maze::new(UnitShape::Square, 1, 2, OPEN);
        maze.data[0][1] = VOID;
        let node = NodeFactory::new(1, 2).at(0, 0).unwrap();
        assert!(!maze.has_terrain() && maze.cost(node) == 1);
        maze.set_terrain(0, 1, Terrain::Mud);
        assert!(!maze.has_terrain());
        maze.set_terrain(0, 0, Terrain::Water);
        assert!(maze.has_terrain() && maze.cost(node) == 10);
        maze.data[0][0] = VOID;
        assert!(!maze.has_terrain() && maze.cost(node) == 1);
        maze.data[0][0] = OPEN;
        maze.set_terrain(0, 0, Terrain::Plain);
        assert!(!maze.has_terrain());
    }

    #[test]
    fn maze_from_uses_provided_data() {
        let m = Maze::from(UnitShape::Square, vec![vec![1, 0], vec![0, 1]]);
        assert_eq!(m.rows(), 2);
        assert_eq!(m.cols(), 2);
    }
}
