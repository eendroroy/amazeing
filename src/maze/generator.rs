use super::helper::{emit_step, validate_node};
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::types::{Trace, Tracer};
use super::{BLOCK, Maze, Node, NodeHeuFn, OPEN};
use crate::maze::node::DNodeWeighted;
use crate::maze::random::Random;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

fn randomized_priority(random: &mut Random, cost: u32, heuristic: u32, jumble_factor: u32) -> u32 {
    let bound = jumble_factor.saturating_mul(HEURISTIC_SCALE) as usize + 1;
    let noise = random.below(bound) as u32;
    cost.saturating_add(heuristic).saturating_add(noise)
}

pub fn bfs(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    bfs_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn bfs_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    bfs_impl(maze, random, sources, &mut tracer, emit, true);
}

fn bfs_impl(
    maze: &mut Maze,
    random: &mut Random,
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
        let idx = random.below(storage.len());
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

pub fn dfs(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    dfs_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn dfs_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    dfs_impl(maze, random, sources, &mut tracer, emit, true);
}

pub fn prim(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    prim_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn prim_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    prim_impl(maze, random, sources, &mut tracer, emit, true);
}

fn prim_impl(
    maze: &mut Maze,
    random: &mut Random,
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
        let idx = random.below(frontier.len());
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
    random: &mut Random,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    tracer: &mut Option<Tracer>,
) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    beam_search_impl(maze, random, sources, destination, heu, jumble_factor, tracer, &mut noop, needs_trace);
}

pub fn beam_search_stream(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    emit: &mut dyn FnMut(Trace),
) {
    let mut tracer = None;
    beam_search_impl(maze, random, sources, destination, heu, jumble_factor, &mut tracer, emit, true);
}

#[allow(clippy::too_many_arguments)]
fn beam_search_impl(
    maze: &mut Maze,
    random: &mut Random,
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
            .map(|(node, from)| (*node, *from, randomized_priority(random, 0, heu(*node, destination), jumble_factor)))
            .collect();

        if candidates.is_empty() {
            break;
        }

        random.shuffle(&mut candidates);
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
    random: &mut Random,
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
                    random.shuffle(&mut neighbours);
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

fn can_carve(maze: &Maze, node: Node) -> bool {
    maze[node] == BLOCK && node.neighbours_block_iter(maze, &maze.unit_shape).count() >= maze.unit_shape.sides(node) - 1
}

pub fn growing_tree(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    growing_tree_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn growing_tree_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    growing_tree_impl(maze, random, sources, &mut tracer, emit, true);
}

/// Growing tree: picks the newest candidate (DFS-like) or a random one (Prim-like) with equal odds.
fn growing_tree_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));

    let mut parent: HashMap<Node, Node> = HashMap::new();
    let mut candidates: Vec<Node> = vec![];

    for source in sources {
        if maze[*source] == BLOCK {
            maze[*source] = OPEN;
            emit_step(*source, &parent, tracer, emit, needs_trace);
            for node in source.neighbours_block(maze, &maze.unit_shape) {
                parent.insert(node, *source);
                candidates.push(node);
            }
        }
    }

    while !candidates.is_empty() {
        let current = if random.coin() {
            candidates.pop().unwrap()
        } else {
            candidates.swap_remove(random.below(candidates.len()))
        };
        if !can_carve(maze, current) {
            continue;
        }
        maze[current] = OPEN;
        emit_step(current, &parent, tracer, emit, needs_trace);
        let mut next: Vec<Node> = current.neighbours_block(maze, &maze.unit_shape);
        random.shuffle(&mut next);
        for node in next {
            parent.insert(node, current);
            candidates.push(node);
        }
    }
}

pub fn hunt_and_kill(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    hunt_and_kill_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn hunt_and_kill_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    hunt_and_kill_impl(maze, random, sources, &mut tracer, emit, true);
}

