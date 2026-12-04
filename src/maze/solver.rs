use super::helper::{
    emit_step, reconstruct_indexed_path, reconstruct_indexed_trace_path, reconstruct_path, trace_limit, validate,
};
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::structure::Maze;
use super::{NodeHeuFn, OPEN, Pop, Push, Rank, Trace, Tracer};
use crate::maze::node::{DNodeWeightedForward, Node};
use std::cmp::Reverse;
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
    weight: f32,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    weighted_traverse_impl(maze, source, destination, heu, weight, tracer, &mut noop, needs_trace)
}

fn weighted_traverse_emit(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    weight: f32,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    weighted_traverse_impl(maze, source, destination, heu, weight, tracer, emit, true)
}

#[allow(clippy::too_many_arguments)]
fn weighted_traverse_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    weight: f32,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let capacity = maze.rows() * maze.cols();
    // How strongly the heuristic counts against the cost so far.
    let estimate = |node: Node| (heu(node, destination) as f32 * weight) as u32;

    let mut storage: BinaryHeap<DNodeWeightedForward> = BinaryHeap::with_capacity(capacity);
    let mut distance = vec![u32::MAX; capacity];
    let mut parent = vec![None; capacity];

    distance[source.row * maze.cols() + source.col] = 0;
    storage.push(DNodeWeightedForward {
        node: source,
        cost: 0,
        heu_cost: estimate(source),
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
                    heu_cost: next_cost.saturating_add(estimate(next)),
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

/// Breadth-first search from both ends at once, which finds a shortest route.
pub fn bidirectional_bfs(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    bidirectional_bfs_impl(maze, source, destination, tracer, &mut noop, needs_trace)
}

pub fn bidirectional_bfs_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    bidirectional_bfs_impl(maze, source, destination, &mut tracer, emit, true)
}

/// One of the two searches of [`bidirectional_bfs`].
struct Side {
    parent: Vec<Option<Node>>,
    /// Steps from this side's end; `usize::MAX` where it has not been.
    distance: Vec<usize>,
    /// The cells to expand next, all equally far away.
    layer: Vec<Node>,
}

impl Side {
    fn new(start: Node, cells: usize, cols: usize) -> Self {
        let mut distance = vec![usize::MAX; cells];
        distance[start.row * cols + start.col] = 0;
        Self {
            parent: vec![None; cells],
            distance,
            layer: vec![start],
        }
    }
}

/// Expands whole layers, always from the side with fewer cells waiting. Every meeting found in
/// a layer is compared, because the first one need not give the shortest route.
fn bidirectional_bfs_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let cells = maze.rows() * cols;
    let index = |node: Node| node.row * cols + node.col;
    let mut sides = [Side::new(source, cells, cols), Side::new(destination, cells, cols)];

    if source == destination {
        emit_indexed_step(source, &sides[0].parent, cols, tracer, emit, needs_trace);
        return vec![source];
    }

    while sides.iter().all(|side| !side.layer.is_empty()) {
        let turn = usize::from(sides[1].layer.len() < sides[0].layer.len());
        let [first, second] = &mut sides;
        let (side, other) = if turn == 0 { (first, second) } else { (second, first) };
        // Length, then the cells either side of the meeting: this side's and the other's.
        let mut meeting: Option<(usize, Node, Node)> = None;
        let mut next_layer = Vec::new();

        for current in std::mem::take(&mut side.layer) {
            emit_indexed_step(current, &side.parent, cols, tracer, emit, needs_trace);
            let steps = side.distance[index(current)] + 1;
            for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
                let across = other.distance[index(next)];
                if across != usize::MAX && meeting.is_none_or(|(best, ..)| steps + across < best) {
                    meeting = Some((steps + across, current, next));
                }
                if side.distance[index(next)] == usize::MAX {
                    side.distance[index(next)] = steps;
                    side.parent[index(next)] = Some(current);
                    next_layer.push(next);
                }
            }
        }
        side.layer = next_layer;

        if let Some((_, here, there)) = meeting {
            let (forward, backward) = if turn == 0 { (here, there) } else { (there, here) };
            let mut path = reconstruct_indexed_path(forward, &sides[0].parent, cols);
            let mut rest = reconstruct_indexed_path(backward, &sides[1].parent, cols);
            rest.reverse();
            path.append(&mut rest);
            return path;
        }
    }

    Vec::new()
}

