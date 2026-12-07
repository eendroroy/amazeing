//! Solvers that fill in what cannot be on the route.

use super::wall_follower_step;
use crate::maze::OPEN;
use crate::maze::helper::{reconstruct_indexed_path, validate};
use crate::maze::node::Node;
use crate::maze::steps::{Emitter, streamed, traced};
use crate::maze::structure::Maze;
use crate::maze::types::{Trace, Tracer};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// Distances to the destination over every cell not known to be a wall.
struct Distances<'a> {
    maze: &'a Maze,
    walls: Vec<bool>,
    steps: Vec<u32>,
    /// Walls found since the distances were last brought up to date.
    found: Vec<Node>,
}

impl<'a> Distances<'a> {
    fn new(maze: &'a Maze, destination: Node) -> Self {
        let cells = maze.rows() * maze.cols();
        let mut distances = Self {
            maze,
            walls: vec![false; cells],
            steps: vec![u32::MAX; cells],
            found: Vec::new(),
        };
        let at = distances.index(destination);
        distances.steps[at] = 0;
        distances.spread(BinaryHeap::from([Reverse((0, destination))]));
        distances
    }

    fn index(&self, node: Node) -> usize {
        node.row * self.maze.cols() + node.col
    }

    fn around(&self, node: Node) -> impl Iterator<Item = Node> + 'static {
        let (rows, cols) = (self.maze.rows(), self.maze.cols());
        node.neighbours_iter(&self.maze.unit_shape)
            .filter(move |next| next.row < rows && next.col < cols)
    }

    /// Lowers distances outwards from the cells in `queue`.
    fn spread(&mut self, mut queue: BinaryHeap<Reverse<(u32, Node)>>) {
        while let Some(Reverse((steps, node))) = queue.pop() {
            if steps != self.steps[self.index(node)] {
                continue;
            }
            for next in self.around(node) {
                let at = self.index(next);
                if !self.walls[at] && steps + 1 < self.steps[at] {
                    self.steps[at] = steps + 1;
                    queue.push(Reverse((steps + 1, next)));
                }
            }
        }
    }

    fn add_wall(&mut self, node: Node) {
        let at = self.index(node);
        if !self.walls[at] {
            self.walls[at] = true;
            self.found.push(node);
        }
    }

    /// Works out again only the distances that relied on the walls found since last time.
    fn repair(&mut self) {
        let mut doubtful = BinaryHeap::new();
        for wall in std::mem::take(&mut self.found) {
            let at = self.index(wall);
            self.steps[at] = u32::MAX;
            for next in self.around(wall) {
                doubtful.push(Reverse((self.steps[self.index(next)], next)));
            }
        }

        // Nearest first, so a cell's support has been judged before the cell is.
        let mut lost = Vec::new();
        while let Some(Reverse((steps, node))) = doubtful.pop() {
            let at = self.index(node);
            if steps == 0 || steps == u32::MAX || self.steps[at] != steps {
                continue;
            }
            let supported = self.around(node).any(|next| self.steps[self.index(next)] == steps - 1);
            if !supported {
                self.steps[at] = u32::MAX;
                lost.push(node);
                for next in self.around(node) {
                    if self.steps[self.index(next)] == steps + 1 {
                        doubtful.push(Reverse((steps + 1, next)));
                    }
                }
            }
        }

        let mut queue = BinaryHeap::new();
        for node in lost {
            let nearest = self.around(node).map(|next| self.steps[self.index(next)]).min();
            if let Some(steps) = nearest.filter(|&steps| steps < u32::MAX) {
                let at = self.index(node);
                self.steps[at] = steps + 1;
                queue.push(Reverse((steps + 1, node)));
            }
        }
        self.spread(queue);
    }

    /// A neighbour of `node` closer to the destination, as far as is known.
    fn downhill(&self, node: Node) -> Option<Node> {
        let here = self.steps[self.index(node)];
        self.around(node)
            .find(|&next| !self.walls[self.index(next)] && self.steps[self.index(next)] < here)
    }
}

/// The micromouse method: walks towards the destination as if everything unseen were open,
/// and works the distances out again whenever a wall it discovers is in the way.
pub fn flood_fill(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    traced(tracer, async |steps| flood_fill_impl(maze, source, destination, steps).await)
}

pub fn flood_fill_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    streamed(emit, async |steps| flood_fill_impl(maze, source, destination, steps).await)
}