/// Hunt-and-kill: random walks that stop when boxed in, then a row-major scan "hunts" for a
/// blocked cell next to the maze and resumes from it. Produces long winding corridors.
fn hunt_and_kill_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));

    let mut parent: HashMap<Node, Node> = HashMap::new();
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = crate::maze::NodeFactory::new(rows, cols);

    let mut walk_from = |maze: &mut Maze, random: &mut Random, start: Node, parent: &mut HashMap<Node, Node>| {
        let mut current = start;
        maze[current] = OPEN;
        emit_step(current, parent, tracer, emit, needs_trace);
        loop {
            let options: Vec<Node> = current
                .neighbours_block_iter(maze, &maze.unit_shape)
                .filter(|node| can_carve(maze, *node))
                .collect();
            if options.is_empty() {
                return;
            }
            let next = options[random.below(options.len())];
            parent.insert(next, current);
            maze[next] = OPEN;
            emit_step(next, parent, tracer, emit, needs_trace);
            current = next;
        }
    };

    for source in sources {
        if maze[*source] == BLOCK {
            walk_from(maze, random, *source, &mut parent);
        }
    }

    loop {
        let hunted = (0..rows)
            .flat_map(|row| (0..cols).map(move |col| (row, col)))
            .filter_map(|(row, col)| factory.at(row, col))
            .find(|node| can_carve(maze, *node) && node.neighbours_open_iter(maze, &maze.unit_shape).count() == 1);
        let Some(node) = hunted else { return };
        let anchor = node.neighbours_open_iter(maze, &maze.unit_shape).next().unwrap();
        parent.insert(node, anchor);
        walk_from(maze, random, node, &mut parent);
    }
}

pub fn random_walk(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    random_walk_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn random_walk_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    random_walk_impl(maze, random, sources, &mut tracer, emit, true);
}

/// Wanders from each source, carving as it goes. When boxed in, it starts again from a cell
/// picked at random among those passed by, unlike hunt-and-kill's scan from the top.
fn random_walk_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));

    let mut parent: HashMap<Node, Node> = HashMap::new();
    // Blocked cells seen next to the maze: possible places to start again.
    let mut passed: Vec<Node> = vec![];
    let mut starts = sources
        .iter()
        .copied()
        .filter(|&source| maze[source] == BLOCK)
        .collect::<Vec<_>>();
    starts.reverse();

    loop {
        let mut current = if let Some(source) = starts.pop() {
            source
        } else if !passed.is_empty() {
            let node = passed.swap_remove(random.below(passed.len()));
            if !can_carve(maze, node) {
                continue;
            }
            node
        } else {
            return;
        };
        if maze[current] != BLOCK {
            continue;
        }
        loop {
            maze[current] = OPEN;
            emit_step(current, &parent, tracer, emit, needs_trace);
            let options: Vec<Node> = current
                .neighbours_block_iter(maze, &maze.unit_shape)
                .filter(|node| can_carve(maze, *node))
                .collect();
            if options.is_empty() {
                break;
            }
            let next = options[random.below(options.len())];
            for &node in &options {
                parent.insert(node, current);
                if node != next {
                    passed.push(node);
                }
            }
            current = next;
        }
    }
}

pub fn loop_erased_walk(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    loop_erased_walk_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn loop_erased_walk_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    loop_erased_walk_impl(maze, random, sources, &mut tracer, emit, true);
}