/// A* from both ends at once.
pub fn bidirectional_a_star(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    bidirectional_a_star_impl(maze, source, destination, heu, tracer, &mut noop, needs_trace)
}

pub fn bidirectional_a_star_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    bidirectional_a_star_impl(maze, source, destination, heu, &mut tracer, emit, true)
}

/// One of the two searches of [`bidirectional_a_star`].
struct WeightedSide {
    open: BinaryHeap<Reverse<(i64, Node, u32)>>,
    distance: Vec<u32>,
    parent: Vec<Option<Node>>,
}

/// Both searches order cells by the cost so far plus half the difference of the estimates to
/// the two ends, so their priorities can be added: once the two smallest together reach twice
/// the best meeting, nothing cheaper is left. This needs a heuristic that never drops by more
/// than the step taken; with others the route may not be the cheapest.
#[allow(clippy::too_many_arguments)]
fn bidirectional_a_star_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let cells = maze.rows() * cols;
    let index = |node: Node| node.row * cols + node.col;
    // Twice the priority, to stay in whole numbers.
    let key = |side: usize, node: Node, cost: u32| {
        let towards = i64::from(heu(node, destination)) - i64::from(heu(source, node));
        2 * i64::from(cost) + if side == 0 { towards } else { -towards }
    };
    let mut sides = [source, destination].map(|_| WeightedSide {
        open: BinaryHeap::new(),
        distance: vec![u32::MAX; cells],
        parent: vec![None; cells],
    });
    for (side, start) in [source, destination].into_iter().enumerate() {
        sides[side].distance[index(start)] = 0;
        sides[side].open.push(Reverse((key(side, start, 0), start, 0)));
    }

    if source == destination {
        emit_indexed_step(source, &sides[0].parent, cols, tracer, emit, needs_trace);
        return vec![source];
    }

    // The cheapest route found so far and the cell where its halves meet.
    let mut best: Option<(u32, Node)> = None;
    while let (Some(&Reverse((first, ..))), Some(&Reverse((second, ..)))) = (sides[0].open.peek(), sides[1].open.peek())
    {
        if best.is_some_and(|(cost, _)| first + second >= 2 * i64::from(cost)) {
            break;
        }
        let turn = usize::from(sides[1].open.len() < sides[0].open.len());
        let Some(Reverse((_, current, cost))) = sides[turn].open.pop() else {
            break;
        };
        if cost != sides[turn].distance[index(current)] {
            continue;
        }
        emit_indexed_step(current, &sides[turn].parent, cols, tracer, emit, needs_trace);

        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            // Costs are for entering a cell, so the backward search pays for the cell it leaves.
            let entered = if turn == 0 { next } else { current };
            let next_cost = cost.saturating_add(HEURISTIC_SCALE.saturating_mul(maze.cost(entered)));
            if next_cost >= sides[turn].distance[index(next)] {
                continue;
            }
            sides[turn].distance[index(next)] = next_cost;
            sides[turn].parent[index(next)] = Some(current);
            sides[turn].open.push(Reverse((key(turn, next, next_cost), next, next_cost)));
            let across = sides[1 - turn].distance[index(next)];
            if across != u32::MAX && best.is_none_or(|(cost, _)| next_cost.saturating_add(across) < cost) {
                best = Some((next_cost.saturating_add(across), next));
            }
        }
    }

    let Some((_, meeting)) = best else {
        return Vec::new();
    };
    let mut path = reconstruct_indexed_path(meeting, &sides[0].parent, cols);
    let mut rest = reconstruct_indexed_path(meeting, &sides[1].parent, cols);
    rest.pop();
    rest.reverse();
    path.append(&mut rest);
    path
}

/// Trémaux's method: walk on, marking where you have been, and step back when there is nothing
/// new to try. Unlike following a wall, it copes with loops.
pub fn tremaux(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    tremaux_impl(maze, source, destination, tracer, &mut noop, needs_trace)
}

pub fn tremaux_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let mut tracer = None;
    tremaux_impl(maze, source, destination, &mut tracer, emit, true)
}