/// Every step is one move of the walker. It sees only the cells next to it. The route returned
/// is the walk with its loops cut out, which need not be shortest.
pub(crate) async fn flood_fill_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    validate(maze, source, destination);

    let mut distances = Distances::new(maze, destination);
    let mut current = source;
    let mut path = vec![source];
    let mut position: HashMap<Node, usize> = HashMap::from([(source, 0)]);
    wall_follower_step(&path, steps).await;

    while current != destination {
        for node in distances.around(current) {
            if maze[node] != OPEN {
                distances.add_wall(node);
            }
        }
        let next = match distances.downhill(current) {
            Some(next) => next,
            None => {
                distances.repair();
                match distances.downhill(current) {
                    Some(next) => next,
                    None => return Vec::new(),
                }
            }
        };

        match position.get(&next).copied() {
            Some(at) => {
                path.drain(at + 1..).for_each(|node| {
                    position.remove(&node);
                });
            }
            None => {
                position.insert(next, path.len());
                path.push(next);
            }
        }
        current = next;
        wall_follower_step(&path, steps).await;
    }
    path
}

pub fn dead_end_filling(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    traced(tracer, async |steps| dead_end_filling_impl(maze, source, destination, steps).await)
}

pub fn dead_end_filling_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    streamed(emit, async |steps| dead_end_filling_impl(maze, source, destination, steps).await)
}

/// Repeatedly fills dead ends (open cells with at most one open neighbour, other than the
/// endpoints) in the source's region; what remains holds every route, and the shortest one is
/// returned. Correct on mazes with loops.
pub(crate) async fn dead_end_filling_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;

    let mut region = vec![false; maze.rows() * cols];
    let mut order = vec![source];
    region[index(source)] = true;
    let mut cursor = 0;
    while cursor < order.len() {
        let node = order[cursor];
        cursor += 1;
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if !std::mem::replace(&mut region[index(next)], true) {
                order.push(next);
            }
        }
    }
    if !region[index(destination)] {
        return Vec::new();
    }

    let mut degree = vec![0usize; region.len()];
    for node in &order {
        degree[index(*node)] = node.neighbours_open_iter(maze, &maze.unit_shape).count();
    }
    let mut queue: VecDeque<Node> = order
        .iter()
        .copied()
        .filter(|node| *node != source && *node != destination && degree[index(*node)] <= 1)
        .collect();
    while let Some(node) = queue.pop_front() {
        if !region[index(node)] {
            continue;
        }
        region[index(node)] = false;
        steps.emit_cell(node).await;
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            let i = index(next);
            if region[i] {
                degree[i] -= 1;
                if degree[i] <= 1 && next != source && next != destination {
                    queue.push_back(next);
                }
            }
        }
    }

    let mut parent = vec![None; region.len()];
    let mut seen = vec![false; region.len()];
    seen[index(source)] = true;
    let mut queue = VecDeque::from([source]);
    while let Some(node) = queue.pop_front() {
        if node == destination {
            break;
        }
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            let i = index(next);
            if region[i] && !std::mem::replace(&mut seen[i], true) {
                parent[i] = Some(node);
                queue.push_back(next);
            }
        }
    }
    reconstruct_indexed_path(destination, &parent, cols)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{NodeFactory, UnitShape};

    #[test]
    fn repaired_distances_match_distances_worked_out_afresh() {
        for shape in UnitShape::ALL {
            let mut random = crate::maze::Random::new(7);
            let maze = Maze::new(shape, 12, 12, OPEN);
            let factory = NodeFactory::new(12, 12);
            let destination = factory.at(6, 6).unwrap();
            let mut repaired = Distances::new(&maze, destination);
            for _ in 0..30 {
                for _ in 0..3 {
                    let wall = factory.at(random.below(12), random.below(12)).unwrap();
                    if wall != destination {
                        repaired.add_wall(wall);
                    }
                }
                repaired.repair();
                let mut fresh = Distances::new(&maze, destination);
                fresh.walls.clone_from(&repaired.walls);
                fresh.steps.fill(u32::MAX);
                let at = fresh.index(destination);
                fresh.steps[at] = 0;
                fresh.spread(BinaryHeap::from([Reverse((0, destination))]));
                let open = |d: &Distances| -> Vec<u32> {
                    d.steps
                        .iter()
                        .zip(&d.walls)
                        .filter(|(_, wall)| !**wall)
                        .map(|(s, _)| *s)
                        .collect()
                };
                assert_eq!(open(&repaired), open(&fresh), "{shape}");
            }
        }
    }
}