/// Wilson's method adapted to blocked cells: walk from somewhere untouched until the maze is one
/// step away, forgetting any loop on the way, then carve the walk. A walk also forgets back to
/// an earlier cell when it brushes past it, so that carving never closes a loop. This does not
/// sample mazes uniformly as the original does. What no walk reached is filled in at the end.
fn loop_erased_walk_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    if sources.is_empty() {
        return;
    }

    /// Walks that may fail, one after another, before only filling in remains.
    const PATIENCE: usize = 50;
    /// Steps after which a walk is given up.
    const LONGEST_WALK: usize = 2_000;

    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = crate::maze::NodeFactory::new(rows, cols);
    let cells: Vec<Node> = (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .filter_map(|(row, col)| factory.at(row, col))
        .collect();
    let index = |node: Node| node.row * cols + node.col;
    let open_around = |maze: &Maze, node: Node| node.neighbours_open_iter(maze, &maze.unit_shape).count();

    let mut parent: HashMap<Node, Node> = HashMap::new();
    for &source in sources {
        if maze[source] == BLOCK {
            maze[source] = OPEN;
            emit_step(source, &parent, tracer, emit, needs_trace);
        }
    }

    // Where each cell is on the walk in progress.
    let mut place: Vec<Option<usize>> = vec![None; rows * cols];
    let mut starts: Vec<Node> = cells.clone();
    let mut failures = 0;
    while failures < PATIENCE && !starts.is_empty() {
        let start = starts[random.below(starts.len())];
        if !can_carve(maze, start) || open_around(maze, start) != 0 {
            starts.retain(|&node| can_carve(maze, node) && open_around(maze, node) == 0);
            continue;
        }

        let mut walk = vec![start];
        place[index(start)] = Some(0);
        let mut arrived = false;
        for _ in 0..LONGEST_WALK {
            let last = walk[walk.len() - 1];
            let options: Vec<Node> = last
                .neighbours_block_iter(maze, &maze.unit_shape)
                .filter(|&node| can_carve(maze, node))
                .collect();
            if options.is_empty() {
                break;
            }
            let next = options[random.below(options.len())];
            // Cut back to the earliest cell of the walk that `next` is, or touches.
            let touched = std::iter::once(next)
                .chain(next.neighbours_iter(&maze.unit_shape))
                .filter(|&node| node != last)
                .filter_map(|node| place[index(node)].map(|at| (at, node)))
                .min();
            if let Some((at, node)) = touched {
                let keep = if node == next { at } else { at + 1 };
                for dropped in walk.drain(keep..) {
                    place[index(dropped)] = None;
                }
            }
            place[index(next)] = Some(walk.len());
            walk.push(next);
            if open_around(maze, next) == 1 {
                arrived = true;
                break;
            }
        }

        for &node in &walk {
            place[index(node)] = None;
        }
        if !arrived {
            failures += 1;
            continue;
        }
        failures = 0;
        // From the maze outwards, so each cell joins what is already carved.
        for &node in walk.iter().rev() {
            if !can_carve(maze, node) {
                break;
            }
            if let Some(anchor) = node.neighbours_open_iter(maze, &maze.unit_shape).next() {
                parent.insert(node, anchor);
            }
            maze[node] = OPEN;
            emit_step(node, &parent, tracer, emit, needs_trace);
        }
    }

    let joins = |maze: &Maze, node: Node| can_carve(maze, node) && open_around(maze, node) == 1;
    let mut edge: Vec<Node> = cells.into_iter().filter(|&node| joins(maze, node)).collect();
    while !edge.is_empty() {
        let node = edge.swap_remove(random.below(edge.len()));
        if !joins(maze, node) {
            continue;
        }
        if let Some(anchor) = node.neighbours_open_iter(maze, &maze.unit_shape).next() {
            parent.insert(node, anchor);
        }
        maze[node] = OPEN;
        emit_step(node, &parent, tracer, emit, needs_trace);
        edge.extend(node.neighbours_block_iter(maze, &maze.unit_shape));
    }
}

/// The cells that the room generators (sidewinder, recursive division, binary tree, Eller,
/// Aldous-Broder and Wilson) treat as rooms: every other row and column,
/// lined up with the source. The cells between two rooms are the possible passages, and the
/// rest stay blocked. For square and octagon grids.
struct Rooms {
    factory: crate::maze::NodeFactory,
    origin: (usize, usize),
    rows: usize,
    cols: usize,
}

impl Rooms {
    fn new(maze: &Maze, source: Node) -> Self {
        let origin = (source.row % 2, source.col % 2);
        Self {
            factory: crate::maze::NodeFactory::new(maze.rows(), maze.cols()),
            origin,
            rows: (maze.rows() - origin.0).div_ceil(2),
            cols: (maze.cols() - origin.1).div_ceil(2),
        }
    }

    /// The cell at a position counted in half rooms: even for rooms, odd for passages.
    fn at(&self, row: usize, col: usize) -> Node {
        self.factory
            .at(self.origin.0 + row, self.origin.1 + col)
            .expect("rooms are inside the grid")
    }

    /// The rooms next to a room, in the order north, east, south, west.
    fn next_to(&self, row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
        [
            (row > 0).then(|| (row - 1, col)),
            (col + 1 < self.cols).then(|| (row, col + 1)),
            (row + 1 < self.rows).then(|| (row + 1, col)),
            (col > 0).then(|| (row, col - 1)),
        ]
        .into_iter()
        .flatten()
    }

