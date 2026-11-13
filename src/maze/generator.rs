use super::helper::{emit_step, validate_node};
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::types::{Trace, Tracer};
use super::{BLOCK, Maze, Node, NodeHeuFn, OPEN};
use crate::maze::node::DNodeWeighted;
use rand::prelude::SliceRandom;
use rand::rng;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

fn randomized_priority(cost: u32, heuristic: u32, jumble_factor: u32) -> u32 {
    let noise = rand::random_range(0..=jumble_factor.saturating_mul(HEURISTIC_SCALE));
    cost.saturating_add(heuristic).saturating_add(noise)
}

pub fn bfs(maze: &mut Maze, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    bfs_impl(maze, sources, tracer, &mut noop, needs_trace);
}

pub fn bfs_stream(maze: &mut Maze, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    bfs_impl(maze, sources, &mut tracer, emit, true);
}

fn bfs_impl(
    maze: &mut Maze,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| {
        validate_node(maze, *source);
    });

    // Use a Vec as a bag; random swap_remove gives O(1) random selection
    // instead of O(n) shuffle-then-pop used previously.
    let mut storage = Vec::<Node>::new();
    let mut parent: HashMap<Node, Node> = HashMap::new();

    sources.iter().for_each(|source| {
        storage.push(*source);
    });

    while !storage.is_empty() {
        let idx = rand::random_range(0..storage.len());
        let current = storage.swap_remove(idx);

        let neighbour_count = current.neighbours_block_iter(maze, &maze.unit_shape).count();

        if neighbour_count >= maze.unit_shape.sides(current) - 1 {
            maze[current] = OPEN;
            emit_step(current, &parent, tracer, emit, needs_trace);
            for next in current.neighbours_block_iter(maze, &maze.unit_shape) {
                parent.insert(next, current);
                storage.push(next);
            }
        }
    }
}

pub fn dfs(maze: &mut Maze, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    dfs_impl(maze, sources, tracer, &mut noop, needs_trace);
}

pub fn dfs_stream(maze: &mut Maze, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    dfs_impl(maze, sources, &mut tracer, emit, true);
}

pub fn prim(maze: &mut Maze, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    prim_impl(maze, sources, tracer, &mut noop, needs_trace);
}

pub fn prim_stream(maze: &mut Maze, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    prim_impl(maze, sources, &mut tracer, emit, true);
}

fn prim_impl(
    maze: &mut Maze,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    if sources.is_empty() {
        return;
    }

    sources.iter().for_each(|source| {
        validate_node(maze, *source);
    });

    let mut visited: HashSet<Node> = HashSet::with_capacity(maze.rows() * maze.cols());
    let mut parent: HashMap<Node, Node> = HashMap::new();
    let mut frontier: Vec<(Node, Node)> = Vec::new();

    for source in sources {
        if visited.contains(source) {
            continue;
        }
        visited.insert(*source);
        maze[*source] = OPEN;

        emit_step(*source, &parent, tracer, emit, needs_trace);

        for n in source.neighbours_block_iter(maze, &maze.unit_shape) {
            frontier.push((n, *source));
        }
    }

    while !frontier.is_empty() {
        let idx = rand::random_range(0..frontier.len());
        let (current, _from) = frontier.swap_remove(idx);

        if visited.contains(&current) {
            continue;
        }

        let mut connectors = current.neighbours_open(maze, &maze.unit_shape);
        if connectors.len() != 1 {
            continue;
        }

        let connector = connectors.swap_remove(0);

        parent.insert(current, connector);
        visited.insert(current);
        maze[current] = OPEN;

        emit_step(current, &parent, tracer, emit, needs_trace);

        for next in current.neighbours_block_iter(maze, &maze.unit_shape) {
            if !visited.contains(&next) {
                frontier.push((next, current));
            }
        }
    }
}

pub fn beam_search(
    maze: &mut Maze,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    tracer: &mut Option<Tracer>,
) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    beam_search_impl(maze, sources, destination, heu, jumble_factor, tracer, &mut noop, needs_trace);
}

pub fn beam_search_stream(
    maze: &mut Maze,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    emit: &mut dyn FnMut(Trace),
) {
    let mut tracer = None;
    beam_search_impl(maze, sources, destination, heu, jumble_factor, &mut tracer, emit, true);
}

