use crate::maze::{BLOCK, Maze, Node, NodeFactory, OPEN};
use rand::prelude::SliceRandom;
use rand::rng;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct Components {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Components {
    fn new(count: usize) -> Self {
        Self {
            parent: (0..count).collect(),
            size: vec![1; count],
        }
    }

    fn root(&mut self, node: usize) -> usize {
        if self.parent[node] != node {
            self.parent[node] = self.root(self.parent[node]);
        }
        self.parent[node]
    }

    fn union(&mut self, a: usize, b: usize) {
        let mut a = self.root(a);
        let mut b = self.root(b);
        if a == b {
            return;
        }
        if self.size[a] < self.size[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        self.size[a] += self.size[b];
    }
}

/// Add up to `limit` independent cycles, preferring cells that add only one.
///
/// Existing connected components are never joined; `protected` cells are not modified.
/// Returns the number of cycles added.
pub fn add_sparse_cycles(maze: &mut Maze, limit: usize, protected: &[Node]) -> usize {
    if limit == 0 {
        return 0;
    }
    add_sparse_cycles_with_rng(maze, limit, protected, &mut rng())
}

fn add_sparse_cycles_with_rng<R: rand::Rng + ?Sized>(
    maze: &mut Maze,
    limit: usize,
    protected: &[Node],
    random: &mut R,
) -> usize {
    let rows = maze.rows();
    let cols = maze.cols();
    let factory = NodeFactory::new(rows, cols);
    let index = |node: Node| node.row * cols + node.col;
    let mut components = Components::new(rows * cols);
    let mut candidates = Vec::new();
    let mut eligible = vec![false; rows * cols];
    for row in 0..rows {
        for col in 0..cols {
            let node = factory.at(row, col).expect("coordinates are within the maze");
            if maze[node] == OPEN {
                for neighbor in node.neighbours_open_iter(maze, &maze.unit_shape) {
                    components.union(index(node), index(neighbor));
                }
            } else if maze[node] == BLOCK && !protected.contains(&node) {
                eligible[index(node)] = true;
                candidates.push(node);
            }
        }
    }
    candidates.shuffle(random);
    let mut queued = eligible.clone();
    let mut pending = BinaryHeap::new();
    for (order, node) in candidates.into_iter().enumerate() {
        let count = node.neighbours_open_iter(maze, &maze.unit_shape).count();
        pending.push(Reverse((count.saturating_sub(1), order, node)));
    }
    let mut added = 0;
    let mut order = rows * cols;
    while let Some(Reverse((priority, _, node))) = pending.pop() {
        queued[index(node)] = false;
        let neighbors: Vec<_> = node.neighbours_open_iter(maze, &maze.unit_shape).collect();
        let increment = neighbors.len().saturating_sub(1);
        if increment != priority {
            pending.push(Reverse((increment, order, node)));
            order += 1;
            queued[index(node)] = true;
            continue;
        }
        if neighbors.len() < 2 || increment > limit - added {
            continue;
        }
        let root = components.root(index(neighbors[0]));
        if neighbors
            .iter()
            .skip(1)
            .any(|&neighbor| components.root(index(neighbor)) != root)
        {
            continue;
        }
        maze[node] = OPEN;
        eligible[index(node)] = false;
        components.union(index(node), index(neighbors[0]));
        added += increment;
        if added == limit {
            return added;
        }
        for neighbor in node.neighbours_block_iter(maze, &maze.unit_shape) {
            let next_index = index(neighbor);
            if eligible[next_index] && !queued[next_index] {
                let count = neighbor.neighbours_open_iter(maze, &maze.unit_shape).count();
                pending.push(Reverse((count.saturating_sub(1), order, neighbor)));
                order += 1;
                queued[next_index] = true;
            }
        }
    }
    added
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{UnitShape, VOID};
    use rand::SeedableRng;

    fn cycle_rank(maze: &Maze) -> usize {
        let mut components = Components::new(maze.rows() * maze.cols());
        let factory = NodeFactory::new(maze.rows(), maze.cols());
        let mut vertices = 0;
        let mut edges = 0;
        for row in 0..maze.rows() {
            for col in 0..maze.cols() {
                let node = factory.at(row, col).unwrap();
                if maze[node] != OPEN {
                    continue;
                }
                vertices += 1;
                for neighbor in node.neighbours_open_iter(maze, &maze.unit_shape) {
                    if node < neighbor {
                        edges += 1;
                        components.union(row * maze.cols() + col, neighbor.row * maze.cols() + neighbor.col);
                    }
                }
            }
        }
        let roots: std::collections::HashSet<_> = (0..maze.rows())
            .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
            .filter(|&(row, col)| maze.data[row][col] == OPEN)
            .map(|(row, col)| components.root(row * maze.cols() + col))
            .collect();
        edges + roots.len() - vertices
    }

    #[test]
    fn topology_neighbors_are_reciprocal() {
        for shape in [
            UnitShape::Triangle,
            UnitShape::Square,
            UnitShape::Rhombus,
            UnitShape::Hexagon,
            UnitShape::HexagonRectangle,
            UnitShape::Octagon,
            UnitShape::OctagonSquare,
        ] {
            let factory = NodeFactory::new(9, 9);
            for row in 0..9 {
                for col in 0..9 {
                    let node = factory.at(row, col).unwrap();
                    for neighbor in node.neighbours_iter(&shape) {
                        assert!(neighbor.neighbours_iter(&shape).any(|n| n == node), "{shape}: {node:?} {neighbor:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn cycles_respect_budget_and_existing_components() {
        for shape in [
            UnitShape::Triangle,
            UnitShape::Square,
            UnitShape::Rhombus,
            UnitShape::Hexagon,
            UnitShape::HexagonRectangle,
            UnitShape::Octagon,
            UnitShape::OctagonSquare,
        ] {
            let mut maze = Maze::new(shape, 15, 15, BLOCK);
            let source = NodeFactory::new(15, 15).at(7, 7).unwrap();
            crate::maze::generator::dfs(&mut maze, &[source], &mut None);
            let before = cycle_rank(&maze);
            let original = maze.data.clone();
            assert_eq!(add_sparse_cycles(&mut maze, 0, &[source]), 0);
            assert_eq!(maze.data, original);
            let added = add_sparse_cycles(&mut maze, 3, &[source]);
            assert!(added <= 3);
            assert_eq!(cycle_rank(&maze), before + added, "{shape}");
            assert_eq!(maze[source], OPEN);
        }
    }

    #[test]
    fn protected_and_void_cells_are_untouched_and_impossible_budget_is_reported() {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
        let f = NodeFactory::new(3, 3);
        let center = f.at(1, 1).unwrap();
        maze[center] = BLOCK;
        maze[f.at(0, 0).unwrap()] = VOID;
        let data = maze.data.clone();
        assert_eq!(add_sparse_cycles(&mut maze, 10, &[center]), 0);
        assert_eq!(maze.data, data);
        assert_eq!(add_sparse_cycles(&mut maze, 1, &[]), 0);
        assert_eq!(maze.data, data);
        assert_eq!(add_sparse_cycles(&mut maze, 3, &[]), 3);
        assert_eq!(maze[center], OPEN);
    }

    #[test]
    fn a_single_bridge_creates_one_cycle() {
        let mut maze = Maze::from(
            UnitShape::Square,
            vec![vec![OPEN, BLOCK, OPEN], vec![OPEN, BLOCK, OPEN], vec![OPEN, OPEN, OPEN]],
        );
        let before = cycle_rank(&maze);
        assert_eq!(add_sparse_cycles(&mut maze, 1, &[]), 1);
        assert_eq!(cycle_rank(&maze), before + 1);
    }

    #[test]
    fn cycle_opens_a_second_valid_route() {
        let mut maze = Maze::from(
            UnitShape::Square,
            vec![vec![OPEN, BLOCK, OPEN], vec![OPEN, BLOCK, OPEN], vec![OPEN, OPEN, OPEN]],
        );
        let factory = NodeFactory::new(3, 3);
        let left = factory.at(0, 0).unwrap();
        let right = factory.at(0, 2).unwrap();
        let shortcut = factory.at(0, 1).unwrap();
        let other_blocked = factory.at(1, 1).unwrap();
        let original = crate::maze::solver::bfs(&maze, left, right, &mut None);
        assert_eq!(add_sparse_cycles(&mut maze, 1, &[other_blocked]), 1);
        let alternate = crate::maze::solver::bfs(&maze, left, right, &mut None);
        assert!(alternate.contains(&shortcut));
        assert!(!original.contains(&shortcut));
        assert!(alternate.len() < original.len());
        assert!(original.windows(2).chain(alternate.windows(2)).all(|pair| {
            pair[0]
                .neighbours_open_iter(&maze, &maze.unit_shape)
                .any(|node| node == pair[1])
        }));
    }

    #[test]
    fn a_cell_between_disconnected_components_is_not_opened() {
        let mut maze = Maze::from(UnitShape::Square, vec![vec![OPEN, BLOCK, OPEN]]);
        let before = maze.data.clone();
        assert_eq!(add_sparse_cycles(&mut maze, 1, &[]), 0);
        assert_eq!(maze.data, before);
    }

    #[test]
    fn multi_cycle_candidate_respects_remaining_budget() {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
        let center = NodeFactory::new(3, 3).at(1, 1).unwrap();
        maze[center] = BLOCK;
        let before = cycle_rank(&maze);
        assert_eq!(add_sparse_cycles(&mut maze, 2, &[]), 0);
        assert_eq!(maze[center], BLOCK);
        assert_eq!(add_sparse_cycles(&mut maze, 3, &[]), 3);
        assert_eq!(cycle_rank(&maze), before + 3);
    }

    #[test]
    fn cycle_rank_increases_exactly_on_every_shape() {
        for shape in [
            UnitShape::Triangle,
            UnitShape::Square,
            UnitShape::Rhombus,
            UnitShape::Hexagon,
            UnitShape::HexagonRectangle,
            UnitShape::Octagon,
            UnitShape::OctagonSquare,
        ] {
            let mut maze = Maze::new(shape, 9, 9, OPEN);
            let center = NodeFactory::new(9, 9).at(4, 4).unwrap();
            maze[center] = BLOCK;
            let increment = center.neighbours_open_iter(&maze, &shape).count() - 1;
            let before = cycle_rank(&maze);
            assert_eq!(add_sparse_cycles(&mut maze, increment, &[]), increment, "{shape}");
            assert_eq!(cycle_rank(&maze), before + increment, "{shape}");
        }
    }

    #[test]
    fn empty_mazes_have_no_candidates() {
        let mut maze = Maze::new(UnitShape::Square, 0, 0, BLOCK);
        assert_eq!(add_sparse_cycles(&mut maze, 4, &[]), 0);
    }

    #[test]
    fn seeded_cycle_selection_is_repeatable() {
        let mut maze = Maze::new(UnitShape::Square, 15, 15, BLOCK);
        let source = NodeFactory::new(15, 15).at(7, 7).unwrap();
        crate::maze::generator::dfs(&mut maze, &[source], &mut None);
        let mut first = maze.clone();
        let mut second = maze;
        let mut rng1 = rand::rngs::StdRng::seed_from_u64(42);
        let mut rng2 = rand::rngs::StdRng::seed_from_u64(42);
        let a = add_sparse_cycles_with_rng(&mut first, 3, &[source], &mut rng1);
        let b = add_sparse_cycles_with_rng(&mut second, 3, &[source], &mut rng2);
        assert_eq!(a, b);
        assert_eq!(first.data, second.data);
    }
}