    /// The passage between two neighbouring rooms.
    fn between(&self, a: (usize, usize), b: (usize, usize)) -> Node {
        self.at(a.0 + b.0, a.1 + b.1)
    }
}

/// A plain and a streaming form around an implementation.
macro_rules! forms {
    ($plain:ident, $stream:ident, $implementation:ident) => {
        pub fn $plain(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
            let needs_trace = tracer.is_some();
            let mut noop = |_| {};
            $implementation(maze, random, sources, tracer, &mut noop, needs_trace);
        }

        pub fn $stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
            let mut tracer = None;
            $implementation(maze, random, sources, &mut tracer, emit, true);
        }
    };
}

forms!(binary_tree, binary_tree_stream, binary_tree_impl);
forms!(eller, eller_stream, eller_impl);
forms!(aldous_broder, aldous_broder_stream, aldous_broder_impl);
forms!(wilson, wilson_stream, wilson_impl);

/// Every room links to the one above it or the one to its left, chosen at random.
fn binary_tree_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let mut open = |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, tracer, emit, needs_trace);
    };

    for row in 0..rooms.rows {
        for col in 0..rooms.cols {
            open(maze, rooms.at(2 * row, 2 * col));
            let up = row > 0 && (col == 0 || random.coin());
            if up {
                open(maze, rooms.at(2 * row - 1, 2 * col));
            } else if col > 0 {
                open(maze, rooms.at(2 * row, 2 * col - 1));
            }
        }
    }
}

/// Eller: works row by row, knowing which rooms of the row are already connected. Neighbours
/// from different sets may be joined, every set continues downwards at least once, and the last
/// row joins whatever is still apart.
fn eller_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let mut open = |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, tracer, emit, needs_trace);
    };
    let mut sets = crate::maze::cycles::Components::new(rooms.rows * rooms.cols);
    let index = |row: usize, col: usize| row * rooms.cols + col;

    for row in 0..rooms.rows {
        let last = row + 1 == rooms.rows;
        for col in 0..rooms.cols {
            open(maze, rooms.at(2 * row, 2 * col));
            if col > 0 && sets.root(index(row, col)) != sets.root(index(row, col - 1)) && (last || random.coin()) {
                sets.union(index(row, col), index(row, col - 1));
                open(maze, rooms.at(2 * row, 2 * col - 1));
            }
        }
        if last {
            break;
        }
        let mut members: Vec<(usize, usize)> = (0..rooms.cols).map(|col| (sets.root(index(row, col)), col)).collect();
        members.sort_unstable();
        for set in members.chunk_by(|a, b| a.0 == b.0) {
            let sure = random.below(set.len());
            for (position, &(_, col)) in set.iter().enumerate() {
                if position == sure || random.coin() {
                    sets.union(index(row, col), index(row + 1, col));
                    open(maze, rooms.at(2 * row + 1, 2 * col));
                }
            }
        }
    }
}

/// Aldous-Broder: wanders over the rooms at random and carves the way into each room it enters
/// for the first time. Every maze on the rooms is equally likely.
fn aldous_broder_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let mut open = |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, tracer, emit, needs_trace);
    };

    let mut visited = vec![false; rooms.rows * rooms.cols];
    let mut room = (source.row / 2, source.col / 2);
    visited[room.0 * rooms.cols + room.1] = true;
    open(maze, source);
    let mut remaining = visited.len() - 1;
    let mut around = Vec::with_capacity(4);
    while remaining > 0 {
        around.clear();
        around.extend(rooms.next_to(room.0, room.1));
        let next = around[random.below(around.len())];
        let seen = &mut visited[next.0 * rooms.cols + next.1];
        if !*seen {
            *seen = true;
            remaining -= 1;
            open(maze, rooms.between(room, next));
            open(maze, rooms.at(2 * next.0, 2 * next.1));
        }
        room = next;
    }
}

