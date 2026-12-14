use crate::maze::helper::validate;
use crate::maze::{Maze, Node};
use std::collections::VecDeque;

/// Simple paths found by [`all_simple_paths`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllPaths {
    /// Paths sorted by length (shortest first); each runs from source to destination.
    pub paths: Vec<Vec<Node>>,
    /// `true` when enumeration stopped at the requested limit, so more paths may exist.
    pub truncated: bool,
}

/// Upper bound on cells visited (search plus pruning) before enumeration stops early.
const WORK_BUDGET: usize = 3_000_000;

/// Enumerates simple (cell-disjoint-within-a-path) routes from `source` to `destination`.
///
/// Cells that cannot reach the destination are pruned up front, so dead-end branches are
/// never explored. The number of simple paths can grow exponentially with the number of
/// cycles, hence the `max_paths` cap. A work budget also bounds the search time; when it runs
/// out the result is marked `truncated`. A limit of 0 yields no paths.
pub fn all_simple_paths(maze: &Maze, source: Node, destination: Node, max_paths: usize) -> AllPaths {
    validate(maze, source, destination);

    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;

    let mut reaches = vec![false; maze.rows() * cols];
    let mut queue = VecDeque::from([destination]);
    reaches[index(destination)] = true;
    while let Some(node) = queue.pop_front() {
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if !reaches[index(next)] {
                reaches[index(next)] = true;
                queue.push_back(next);
            }
        }
    }

    let mut result = AllPaths {
        paths: vec![],
        truncated: false,
    };
    if max_paths == 0 || !reaches[index(source)] {
        return result;
    }
    if source == destination {
        result.paths.push(vec![source]);
        return result;
    }

    let mut on_path = vec![false; reaches.len()];
    let mut path = vec![source];
    on_path[index(source)] = true;
    let mut frames = vec![neighbours(maze, source, &reaches, cols)];
    let mut stamp = vec![0u32; reaches.len()];
    let mut epoch = 0u32;
    let mut work = 0usize;

    while let Some(frame) = frames.last_mut() {
        work += 1;
        if work > WORK_BUDGET {
            result.truncated = true;
            break;
        }
        match frame.pop() {
            None => {
                frames.pop();
                if let Some(node) = path.pop() {
                    on_path[index(node)] = false;
                }
            }
            Some(next) if on_path[index(next)] => {}
            Some(next) if next == destination => {
                if result.paths.len() == max_paths {
                    result.truncated = true;
                    break;
                }
                let mut found = path.clone();
                found.push(next);
                result.paths.push(found);
            }
            Some(next) => {
                // Skip branches that earlier choices have cut off from the destination.
                epoch += 1;
                if !reachable_avoiding(maze, next, destination, &on_path, &mut stamp, epoch, &mut work) {
                    continue;
                }
                on_path[index(next)] = true;
                path.push(next);
                frames.push(neighbours(maze, next, &reaches, cols));
            }
        }
    }

    result.paths.sort_by_key(|p| p.len());
    result
}

fn reachable_avoiding(
    maze: &Maze,
    from: Node,
    destination: Node,
    blocked: &[bool],
    stamp: &mut [u32],
    epoch: u32,
    work: &mut usize,
) -> bool {
    let cols = maze.cols();
    let mut stack = vec![from];
    stamp[from.row * cols + from.col] = epoch;
    while let Some(node) = stack.pop() {
        if node == destination {
            return true;
        }
        for n in node.neighbours_open_iter(maze, &maze.unit_shape) {
            let i = n.row * cols + n.col;
            *work += 1;
            if stamp[i] != epoch && !blocked[i] {
                stamp[i] = epoch;
                stack.push(n);
            }
        }
    }
    false
}

