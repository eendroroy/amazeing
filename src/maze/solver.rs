use super::helper::{emit_step, reconstruct_indexed_path, reconstruct_indexed_trace_path, reconstruct_path, validate};
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::structure::Maze;
use super::{NodeHeuFn, Pop, Push, Trace, Tracer};
use crate::maze::node::{DNodeWeightedForward, Node};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

#[inline]
fn emit_indexed_step(
    current: Node,
    parent: &[Option<Node>],
    cols: usize,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    if needs_trace {
        let step = reconstruct_indexed_trace_path(current, parent, cols);
        if let Some(t) = tracer {
            t.push(step.clone());
        }
        emit(step);
    }
}

fn traverse(
    maze: &Maze,
    source: Node,
    destination: Node,
    push: Push,
    pop: Pop,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    traverse_impl(maze, source, destination, push, pop, tracer, &mut noop, needs_trace)
}

fn traverse_emit(
    maze: &Maze,
    source: Node,
    destination: Node,
    push: Push,
    pop: Pop,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    traverse_impl(maze, source, destination, push, pop, tracer, emit, true)
}

#[allow(clippy::too_many_arguments)]
fn traverse_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    push: Push,
    pop: Pop,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let capacity = maze.rows() * cols;
    let mut storage = VecDeque::with_capacity(capacity);
    let mut visited = vec![false; capacity];
    let mut parent = vec![None; capacity];

    visited[source.row * cols + source.col] = true;
    push(&mut storage, source);

    while let Some(current) = pop(&mut storage) {
        emit_indexed_step(current, &parent, cols, tracer, emit, needs_trace);

        if current == destination {
            return reconstruct_indexed_path(destination, &parent, cols);
        }

        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            let next_index = next.row * cols + next.col;
            if !std::mem::replace(&mut visited[next_index], true) {
                parent[next_index] = Some(current);
                push(&mut storage, next);
            }
        }
    }

    Vec::new()
}

fn weighted_traverse(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    weighted_traverse_impl(maze, source, destination, heu, tracer, &mut noop, needs_trace)
}

fn weighted_traverse_emit(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    weighted_traverse_impl(maze, source, destination, heu, tracer, emit, true)
}

fn weighted_traverse_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let capacity = maze.rows() * maze.cols();

    let mut storage: BinaryHeap<DNodeWeightedForward> = BinaryHeap::with_capacity(capacity);
    let mut distance = vec![u32::MAX; capacity];
    let mut parent = vec![None; capacity];

    distance[source.row * maze.cols() + source.col] = 0;
    storage.push(DNodeWeightedForward {
        node: source,
        cost: 0,
        heu_cost: heu(source, destination),
    });

    while let Some(node) = storage.pop() {
        let (current, cost, _) = (node.node, node.cost, node.heu_cost);
        let current_index = current.row * maze.cols() + current.col;
        if cost != distance[current_index] {
            continue;
        }

        emit_indexed_step(current, &parent, maze.cols(), tracer, emit, needs_trace);

        if current == destination {
            return reconstruct_indexed_path(destination, &parent, maze.cols());
        }

        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            let next_index = next.row * maze.cols() + next.col;
            let next_cost = cost.saturating_add(HEURISTIC_SCALE);
            if next_cost < distance[next_index] {
                distance[next_index] = next_cost;
                parent[next_index] = Some(current);
                storage.push(DNodeWeightedForward {
                    node: next,
                    cost: next_cost,
                    heu_cost: next_cost.saturating_add(heu(next, destination)),
                });
            }
        }
    }

    Vec::new()
}

pub fn bfs(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_front();
    traverse(maze, source, destination, push, pop, tracer)
}

pub fn bfs_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_front();
    let mut tracer = None;
    traverse_emit(maze, source, destination, push, pop, &mut tracer, emit)
}

pub fn dfs(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_back();

    traverse(maze, source, destination, push, pop, tracer)
}

pub fn dfs_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let push = |s: &mut VecDeque<Node>, n: Node| s.push_back(n);
    let pop = |s: &mut VecDeque<Node>| s.pop_back();
    let mut tracer = None;
    traverse_emit(maze, source, destination, push, pop, &mut tracer, emit)
}

pub fn beam_search(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    beam_search_impl(maze, source, destination, heu, tracer, &mut noop, needs_trace)
}

pub fn beam_search_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    beam_search_impl(maze, source, destination, heu, &mut tracer, emit, true)
}