/// Wilson: from each room not yet in the maze, walks at random until the maze is reached, keeping
/// only the last way out of every room, which erases the loops, then carves that way. Every maze
/// on the rooms is equally likely.
fn wilson_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let mut open = |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, tracer, emit, needs_trace);
    };
    let index = |room: (usize, usize)| room.0 * rooms.cols + room.1;

    let mut joined = vec![false; rooms.rows * rooms.cols];
    joined[index((source.row / 2, source.col / 2))] = true;
    open(maze, source);
    let mut way_out = vec![(0, 0); joined.len()];
    let mut around = Vec::with_capacity(4);
    for start in 0..joined.len() {
        let start = (start / rooms.cols, start % rooms.cols);
        let mut room = start;
        while !joined[index(room)] {
            around.clear();
            around.extend(rooms.next_to(room.0, room.1));
            way_out[index(room)] = around[random.below(around.len())];
            room = way_out[index(room)];
        }
        let mut room = start;
        while !joined[index(room)] {
            joined[index(room)] = true;
            open(maze, rooms.at(2 * room.0, 2 * room.1));
            let next = way_out[index(room)];
            open(maze, rooms.between(room, next));
            room = next;
        }
    }
}

pub fn sidewinder(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    sidewinder_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn sidewinder_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    sidewinder_impl(maze, random, sources, &mut tracer, emit, true);
}

/// Row by row: carves runs eastwards and joins each run to the row above at one random room.
fn sidewinder_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let mut open = |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, tracer, emit, needs_trace);
    };

    for row in 0..rooms.rows {
        let mut first = 0;
        for col in 0..rooms.cols {
            open(maze, rooms.at(2 * row, 2 * col));
            let last = col + 1 == rooms.cols;
            if !last && (row == 0 || random.coin()) {
                open(maze, rooms.at(2 * row, 2 * col + 1));
            } else if row > 0 {
                let up = first + random.below(col - first + 1);
                open(maze, rooms.at(2 * row - 1, 2 * up));
                first = col + 1;
            }
        }
    }
}

pub fn recursive_division(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    recursive_division_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn recursive_division_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    recursive_division_impl(maze, random, sources, &mut tracer, emit, true);
}

/// Splits the grid in two with a wall that has one gap, then splits each half the same way.
/// Only the gaps and the single rooms are ever opened; whatever is left forms the walls.
fn recursive_division_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    // Areas still to split: first row and column of rooms, then how many of each.
    let mut areas = vec![(0, 0, rooms.rows, rooms.cols)];

    while let Some((row, col, height, width)) = areas.pop() {
        let opened = if height == 1 && width == 1 {
            rooms.at(2 * row, 2 * col)
        } else if height > width || (height == width && random.coin()) {
            let upper = 1 + random.below(height - 1);
            let gap = col + random.below(width);
            areas.push((row + upper, col, height - upper, width));
            areas.push((row, col, upper, width));
            rooms.at(2 * (row + upper) - 1, 2 * gap)
        } else {
            let left = 1 + random.below(width - 1);
            let gap = row + random.below(height);
            areas.push((row, col + left, height, width - left));
            areas.push((row, col, height, left));
            rooms.at(2 * gap, 2 * (col + left) - 1)
        };
        maze[opened] = OPEN;
        emit_step(opened, &parent, tracer, emit, needs_trace);
    }
}

pub fn kruskal(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    kruskal_impl(maze, random, sources, tracer, &mut noop, needs_trace);
}

pub fn kruskal_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    let mut tracer = None;
    kruskal_impl(maze, random, sources, &mut tracer, emit, true);
}