#[allow(clippy::too_many_arguments)]
fn beam_search_impl(
    maze: &mut Maze,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    const BEAM_WIDTH: usize = 16;

    sources.iter().for_each(|source| validate_node(maze, *source));
    validate_node(maze, destination);

    let mut discovered: HashSet<Node> = HashSet::with_capacity(maze.rows() * maze.cols());
    let mut parent: HashMap<Node, Node> = HashMap::new();
    let mut frontier: Vec<(Node, Node)> = Vec::new();

    for source in sources {
        discovered.insert(*source);
        maze[*source] = OPEN;
        emit_step(*source, &parent, tracer, emit, needs_trace);

        for next in source.neighbours_block_iter(maze, &maze.unit_shape) {
            frontier.push((next, *source));
        }
    }

    while !frontier.is_empty() {
        let mut candidates: Vec<(Node, Node, u32)> = frontier
            .iter()
            .filter(|(node, _)| maze[*node] == BLOCK)
            .map(|(node, from)| (*node, *from, randomized_priority(0, heu(*node, destination), jumble_factor)))
            .collect();

        if candidates.is_empty() {
            break;
        }

        candidates.shuffle(&mut rng());
        if candidates.len() > BEAM_WIDTH {
            candidates.select_nth_unstable_by_key(BEAM_WIDTH, |(_, _, score)| *score);
            candidates.truncate(BEAM_WIDTH);
        }
        candidates.sort_by_key(|(_, _, score)| *score);

        let mut carved_any = false;
        for (node, from, _) in candidates {
            if maze[node] != BLOCK {
                continue;
            }

            let mut connectors = node.neighbours_open(maze, &maze.unit_shape);
            if connectors.len() != 1 {
                continue;
            }

            let connector = if maze[from] == OPEN { from } else { connectors.swap_remove(0) };

            discovered.insert(node);
            parent.insert(node, connector);
            maze[node] = OPEN;
            carved_any = true;

            emit_step(node, &parent, tracer, emit, needs_trace);

            for next in node.neighbours_block_iter(maze, &maze.unit_shape) {
                frontier.push((next, node));
            }
        }

        frontier.retain(|(node, _)| maze[*node] == BLOCK);
        if !carved_any {
            if let Some(pos) = frontier.iter().position(|(node, _)| {
                maze[*node] == BLOCK && node.neighbours_open_iter(maze, &maze.unit_shape).count() == 1
            }) {
                let (node, from) = frontier.swap_remove(pos);
                let mut connectors = node.neighbours_open(maze, &maze.unit_shape);
                let connector = if maze[from] == OPEN { from } else { connectors.swap_remove(0) };

                discovered.insert(node);
                parent.insert(node, connector);
                maze[node] = OPEN;

                emit_step(node, &parent, tracer, emit, needs_trace);

                for next in node.neighbours_block_iter(maze, &maze.unit_shape) {
                    frontier.push((next, node));
                }
                frontier.retain(|(n, _)| maze[*n] == BLOCK);
                continue;
            }

            break;
        }
    }
}

fn dfs_impl(
    maze: &mut Maze,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| {
        validate_node(maze, *source);
    });

    let mut parent: HashMap<Node, Node> = HashMap::new();

    let mut storages: Vec<VecDeque<Node>> = sources
        .iter()
        .map(|source| {
            let mut storage = VecDeque::with_capacity(maze.unit_shape.sides(*source));
            storage.push_back(*source);
            storage
        })
        .collect();

    let mut skip_idx = vec![false; storages.len()];
    let mut finished = 0;

    while finished < storages.len() {
        for (idx, storage) in storages.iter_mut().enumerate() {
            if skip_idx[idx] {
                continue;
            }
            if let Some(current) = storage.pop_back() {
                let mut neighbours = current.neighbours_block(maze, &maze.unit_shape);
                if neighbours.len() >= maze.unit_shape.sides(current) - 1 {
                    neighbours.shuffle(&mut rng());
                    maze[current] = OPEN;
                    emit_step(current, &parent, tracer, emit, needs_trace);
                    for next in neighbours {
                        parent.insert(next, current);
                        storage.push_back(next);
                    }
                }
            } else {
                skip_idx[idx] = true;
                finished += 1;
            }
        }
    }
}