fn beam_search_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    const BEAM_WIDTH: usize = 16;
    let mut current_layer = vec![source];
    let mut discovered: HashSet<Node> = HashSet::with_capacity(maze.rows() * maze.cols());
    let mut parent: HashMap<Node, Node> = HashMap::with_capacity(maze.rows() * maze.cols());

    discovered.insert(source);

    while !current_layer.is_empty() {
        let mut next_candidates: Vec<Node> = Vec::new();

        for current in current_layer {
            emit_step(current, &parent, tracer, emit, needs_trace);

            if current == destination {
                return reconstruct_path(destination, &parent);
            }

            for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
                if discovered.insert(next) {
                    parent.insert(next, current);
                    next_candidates.push(next);
                }
            }
        }

        if next_candidates.len() > BEAM_WIDTH {
            next_candidates.select_nth_unstable_by_key(BEAM_WIDTH, |n| heu(*n, destination));
            next_candidates.truncate(BEAM_WIDTH);
        }
        next_candidates.sort_by_key(|n| heu(*n, destination));
        current_layer = next_candidates;
    }

    Vec::new()
}

pub fn greedy_best_first(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    greedy_best_first_impl(maze, source, destination, heu, tracer, &mut noop, needs_trace)
}

pub fn greedy_best_first_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    greedy_best_first_impl(maze, source, destination, heu, &mut tracer, emit, true)
}

fn greedy_best_first_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let capacity = maze.rows() * maze.cols();
    let mut storage: BinaryHeap<DNodeWeightedForward> = BinaryHeap::with_capacity(capacity);
    let mut visited: HashSet<Node> = HashSet::with_capacity(capacity);
    let mut discovered: HashSet<Node> = HashSet::with_capacity(capacity);
    let mut parent: HashMap<Node, Node> = HashMap::with_capacity(capacity);

    discovered.insert(source);
    storage.push(DNodeWeightedForward {
        node: source,
        cost: 0,
        heu_cost: heu(source, destination),
    });

    while let Some(node) = storage.pop() {
        let current = node.node;
        if !visited.insert(current) {
            continue;
        }

        emit_step(current, &parent, tracer, emit, needs_trace);

        if current == destination {
            return reconstruct_path(destination, &parent);
        }

        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            if discovered.insert(next) {
                parent.insert(next, current);
                storage.push(DNodeWeightedForward {
                    node: next,
                    cost: 0,
                    heu_cost: heu(next, destination),
                });
            }
        }
    }

    Vec::new()
}

pub fn a_star(maze: &Maze, source: Node, destination: Node, heu: NodeHeuFn, tracer: &mut Option<Tracer>) -> Vec<Node> {
    weighted_traverse(maze, source, destination, heu, tracer)
}