/// Kruskal: visits blocked cells in random order and opens one only when its open neighbours
/// all belong to different components, so merging never closes a loop. Regions that can only be
/// joined by closing a loop are removed afterwards.
fn kruskal_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));

    let (rows, cols) = (maze.rows(), maze.cols());
    let index = |node: Node| node.row * cols + node.col;
    let mut components = crate::maze::cycles::Components::new(rows * cols);
    let mut parent: HashMap<Node, Node> = HashMap::new();

    let mut open_cell = |maze: &mut Maze, node: Node, components: &mut crate::maze::cycles::Components| {
        let neighbours = node.neighbours_open(maze, &maze.unit_shape);
        let mut roots: Vec<usize> = neighbours.iter().map(|n| components.root(index(*n))).collect();
        roots.sort_unstable();
        let before = roots.len();
        roots.dedup();
        if roots.len() != before {
            return false;
        }
        maze[node] = OPEN;
        if let Some(anchor) = neighbours.first() {
            parent.insert(node, *anchor);
        }
        for neighbour in &neighbours {
            components.union(index(node), index(*neighbour));
        }
        emit_step(node, &parent, tracer, emit, needs_trace);
        true
    };

    // Rooms: a random maximal set of mutually non-adjacent cells, sources first. Every other
    // cell then acts as a potential passage between rooms.
    let all_cells = factory_cells(rows, cols);
    let mut rooms: Vec<Node> = sources.to_vec();
    let mut candidates: Vec<Node> = all_cells.iter().copied().filter(|n| maze[*n] == BLOCK).collect();
    random.shuffle(&mut candidates);
    rooms.extend(candidates);
    for node in rooms {
        if maze[node] == BLOCK && node.neighbours_open_iter(maze, &maze.unit_shape).next().is_none() {
            open_cell(maze, node, &mut components);
        }
    }

    let mut cells: Vec<Node> = all_cells.into_iter().filter(|node| maze[*node] == BLOCK).collect();
    random.shuffle(&mut cells);
    for node in cells {
        open_cell(maze, node, &mut components);
    }

    // Fragments that could only be joined by closing a loop are dropped so every open cell is
    // reachable from a source.
    let mut reachable: HashSet<Node> = sources.iter().copied().collect();
    let mut queue: VecDeque<Node> = sources.iter().copied().collect();
    while let Some(node) = queue.pop_front() {
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if reachable.insert(next) {
                queue.push_back(next);
            }
        }
    }
    for node in factory_cells(rows, cols) {
        if maze[node] == OPEN && !reachable.contains(&node) {
            maze[node] = BLOCK;
        }
    }

    // Pruning can leave the sources boxed in; extend from the open cells while staying acyclic.
    let mut frontier: Vec<Node> = factory_cells(rows, cols).into_iter().filter(|n| maze[*n] == OPEN).collect();
    random.shuffle(&mut frontier);
    while let Some(node) = frontier.pop() {
        let mut next: Vec<Node> = node.neighbours_block(maze, &maze.unit_shape);
        random.shuffle(&mut next);
        for candidate in next {
            if can_carve(maze, candidate) {
                maze[candidate] = OPEN;
                parent.insert(candidate, node);
                emit_step(candidate, &parent, tracer, emit, needs_trace);
                frontier.push(candidate);
            }
        }
    }
}

fn factory_cells(rows: usize, cols: usize) -> Vec<Node> {
    let factory = crate::maze::NodeFactory::new(rows, cols);
    (0..rows)
        .flat_map(|row| (0..cols).map(move |col| (row, col)))
        .filter_map(|(row, col)| factory.at(row, col))
        .collect()
}

pub fn a_star<T: DNodeWeighted>(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    tracer: &mut Option<Tracer>,
) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    a_star_impl::<T>(maze, random, sources, destination, heu, jumble_factor, tracer, &mut noop, needs_trace);
}

pub fn a_star_stream<T: DNodeWeighted>(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    destination: Node,
    heu: NodeHeuFn,
    jumble_factor: u32,
    emit: &mut dyn FnMut(Trace),
) {
    let mut tracer = None;
    a_star_impl::<T>(maze, random, sources, destination, heu, jumble_factor, &mut tracer, emit, true);
}