fn neighbours(maze: &Maze, node: Node, reaches: &[bool], cols: usize) -> Vec<Node> {
    node.neighbours_open_iter(maze, &maze.unit_shape)
        .filter(|n| reaches[n.row * cols + n.col])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};

    fn ring() -> (Maze, NodeFactory) {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
        maze[NodeFactory::new(3, 3).at(1, 1).unwrap()] = BLOCK;
        (maze, NodeFactory::new(3, 3))
    }

    fn assert_valid(maze: &Maze, paths: &AllPaths, source: Node, destination: Node) {
        for path in &paths.paths {
            assert_eq!(path.first(), Some(&source));
            assert_eq!(path.last(), Some(&destination));
            let mut seen = std::collections::HashSet::new();
            assert!(path.iter().all(|n| seen.insert(*n)), "repeated cell");
            assert!(
                path.windows(2)
                    .all(|pair| { pair[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == pair[1]) })
            );
        }
        assert!(paths.paths.windows(2).all(|pair| pair[0].len() <= pair[1].len()));
    }

    #[test]
    fn ring_has_two_routes_between_opposite_corners() {
        let (maze, f) = ring();
        let (s, d) = (f.at(0, 0).unwrap(), f.at(2, 2).unwrap());
        let found = all_simple_paths(&maze, s, d, 100);
        assert_eq!(found.paths.len(), 2);
        assert!(!found.truncated);
        assert_valid(&maze, &found, s, d);
    }

    #[test]
    fn tree_maze_has_exactly_one_path() {
        for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle, UnitShape::Octagon] {
            let mut maze = Maze::new(shape, 11, 11, BLOCK);
            let f = NodeFactory::new(11, 11);
            let s = f.at(5, 5).unwrap();
            crate::maze::generator::dfs(&mut maze, &mut crate::maze::Random::new(1), &[s], &mut None);
            let d = (0..11)
                .flat_map(|r| (0..11).map(move |c| (r, c)))
                .filter_map(|(r, c)| f.at(r, c))
                .find(|n| maze[*n] == OPEN && *n != s)
                .unwrap();
            let found = all_simple_paths(&maze, s, d, 100);
            assert_eq!(found.paths.len(), 1, "{shape}");
            assert_valid(&maze, &found, s, d);
        }
    }

    #[test]
    fn added_cycle_yields_more_paths_and_shortest_matches_bfs() {
        let mut maze = Maze::new(UnitShape::Square, 15, 15, BLOCK);
        let f = NodeFactory::new(15, 15);
        let s = f.at(7, 7).unwrap();
        crate::maze::generator::dfs(&mut maze, &mut crate::maze::Random::new(1), &[s], &mut None);
        assert_eq!(
            crate::maze::cycles::add_sparse_cycles(&mut maze, &mut crate::maze::Random::new(1), 4, &[s], None),
            4
        );
        let opens: Vec<Node> = (0..15)
            .flat_map(|r| (0..15).map(move |c| (r, c)))
            .filter_map(|(r, c)| f.at(r, c))
            .filter(|n| maze[*n] == OPEN)
            .collect();
        let mut best = 0;
        for d in opens.iter().step_by(7).copied().filter(|d| *d != s) {
            let found = all_simple_paths(&maze, s, d, 1000);
            assert_valid(&maze, &found, s, d);
            let bfs = crate::maze::solver::bfs(&maze, s, d, &mut None);
            assert_eq!(found.paths[0].len(), bfs.len());
            best = best.max(found.paths.len());
        }
        assert!(best >= 2);
    }

    #[test]
    fn cap_truncates() {
        let (maze, f) = ring();
        let (s, d) = (f.at(0, 0).unwrap(), f.at(2, 2).unwrap());
        let found = all_simple_paths(&maze, s, d, 1);
        assert_eq!(found.paths.len(), 1);
        assert!(found.truncated);
        assert!(all_simple_paths(&maze, s, d, 0).paths.is_empty());
        let exact = all_simple_paths(&maze, s, d, 2);
        assert!(!exact.truncated);
    }

    #[test]
    fn same_endpoint_and_unreachable() {
        let (mut maze, f) = ring();
        let s = f.at(0, 0).unwrap();
        assert_eq!(all_simple_paths(&maze, s, s, 5).paths, vec![vec![s]]);
        maze[f.at(0, 1).unwrap()] = BLOCK;
        maze[f.at(1, 0).unwrap()] = BLOCK;
        let found = all_simple_paths(&maze, s, f.at(2, 2).unwrap(), 5);
        assert!(found.paths.is_empty());
        assert!(!found.truncated);
    }

    #[test]
    fn dense_cycles_return_quickly_within_budget() {
        let mut maze = Maze::new(UnitShape::Square, 60, 60, OPEN);
        let f = NodeFactory::new(60, 60);
        for r in (1..60).step_by(2) {
            for c in (1..60).step_by(2) {
                maze[f.at(r, c).unwrap()] = BLOCK;
            }
        }
        let start = web_time::Instant::now();
        let found = all_simple_paths(&maze, f.at(0, 0).unwrap(), f.at(58, 58).unwrap(), 100);
        assert!(found.truncated);
        assert!(start.elapsed().as_secs() < 5);
        assert!(found.paths.len() <= 100);
    }
}