pub fn a_star_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    weighted_traverse_emit(maze, source, destination, heu, &mut tracer, emit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::heuristics::{dijkstra_heuristic, hex_heuristic, manhattan_heuristic};
    use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};

    fn open_grid(rows: usize, cols: usize) -> Maze {
        Maze::new(UnitShape::Square, rows, cols, OPEN)
    }

    fn reference_distance(maze: &Maze, source: Node, destination: Node) -> Option<usize> {
        let mut queue = VecDeque::from([(source, 0)]);
        let mut visited = HashSet::from([source]);
        while let Some((current, depth)) = queue.pop_front() {
            if current == destination {
                return Some(depth);
            }
            for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
                if visited.insert(next) {
                    queue.push_back((next, depth + 1));
                }
            }
        }
        None
    }

    #[test]
    fn optimal_searches_match_bfs_on_cyclic_and_disconnected_grids() {
        for shape in [
            UnitShape::Triangle,
            UnitShape::Square,
            UnitShape::Rhombus,
            UnitShape::Hexagon,
            UnitShape::HexagonRectangle,
            UnitShape::Octagon,
            UnitShape::OctagonSquare,
        ] {
            for seed in 0..50u64 {
                let mut maze = Maze::new(shape, 8, 8, OPEN);
                let mut random = seed + 1;
                for row in 0..8 {
                    for col in 0..8 {
                        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                        if random >> 61 < 2 {
                            maze.data[row][col] = BLOCK;
                        }
                    }
                }
                let factory = NodeFactory::new(8, 8);
                let source = factory.at(0, 0).unwrap();
                let destination = factory.at(7, 7).unwrap();
                maze[source] = OPEN;
                maze[destination] = OPEN;
                let expected = reference_distance(&maze, source, destination).map_or(0, |distance| distance + 1);
                for (name, path) in [
                    ("bfs", bfs(&maze, source, destination, &mut None)),
                    ("astar", a_star(&maze, source, destination, dijkstra_heuristic, &mut None)),
                ] {
                    assert_eq!(path.len(), expected, "{shape} seed {seed}: {name}");
                    assert!(
                        path.windows(2)
                            .all(|pair| pair[0].neighbours_open_iter(&maze, &shape).any(|n| n == pair[1]))
                    );
                }
                if shape == UnitShape::Square {
                    let path = a_star(&maze, source, destination, manhattan_heuristic, &mut None);
                    assert_eq!(path.len(), expected, "{shape} seed {seed}: manhattan A*");
                } else if matches!(shape, UnitShape::Hexagon | UnitShape::HexagonRectangle) {
                    let path = a_star(&maze, source, destination, hex_heuristic, &mut None);
                    assert_eq!(path.len(), expected, "{shape} seed {seed}: hex A*");
                }
            }
        }
    }

    #[test]
    fn optimal_searches_handle_same_source_and_disconnected_destination() {
        let maze = Maze::from(UnitShape::Square, vec![vec![OPEN, BLOCK, OPEN]]);
        let factory = NodeFactory::new(1, 3);
        let source = factory.at(0, 0).unwrap();
        let destination = factory.at(0, 2).unwrap();
        for target in [source, destination] {
            let expected = if target == source { vec![source] } else { Vec::new() };
            assert_eq!(bfs(&maze, source, target, &mut None), expected);
            assert_eq!(a_star(&maze, source, target, dijkstra_heuristic, &mut None), expected);
        }
    }

    #[test]
    fn solver_finds_path_for_all_algorithms() {
        let maze = open_grid(4, 4);
        let f = NodeFactory::new(4, 4);
        let source = f.at(0, 0).unwrap();
        let destination = f.at(3, 3).unwrap();

        let bfs_path = bfs(&maze, source, destination, &mut None);
        assert_eq!(bfs_path.first(), Some(&source));
        assert_eq!(bfs_path.last(), Some(&destination));

        let dfs_path = dfs(&maze, source, destination, &mut None);
        assert_eq!(dfs_path.first(), Some(&source));
        assert_eq!(dfs_path.last(), Some(&destination));

        let beam_path = beam_search(&maze, source, destination, manhattan_heuristic, &mut None);
        assert_eq!(beam_path.first(), Some(&source));
        assert_eq!(beam_path.last(), Some(&destination));

        let primed_path = greedy_best_first(&maze, source, destination, manhattan_heuristic, &mut None);
        assert_eq!(primed_path.first(), Some(&source));
        assert_eq!(primed_path.last(), Some(&destination));

        let astar_path = a_star(&maze, source, destination, manhattan_heuristic, &mut None);
        assert_eq!(astar_path.first(), Some(&source));
        assert_eq!(astar_path.last(), Some(&destination));
    }

    #[test]
    fn stream_variants_emit_trace_steps() {
        let maze = open_grid(3, 3);
        let f = NodeFactory::new(3, 3);
        let source = f.at(0, 0).unwrap();
        let destination = f.at(2, 2).unwrap();

        let mut bfs_steps = 0usize;
        let mut emit_bfs = |_| bfs_steps += 1;
        let path = bfs_stream(&maze, source, destination, &mut emit_bfs);
        assert!(bfs_steps > 0);
        assert!(!path.is_empty());

        let mut dfs_steps = 0usize;
        let mut emit_dfs = |_| dfs_steps += 1;
        let path = dfs_stream(&maze, source, destination, &mut emit_dfs);
        assert!(dfs_steps > 0);
        assert!(!path.is_empty());

        let mut gbf_steps = 0usize;
        let mut emit_gbf = |_| gbf_steps += 1;
        let path = greedy_best_first_stream(&maze, source, destination, manhattan_heuristic, &mut emit_gbf);
        assert!(gbf_steps > 0);
        assert!(!path.is_empty());

        let mut beam_steps = 0usize;
        let mut emit_beam = |_| beam_steps += 1;
        let path = beam_search_stream(&maze, source, destination, manhattan_heuristic, &mut emit_beam);
        assert!(beam_steps > 0);
        assert!(!path.is_empty());

        let mut astar_steps = 0usize;
        let mut emit_astar = |_| astar_steps += 1;
        let path = a_star_stream(&maze, source, destination, manhattan_heuristic, &mut emit_astar);
        assert!(astar_steps > 0);
        assert!(!path.is_empty());
    }
}