/// Every step is one move of the walker, including the moves back.
fn tremaux_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let mut marked = vec![false; maze.rows() * cols];
    marked[source.row * cols + source.col] = true;
    let mut path = vec![source];

    while let Some(&current) = path.last() {
        wall_follower_step(&path, tracer, emit, needs_trace);
        if current == destination {
            break;
        }
        let fresh = current
            .neighbours_open_iter(maze, &maze.unit_shape)
            .find(|next| !marked[next.row * cols + next.col]);
        match fresh {
            Some(next) => {
                marked[next.row * cols + next.col] = true;
                path.push(next);
            }
            None => {
                path.pop();
            }
        }
    }

    path
}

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
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    flood_fill_impl(maze, source, destination, tracer, &mut noop, needs_trace)
}

pub fn flood_fill_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let mut tracer = None;
    flood_fill_impl(maze, source, destination, &mut tracer, emit, true)
}

/// Every step is one move of the walker. It sees only the cells next to it. The route returned
/// is the walk with its loops cut out, which need not be shortest.
fn flood_fill_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let mut distances = Distances::new(maze, destination);
    let mut current = source;
    let mut path = vec![source];
    let mut position: HashMap<Node, usize> = HashMap::from([(source, 0)]);
    wall_follower_step(&path, tracer, emit, needs_trace);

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
        wall_follower_step(&path, tracer, emit, needs_trace);
    }
    path
}

/// How many cells [`ida_star`] may visit before it gives up.
const IDA_STEP_LIMIT: usize = 100_000;

/// Iterative deepening A*: depth-first searches with a growing cost limit. It remembers little
/// but repeats much work, above all with loops, so it gives up (an empty path) after
/// 100,000 steps.
pub fn ida_star(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    ida_star_impl(maze, source, destination, heu, tracer, &mut noop, needs_trace)
}

pub fn ida_star_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    ida_star_impl(maze, source, destination, heu, &mut tracer, emit, true)
}

#[allow(clippy::too_many_arguments)]
fn ida_star_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut on_path = vec![false; maze.rows() * cols];
    let mut path: Vec<Node> = Vec::new();
    let mut limit = heu(source, destination);
    let mut steps = 0;

    loop {
        // The smallest estimate that went over the limit becomes the next limit.
        let mut over = u32::MAX;
        // Cells still to try, each with the length of the path leading to it and its cost.
        let mut pending = vec![(source, 0, 0u32)];
        while let Some((current, depth, cost)) = pending.pop() {
            for dropped in path.drain(depth..) {
                on_path[index(dropped)] = false;
            }
            path.push(current);
            on_path[index(current)] = true;
            steps += 1;
            if steps > IDA_STEP_LIMIT {
                return Vec::new();
            }
            wall_follower_step(&path, tracer, emit, needs_trace);
            if current == destination {
                return path;
            }
            let first = pending.len();
            for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
                if on_path[index(next)] {
                    continue;
                }
                let next_cost = cost.saturating_add(HEURISTIC_SCALE.saturating_mul(maze.cost(next)));
                let estimate = next_cost.saturating_add(heu(next, destination));
                if estimate > limit {
                    over = over.min(estimate);
                } else {
                    pending.push((next, depth + 1, next_cost));
                }
            }
            // Try them in neighbour order.
            pending[first..].reverse();
        }
        for dropped in path.drain(..) {
            on_path[index(dropped)] = false;
        }
        if over == u32::MAX {
            return Vec::new();
        }
        limit = over;
    }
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

pub(crate) fn wall_follower_step(
    path: &[Node],
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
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
    wall_follower_impl(maze, source, destination, Hand::Right, tracer, &mut noop, needs_trace)
}

pub fn wall_follower_stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
    let mut tracer = None;
    wall_follower_impl(maze, source, destination, Hand::Right, &mut tracer, emit, true)
}

pub fn left_wall_follower(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    wall_follower_impl(maze, source, destination, Hand::Left, tracer, &mut noop, needs_trace)
}

pub fn left_wall_follower_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    wall_follower_impl(maze, source, destination, Hand::Left, &mut tracer, emit, true)
}

/// Which wall a follower keeps to.
#[derive(Clone, Copy)]
enum Hand {
    Right,
    Left,
}

