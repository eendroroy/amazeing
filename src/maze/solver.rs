use super::helper::{
    emit_step, reconstruct_indexed_path, reconstruct_indexed_trace_path, reconstruct_path, trace_limit, validate,
};
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::structure::Maze;
use super::{NodeHeuFn, OPEN, Pop, Push, Rank, Trace, Tracer};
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
            let next_cost = cost.saturating_add(HEURISTIC_SCALE.saturating_mul(maze.cost(next)));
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

pub fn dead_end_filling(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    dead_end_filling_impl(maze, source, destination, tracer, &mut noop, needs_trace)
}

pub fn dead_end_filling_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let mut tracer = None;
    dead_end_filling_impl(maze, source, destination, &mut tracer, emit, true)
}

fn single_step(node: Node, tracer: &mut Option<Tracer>, emit: &mut dyn FnMut(Trace), needs_trace: bool) {
    if needs_trace {
        let step: Trace = HashMap::from([(node, 0)]);
        if let Some(tracer) = tracer {
            tracer.push(step.clone());
        }
        emit(step);
    }
}

fn wall_follower_step(path: &[Node], tracer: &mut Option<Tracer>, emit: &mut dyn FnMut(Trace), needs_trace: bool) {
    if needs_trace {
        let step: Trace = path
            .iter()
            .rev()
            .take(trace_limit())
            .scan(Rank::MAX, |rank, &node| {
                let entry = (node, *rank);
                *rank = (*rank - 1).max(0);
                Some(entry)
            })
            .collect();
        if let Some(tracer) = tracer {
            tracer.push(step.clone());
        }
        emit(step);
    }
}

/// Repeatedly fills dead ends (open cells with at most one open neighbour, other than the
/// endpoints) in the source's region; what remains holds every route, and the shortest one is
/// returned. Correct on mazes with loops.
fn dead_end_filling_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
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
        single_step(node, tracer, emit, needs_trace);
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

pub fn wall_follower(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    wall_follower_impl(maze, source, destination, tracer, &mut noop, needs_trace)
}

pub fn wall_follower_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let mut tracer = None;
    wall_follower_impl(maze, source, destination, &mut tracer, emit, true)
}