#[allow(clippy::too_many_arguments)]
fn a_star_impl<T: DNodeWeighted>(
    maze: &mut Maze,
    random: &mut Random,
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
        storage.push(T::new(*source, 0, randomized_priority(random, 0, heu(*source, destination), jumble_factor)));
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
                    randomized_priority(random, next_cost, heu(next, destination), jumble_factor),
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
        assert_eq!(randomized_priority(&mut Random::new(1), u32::MAX, 1, u32::MAX), u32::MAX);
        assert_eq!(randomized_priority(&mut Random::new(1), 100, 200, 0), 300);
    }

    #[test]
    fn bfs_and_dfs_open_source_and_collect_trace() {
        let mut maze_bfs = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut maze_dfs = maze_bfs.clone();
        let source = NodeFactory::new(5, 5).at(2, 2).unwrap();

        let mut trace_bfs = Some(vec![]);
        bfs(&mut maze_bfs, &mut Random::new(1), &[source], &mut trace_bfs);
        assert_eq!(maze_bfs[source], OPEN);
        assert!(!trace_bfs.unwrap().is_empty());

        let mut trace_dfs = Some(vec![]);
        dfs(&mut maze_dfs, &mut Random::new(1), &[source], &mut trace_dfs);
        assert_eq!(maze_dfs[source], OPEN);
        assert!(!trace_dfs.unwrap().is_empty());

        let mut maze_prim = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut trace_prim = Some(vec![]);
        prim(&mut maze_prim, &mut Random::new(1), &[source], &mut trace_prim);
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
        a_star::<DNodeWeightedForward>(
            &mut maze,
            &mut Random::new(1),
            &[source],
            destination,
            manhattan_heuristic,
            0,
            &mut trace,
        );
        assert_eq!(maze[source], OPEN);
        assert!(!trace.unwrap().is_empty());

        let mut maze_stream = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut steps = 0usize;
        let mut emit = |_| steps += 1;
        prim_stream(&mut maze_stream, &mut Random::new(1), &[source], &mut emit);
        assert!(steps > 0);

        let mut maze_beam = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut beam_steps = 0usize;
        let mut emit_beam = |_| beam_steps += 1;
        beam_search_stream(
            &mut maze_beam,
            &mut Random::new(1),
            &[source],
            destination,
            manhattan_heuristic,
            0,
            &mut emit_beam,
        );
        assert!(beam_steps > 0);
    }

    fn stats(maze: &Maze) -> (usize, usize, usize) {
        let cols = maze.cols();
        let mut components = crate::maze::cycles::Components::new(maze.rows() * cols);
        let (mut vertices, mut edges) = (0, 0);
        for row in 0..maze.rows() {
            for col in 0..cols {
                let node = NodeFactory::new(maze.rows(), cols).at(row, col).unwrap();
                if maze[node] != OPEN {
                    continue;
                }
                vertices += 1;
                for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
                    if node < next {
                        edges += 1;
                        components.union(row * cols + col, next.row * cols + next.col);
                    }
                }
            }
        }
        let mut roots = std::collections::HashSet::new();
        for row in 0..maze.rows() {
            for col in 0..cols {
                let node = NodeFactory::new(maze.rows(), cols).at(row, col).unwrap();
                if maze[node] == OPEN {
                    roots.insert(components.root(row * cols + col));
                }
            }
        }
        (vertices, edges, roots.len())
    }

    #[test]
    fn tree_style_generators_make_acyclic_mazes_on_every_shape() {
        type Generator = fn(&mut Maze, &mut Random, &[Node], &mut Option<Tracer>);
        let generators: [(&str, Generator); 3] =
            [("growing-tree", growing_tree), ("hunt-and-kill", hunt_and_kill), ("kruskal", kruskal)];
        for shape in UnitShape::ALL {
            for (name, generate) in generators {
                let mut maze = Maze::new(shape, 21, 21, BLOCK);
                let source = NodeFactory::new(21, 21).at(10, 10).unwrap();
                let mut trace = Some(vec![]);
                generate(&mut maze, &mut Random::new(1), &[source], &mut trace);
                assert_eq!(maze[source], OPEN, "{shape} {name}");
                assert!(!trace.unwrap().is_empty(), "{shape} {name}");
                let (vertices, edges, components) = stats(&maze);
                assert_eq!(edges + components, vertices, "{shape} {name}: not a forest");
                assert_eq!(components, 1, "{shape} {name}: disconnected");
                assert!(vertices > 5, "{shape} {name}: sparse ({vertices})");
            }
        }
    }

    #[test]
    fn tree_style_stream_variants_emit_steps() {
        type Generator = fn(&mut Maze, &mut Random, &[Node], &mut dyn FnMut(Trace));
        for generate in [growing_tree_stream as Generator, hunt_and_kill_stream, kruskal_stream] {
            let mut maze = Maze::new(UnitShape::Square, 9, 9, BLOCK);
            let mut steps = 0usize;
            generate(&mut maze, &mut Random::new(1), &[NodeFactory::new(9, 9).at(4, 4).unwrap()], &mut |_| steps += 1);
            assert!(steps > 0);
        }
    }
}