/// Wall follower using each cell's neighbour order as its rotation. It always
/// finishes on loop-free mazes; with loops it can circle forever around an island, in which
/// case it gives up (empty path) when a (cell, heading) state repeats.
#[allow(clippy::too_many_arguments)]
fn wall_follower_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    hand: Hand,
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
            .map(|step| match hand {
                Hand::Right => ring[(start + ring.len() - step % ring.len()) % ring.len()],
                Hand::Left => ring[(start + step) % ring.len()],
            })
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
    weighted_traverse(maze, source, destination, heu, 1.0, tracer)
}

pub fn a_star_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    weighted_traverse_emit(maze, source, destination, heu, 1.0, &mut tracer, emit)
}

/// A* with the heuristic counted `weight` times. A weight above 1 usually visits fewer cells;
/// if the heuristic never overestimates, the route costs at most `weight` times the cheapest.
pub fn weighted_a_star(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    weight: f32,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    weighted_traverse(maze, source, destination, heu, weight, tracer)
}

pub fn weighted_a_star_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    weight: f32,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    weighted_traverse_emit(maze, source, destination, heu, weight, &mut tracer, emit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::NodeHeuFn;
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
                for row in maze.data.iter_mut().take(8) {
                    for cell in row.iter_mut().take(8) {
                        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                        if random >> 61 < 2 {
                            *cell = BLOCK;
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
                    ("both-ends", bidirectional_bfs(&maze, source, destination, &mut None)),
                    ("weight 1", weighted_a_star(&maze, source, destination, dijkstra_heuristic, 1.0, &mut None)),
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
    fn bidirectional_bfs_matches_bfs_between_every_pair_and_streams_alike() {
        for shape in UnitShape::ALL {
            let mut maze = Maze::new(shape, 6, 6, OPEN);
            for (row, col) in [(1, 1), (1, 2), (2, 4), (3, 1), (4, 3)] {
                maze.data[row][col] = BLOCK;
            }
            let factory = NodeFactory::new(6, 6);
            let open: Vec<Node> = (0..36)
                .filter_map(|i| factory.at(i / 6, i % 6))
                .filter(|&node| maze[node] == OPEN)
                .collect();
            for &source in &open {
                for &destination in &open {
                    let path = bidirectional_bfs(&maze, source, destination, &mut None);
                    let expected = reference_distance(&maze, source, destination).map_or(0, |d| d + 1);
                    assert_eq!(path.len(), expected, "{shape} {source:?} {destination:?}");
                    if expected > 0 {
                        assert_eq!((path[0], path[expected - 1]), (source, destination));
                    }
                    assert!(
                        path.windows(2)
                            .all(|pair| pair[0].neighbours_open_iter(&maze, &shape).any(|n| n == pair[1]))
                    );
                    let mut tracer = Some(Vec::new());
                    bidirectional_bfs(&maze, source, destination, &mut tracer);
                    let mut streamed = Vec::new();
                    let route = bidirectional_bfs_stream(&maze, source, destination, &mut |s| streamed.push(s));
                    assert_eq!((route, Some(streamed)), (path, tracer));
                }
            }
        }
    }

    #[test]
    fn weighted_a_star_stays_within_its_weight_and_visits_less() {
        let maze = open_grid(20, 20);
        let factory = NodeFactory::new(20, 20);
        let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(19, 19).unwrap());
        let run = |weight| {
            let mut steps = 0;
            let path = weighted_a_star_stream(&maze, source, destination, manhattan_heuristic, weight, &mut |_| {
                steps += 1;
            });
            (path.len() - 1, steps)
        };
        let (exact, exact_steps) = run(1.0);
        let (fast, fast_steps) = run(3.0);
        assert_eq!(exact, 38);
        assert!(fast <= 3 * exact);
        assert!(fast_steps < exact_steps, "{fast_steps} {exact_steps}");

        // Mud around a longer clear way: the bound is on cost, not on cells.
        let mut rough = open_grid(5, 5);
        for col in 1..4 {
            rough.set_terrain(0, col, crate::maze::Terrain::Water);
        }
        let end = NodeFactory::new(5, 5).at(0, 4).unwrap();
        let cost = |path: Vec<Node>| path.iter().skip(1).map(|&node| rough.cost(node)).sum::<u32>();
        let from = NodeFactory::new(5, 5).at(0, 0).unwrap();
        let cheapest = cost(a_star(&rough, from, end, dijkstra_heuristic, &mut None));
        assert!(cost(weighted_a_star(&rough, from, end, manhattan_heuristic, 2.0, &mut None)) <= 2 * cheapest);
    }

    #[test]
    fn weighted_a_star_keeps_its_bound_and_streams_alike_on_every_shape() {
        let factory = NodeFactory::new(9, 9);
        let source = factory.at(0, 0).unwrap();
        for shape in UnitShape::ALL {
            // Only pairs that never overestimate carry the bound.
            let mut heuristics: Vec<NodeHeuFn> = vec![dijkstra_heuristic];
            match shape.to_string().as_str() {
                "square" | "octagon" => heuristics.extend([manhattan_heuristic as NodeHeuFn, hex_heuristic]),
                "hexagon" | "brick" => heuristics.push(hex_heuristic),
                _ => {}
            }
            for seed in 0..60 {
                let maze = rough_grid(shape, seed);
                for destination in [factory.at(8, 8).unwrap(), source] {
                    let cheapest = a_star(&maze, source, destination, dijkstra_heuristic, &mut None);
                    for &heu in &heuristics {
                        for weight in [1.0, 2.0, 10.0] {
                            let case = format!("{shape} seed {seed} weight {weight}");
                            let mut tracer = Some(Vec::new());
                            let path = weighted_a_star(&maze, source, destination, heu, weight, &mut tracer);
                            let mut streamed = Vec::new();
                            let again = weighted_a_star_stream(&maze, source, destination, heu, weight, &mut |step| {
                                streamed.push(step)
                            });
                            assert_eq!((again, Some(streamed)), (path.clone(), tracer), "{case}");

                            assert_eq!(path.is_empty(), cheapest.is_empty(), "{case}");
                            if path.is_empty() {
                                continue;
                            }
                            assert_route(&maze, &path, source, destination);
                            let bound = weight * cost_of(&maze, &cheapest) as f32;
                            assert!(cost_of(&maze, &path) as f32 <= bound, "{case}");
                        }
                    }
                }
            }
        }
    }

    /// A grid with some cells blocked and some costly, differing by `seed`.
    fn rough_grid(shape: UnitShape, seed: u32) -> Maze {
        let mut random = crate::maze::Random::new(seed);
        let mut maze = Maze::new(shape, 9, 9, OPEN);
        for row in 0..9 {
            for col in 0..9 {
                match random.below(10) {
                    0..=2 => maze.data[row][col] = BLOCK,
                    3 => maze.set_terrain(row, col, crate::maze::Terrain::Mud),
                    4 => maze.set_terrain(row, col, crate::maze::Terrain::Water),
                    _ => {}
                }
            }
        }
        maze.data[0][0] = OPEN;
        maze.data[8][8] = OPEN;
        maze
    }

    fn cost_of(maze: &Maze, path: &[Node]) -> u32 {
        path.iter().skip(1).map(|&node| maze.cost(node)).sum()
    }

    fn assert_route(maze: &Maze, path: &[Node], source: Node, destination: Node) {
        assert_eq!((path.first(), path.last()), (Some(&source), Some(&destination)));
        assert!(
            path.windows(2)
                .all(|pair| { pair[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == pair[1]) })
        );
    }

    #[test]
    fn bidirectional_a_star_costs_the_same_as_dijkstra_with_and_without_terrain() {
        let factory = NodeFactory::new(9, 9);
        let source = factory.at(0, 0).unwrap();
        for shape in UnitShape::ALL {
            let mut heuristics: Vec<NodeHeuFn> = vec![dijkstra_heuristic];
            match shape {
                UnitShape::Square => heuristics.push(manhattan_heuristic),
                UnitShape::Hexagon => heuristics.push(hex_heuristic),
                _ => {}
            }
            for seed in 0..60 {
                let maze = rough_grid(shape, seed);
                for destination in [factory.at(8, 8).unwrap(), factory.at(0, 0).unwrap()] {
                    let cheapest = a_star(&maze, source, destination, dijkstra_heuristic, &mut None);
                    for &heu in &heuristics {
                        let path = bidirectional_a_star(&maze, source, destination, heu, &mut None);
                        assert_eq!(path.is_empty(), cheapest.is_empty(), "{shape} {seed}");
                        if path.is_empty() {
                            continue;
                        }
                        assert_route(&maze, &path, source, destination);
                        assert_eq!(cost_of(&maze, &path), cost_of(&maze, &cheapest), "{shape} {seed}");
                        let mut streamed = 0;
                        let again =
                            bidirectional_a_star_stream(&maze, source, destination, heu, &mut |_| streamed += 1);
                        assert_eq!(again, path);
                        assert!(streamed > 0);
                    }
                }
            }
        }
    }

    #[test]
    fn tremaux_finds_a_route_wherever_there_is_one() {
        let factory = NodeFactory::new(9, 9);
        let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(8, 8).unwrap());
        for shape in UnitShape::ALL {
            for seed in 0..60 {
                let maze = rough_grid(shape, seed);
                let reachable = reference_distance(&maze, source, destination).is_some();
                let mut tracer = Some(Vec::new());
                let path = tremaux(&maze, source, destination, &mut tracer);
                assert_eq!(!path.is_empty(), reachable, "{shape} {seed}");
                if reachable {
                    assert_route(&maze, &path, source, destination);
                }
                let mut streamed = Vec::new();
                tremaux_stream(&maze, source, destination, &mut |step| streamed.push(step));
                assert_eq!(Some(streamed), tracer);
            }
        }
    }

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

    #[test]
    fn flood_fill_walks_to_the_destination_wherever_there_is_a_route() {
        let factory = NodeFactory::new(9, 9);
        let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(8, 8).unwrap());
        for shape in UnitShape::ALL {
            for seed in 0..60 {
                let maze = rough_grid(shape, seed);
                let reachable = reference_distance(&maze, source, destination).is_some();
                let mut tracer = Some(Vec::new());
                let path = flood_fill(&maze, source, destination, &mut tracer);
                assert_eq!(!path.is_empty(), reachable, "{shape} {seed}");
                if reachable {
                    assert_route(&maze, &path, source, destination);
                }
                let mut streamed = Vec::new();
                flood_fill_stream(&maze, source, destination, &mut |step| streamed.push(step));
                assert_eq!(Some(streamed), tracer);
            }
        }
    }

    #[test]
    fn ida_star_is_cheapest_on_trees_and_gives_up_rather_than_running_on() {
        let factory = NodeFactory::new(15, 15);
        let source = factory.at(7, 7).unwrap();
        for shape in UnitShape::ALL {
            let mut maze = Maze::new(shape, 15, 15, BLOCK);
            crate::maze::generator::dfs(&mut maze, &mut crate::maze::Random::new(3), &[source], &mut None);
            for destination in (0..225).filter_map(|i| factory.at(i / 15, i % 15)).step_by(7) {
                if maze[destination] != OPEN {
                    continue;
                }
                let path = ida_star(&maze, source, destination, dijkstra_heuristic, &mut None);
                let expected = reference_distance(&maze, source, destination).map_or(0, |d| d + 1);
                assert_eq!(path.len(), expected, "{shape} {destination:?}");
                let mut steps = 0;
                let streamed = ida_star_stream(&maze, source, destination, dijkstra_heuristic, &mut |_| steps += 1);
                assert_eq!(streamed, path);
                assert!(steps > 0);
            }
        }

        // An open grid has far too many routes to try with no heuristic to cut them off.
        let open = open_grid(30, 30);
        let factory = NodeFactory::new(30, 30);
        let (from, to) = (factory.at(0, 0).unwrap(), factory.at(29, 29).unwrap());
        let mut steps = 0;
        let path = ida_star_stream(&open, from, to, dijkstra_heuristic, &mut |_| steps += 1);
        assert!(path.is_empty());
        assert_eq!(steps, IDA_STEP_LIMIT);
    }

    #[test]
    fn the_left_hand_follower_takes_the_other_way_round() {
        // A ring around one blocked cell, crossed from one side to the other.
        let mut maze = open_grid(3, 3);
        maze.data[1][1] = BLOCK;
        let factory = NodeFactory::new(3, 3);
        let (source, destination) = (factory.at(1, 0).unwrap(), factory.at(1, 2).unwrap());
        let right = wall_follower(&maze, source, destination, &mut None);
        let left = left_wall_follower(&maze, source, destination, &mut None);
        assert_route(&maze, &right, source, destination);
        assert_route(&maze, &left, source, destination);
        assert_ne!(left, right);
        let mut steps = 0;
        let streamed = left_wall_follower_stream(&maze, source, destination, &mut |_| steps += 1);
        assert_eq!(streamed, left);
        assert!(steps > 0);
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