/// Right-hand wall follower using each cell's neighbour order as its rotation. It always
/// finishes on loop-free mazes; with loops it can circle forever around an island, in which
/// case it gives up (empty path) when a (cell, heading) state repeats.
fn wall_follower_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let mut state_seen: HashSet<(Node, Option<Node>)> = HashSet::new();
    let mut path = vec![source];
    let mut position: HashMap<Node, usize> = HashMap::from([(source, 0)]);
    let mut current = source;
    let mut back: Option<Node> = None;

    wall_follower_step(&path, tracer, emit, needs_trace);
    while current != destination {
        if !state_seen.insert((current, back)) {
            return Vec::new();
        }
        let ring: Vec<Node> = current.neighbours_iter(&maze.unit_shape).collect();
        let start = back.and_then(|b| ring.iter().position(|n| *n == b)).unwrap_or(0);
        let next = (1..=ring.len())
            .map(|step| ring[(start + ring.len() - step % ring.len()) % ring.len()])
            .find(|node| maze[*node] == OPEN);
        let Some(next) = next else {
            return Vec::new();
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
        back = Some(current);
        current = next;
        wall_follower_step(&path, tracer, emit, needs_trace);
    }
    path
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
        for shape in UnitShape::ALL {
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
                    ("dead-end", dead_end_filling(&maze, source, destination, &mut None)),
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
                } else if matches!(shape, UnitShape::Hexagon) {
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

    fn is_valid_path(maze: &Maze, path: &[Node], source: Node, destination: Node) -> bool {
        path.first() == Some(&source)
            && path.last() == Some(&destination)
            && path
                .windows(2)
                .all(|pair| pair[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == pair[1]))
            && path.iter().collect::<HashSet<_>>().len() == path.len()
    }

    #[test]
    fn wall_follower_emits_ranked_paths_and_erases_backtracked_nodes() {
        let maze = Maze::from(
            UnitShape::Square,
            vec![vec![BLOCK, BLOCK, BLOCK], vec![OPEN, OPEN, OPEN], vec![BLOCK, BLOCK, BLOCK]],
        );
        let factory = NodeFactory::new(3, 3);
        let source = factory.at(1, 1).unwrap();
        let dead_end = factory.at(1, 0).unwrap();
        let destination = factory.at(1, 2).unwrap();
        let mut trace = Some(Vec::new());
        let path = wall_follower(&maze, source, destination, &mut trace);
        let mut stream = Vec::new();
        let streamed_path = wall_follower_stream(&maze, source, destination, &mut |step| stream.push(step));

        assert_eq!(path, vec![source, destination]);
        assert_eq!(streamed_path, path);
        assert_eq!(wall_follower(&maze, source, destination, &mut None), path);
        assert_eq!(
            stream,
            vec![
                HashMap::from([(source, Rank::MAX)]),
                HashMap::from([(source, Rank::MAX - 1), (dead_end, Rank::MAX)]),
                HashMap::from([(source, Rank::MAX)]),
                HashMap::from([(source, Rank::MAX - 1), (destination, Rank::MAX)]),
            ]
        );
        assert_eq!(trace.unwrap(), stream);
    }

    #[test]
    fn wall_follower_emits_source_peak_when_stationary_or_blocked() {
        let maze = Maze::from(UnitShape::Square, vec![vec![OPEN, BLOCK, OPEN]]);
        let factory = NodeFactory::new(1, 3);
        let source = factory.at(0, 0).unwrap();
        let destination = factory.at(0, 2).unwrap();

        for (target, expected_path) in [(source, vec![source]), (destination, Vec::new())] {
            let mut steps = Vec::new();
            let path = wall_follower_stream(&maze, source, target, &mut |step| steps.push(step));
            assert_eq!(path, expected_path);
            assert_eq!(steps, vec![HashMap::from([(source, Rank::MAX)])]);
        }
    }

    #[test]
    fn wall_follower_ranks_the_entire_forward_path() {
        let maze = open_grid(1, 5);
        let factory = NodeFactory::new(1, 5);
        let source = factory.at(0, 0).unwrap();
        let destination = factory.at(0, 4).unwrap();
        let mut steps = Vec::new();
        let path = wall_follower_stream(&maze, source, destination, &mut |step| steps.push(step));

        assert_eq!(path, (0..5).map(|col| factory.at(0, col).unwrap()).collect::<Vec<_>>());
        assert_eq!(steps.len(), path.len());
        for (index, step) in steps.iter().enumerate() {
            assert_eq!(step.len(), index + 1);
            for (position, node) in path[..=index].iter().enumerate() {
                assert_eq!(step[node], Rank::MAX - (index - position) as Rank);
            }
        }
    }

    #[test]
    fn wall_follower_solves_every_tree_maze_and_stays_valid_with_loops() {
        for shape in UnitShape::ALL {
            let factory = NodeFactory::new(15, 15);
            let source = factory.at(7, 7).unwrap();
            for cycles in [0, 5] {
                let mut maze = Maze::new(shape, 15, 15, BLOCK);
                crate::maze::generator::dfs(&mut maze, &mut crate::maze::Random::new(1), &[source], &mut None);
                crate::maze::cycles::add_sparse_cycles(&mut maze, &mut crate::maze::Random::new(1), cycles, &[source]);
                for row in (0..15).step_by(3) {
                    for col in (0..15).step_by(4) {
                        let Some(destination) = factory.at(row, col) else { continue };
                        if maze[destination] != OPEN || destination == source {
                            continue;
                        }
                        let path = wall_follower(&maze, source, destination, &mut None);
                        let stream = wall_follower_stream(&maze, source, destination, &mut |_| {});
                        assert_eq!(path.len(), stream.len(), "{shape}");
                        if cycles == 0 {
                            let shortest = bfs(&maze, source, destination, &mut None);
                            assert_eq!(path, shortest, "{shape} tree maze");
                        } else if !path.is_empty() {
                            assert!(is_valid_path(&maze, &path, source, destination), "{shape}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn dead_end_filling_returns_shortest_route_through_loops_and_emits_fills() {
        let mut maze = Maze::new(UnitShape::Square, 3, 5, OPEN);
        let factory = NodeFactory::new(3, 5);
        maze[factory.at(1, 1).unwrap()] = BLOCK;
        maze[factory.at(1, 3).unwrap()] = BLOCK;
        let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(0, 4).unwrap());
        let mut steps = 0;
        let path = dead_end_filling_stream(&maze, source, destination, &mut |_| steps += 1);
        assert_eq!(path.len(), 5);
        assert!(is_valid_path(&maze, &path, source, destination));
        assert_eq!(steps, 0, "a ring of corridors has no dead ends");

        let mut tree = Maze::new(UnitShape::Square, 9, 9, BLOCK);
        let tree_source = NodeFactory::new(9, 9).at(4, 4).unwrap();
        crate::maze::generator::dfs(&mut tree, &mut crate::maze::Random::new(1), &[tree_source], &mut None);
        let mut trace = Some(vec![]);
        let far = (0..9)
            .flat_map(|r| (0..9).map(move |c| (r, c)))
            .filter_map(|(r, c)| NodeFactory::new(9, 9).at(r, c))
            .find(|n| tree[*n] == OPEN && *n != tree_source)
            .unwrap();
        assert!(!dead_end_filling(&tree, tree_source, far, &mut trace).is_empty());
        assert!(!trace.unwrap().is_empty());
    }
}
