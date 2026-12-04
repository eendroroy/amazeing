use crate::maze::node::Node;
use crate::maze::{Grid, MazeData, OPEN, Terrain, UnitShape, VOID};
use std::collections::BTreeMap;
use std::ops::{Index, IndexMut};

#[derive(Default, Debug, Clone)]
pub struct Maze {
    pub unit_shape: UnitShape,
    pub data: MazeData,
    /// Cells that cost more than usual to cross, by row and column.
    terrain: BTreeMap<(usize, usize), Terrain>,
    /// Named settings of the topology, kept with the maze in its file.
    pub settings: BTreeMap<String, String>,
}

impl Maze {
    /// The grid the cells lie on.
    pub fn grid(&self) -> Grid {
        Grid {
            shape: self.unit_shape,
            rows: self.rows(),
            cols: self.cols(),
        }
    }
}

impl Maze {
    pub fn new(unit_shape: UnitShape, rows: usize, cols: usize, default: i8) -> Self {
        Self {
            unit_shape,
            data: vec![vec![default; cols]; rows],
            terrain: BTreeMap::new(),
            settings: BTreeMap::new(),
        }
    }
    pub fn new_void(unit_shape: UnitShape, rows: usize, cols: usize) -> Self {
        Maze::new(unit_shape, rows, cols, VOID)
    }

    pub fn from(unit_shape: UnitShape, data: MazeData) -> Self {
        Self {
            unit_shape,
            data,
            terrain: BTreeMap::new(),
            settings: BTreeMap::new(),
        }
    }

    /// The terrain of a cell; plain unless it is open and was given another.
    pub fn terrain(&self, row: usize, col: usize) -> Terrain {
        let open = self.data[row][col] == OPEN;
        self.terrain.get(&(row, col)).copied().filter(|_| open).unwrap_or_default()
    }

    /// Gives an open cell a terrain. Other cells are left plain.
    pub fn set_terrain(&mut self, row: usize, col: usize, terrain: Terrain) {
        if terrain == Terrain::Plain || self.data[row][col] != OPEN {
            self.terrain.remove(&(row, col));
        } else {
            self.terrain.insert((row, col), terrain);
        }
    }

    pub fn has_terrain(&self) -> bool {
        self.terrain.keys().any(|&(row, col)| self.data[row][col] == OPEN)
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