pub fn a_star<T: DNodeWeighted>(
    maze: &mut Maze,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    tracer: &mut Option<Tracer>,
) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    a_star_impl::<T>(maze, sources, destination, heu, jumble_factor, tracer, &mut noop, needs_trace);
}

pub fn a_star_stream<T: DNodeWeighted>(
    maze: &mut Maze,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    emit: &mut dyn FnMut(Trace),
) {
    let mut tracer = None;
    a_star_impl::<T>(maze, sources, destination, heu, jumble_factor, &mut tracer, emit, true);
}

#[allow(clippy::too_many_arguments)]
fn a_star_impl<T: DNodeWeighted>(
    maze: &mut Maze,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| {
        validate_node(maze, *source);
    });

    validate_node(maze, destination);

    let mut storage: BinaryHeap<T> = BinaryHeap::new();
    let mut parent: HashMap<Node, Node> = HashMap::new();

    sources.iter().for_each(|source| {
        storage.push(T::new(*source, 0, randomized_priority(0, heu(*source, destination), jumble_factor)));
    });

    while let Some(node) = storage.pop() {
        let (current, cost, _) = (node.node(), node.cost(), node.heu_cost());

        let neighbours = current.neighbours_block(maze, &maze.unit_shape);

        if neighbours.len() >= maze.unit_shape.sides(current) - 1 {
            maze[current] = OPEN;
            emit_step(current, &parent, tracer, emit, needs_trace);
            for next in neighbours {
                parent.insert(next, current);
                let next_cost = cost.saturating_add(HEURISTIC_SCALE);
                storage.push(T::new(
                    next,
                    next_cost,
                    randomized_priority(next_cost, heu(next, destination), jumble_factor),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::{BLOCK, DNodeWeightedForward, NodeFactory, OPEN, UnitShape};

    #[test]
    fn randomized_priorities_do_not_overflow() {
        assert_eq!(randomized_priority(u32::MAX, 1, u32::MAX), u32::MAX);
        assert_eq!(randomized_priority(100, 200, 0), 300);
    }

    #[test]
    fn bfs_and_dfs_open_source_and_collect_trace() {
        let mut maze_bfs = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut maze_dfs = maze_bfs.clone();
        let source = NodeFactory::new(5, 5).at(2, 2).unwrap();

        let mut trace_bfs = Some(vec![]);
        bfs(&mut maze_bfs, &[source], &mut trace_bfs);
        assert_eq!(maze_bfs[source], OPEN);
        assert!(!trace_bfs.unwrap().is_empty());

        let mut trace_dfs = Some(vec![]);
        dfs(&mut maze_dfs, &[source], &mut trace_dfs);
        assert_eq!(maze_dfs[source], OPEN);
        assert!(!trace_dfs.unwrap().is_empty());

        let mut maze_prim = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut trace_prim = Some(vec![]);
        prim(&mut maze_prim, &[source], &mut trace_prim);
        assert_eq!(maze_prim[source], OPEN);
        assert!(!trace_prim.unwrap().is_empty());
    }

    #[test]
    fn a_star_variants_and_stream_emit_steps() {
        let mut maze = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let f = NodeFactory::new(5, 5);
        let source = f.at(2, 2).unwrap();
        let destination = f.at(4, 4).unwrap();

        let mut trace = Some(vec![]);
        a_star::<DNodeWeightedForward>(&mut maze, &[source], destination, manhattan_heuristic, 0, &mut trace);
        assert_eq!(maze[source], OPEN);
        assert!(!trace.unwrap().is_empty());

        let mut maze_stream = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut steps = 0usize;
        let mut emit = |_| steps += 1;
        prim_stream(&mut maze_stream, &[source], &mut emit);
        assert!(steps > 0);

        let mut maze_beam = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut beam_steps = 0usize;
        let mut emit_beam = |_| beam_steps += 1;
        beam_search_stream(&mut maze_beam, &[source], destination, manhattan_heuristic, 0, &mut emit_beam);
        assert!(beam_steps > 0);
    }
}
