//! Solvers that look at the whole maze: filling away what no route needs, flooding for every
//! shortest route, and fringe search.

use super::helper::{emit_step, reconstruct_path, validate};
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::types::{Rank, Trace, Tracer};
use super::{Maze, Node, NodeHeuFn};
use std::collections::{HashMap, VecDeque};

/// The open cells that can be reached, and a way to report one being filled in.
struct Filling<'a> {
    maze: &'a Maze,
    source: Node,
    destination: Node,
    /// Cells reached from the source, in the order found.
    order: Vec<Node>,
    open: Vec<bool>,
}

impl<'a> Filling<'a> {
    fn new(maze: &'a Maze, source: Node, destination: Node) -> Self {
        let mut open = vec![false; maze.rows() * maze.cols()];
        open[source.row * maze.cols() + source.col] = true;
        let mut order = vec![source];
        let mut cursor = 0;
        while cursor < order.len() {
            for next in order[cursor].neighbours_open_iter(maze, &maze.unit_shape) {
                if !std::mem::replace(&mut open[next.row * maze.cols() + next.col], true) {
                    order.push(next);
                }
            }
            cursor += 1;
        }
        Self {
            maze,
            source,
            destination,
            order,
            open,
        }
    }

    fn index(&self, node: Node) -> usize {
        node.row * self.maze.cols() + node.col
    }

    fn is_open(&self, node: Node) -> bool {
        self.open[self.index(node)]
    }

    fn ways(&self, node: Node) -> impl Iterator<Item = Node> + '_ {
        node.neighbours_open_iter(self.maze, &self.maze.unit_shape)
            .filter(|&next| self.is_open(next))
    }

    fn is_end(&self, node: Node) -> bool {
        node == self.source || node == self.destination
    }

    fn fill(&mut self, node: Node, tracer: &mut Option<Tracer>, emit: &mut dyn FnMut(Trace), needs_trace: bool) {
        let at = self.index(node);
        self.open[at] = false;
        if needs_trace {
            let step = Trace::from([(node, Rank::MAX)]);
            if let Some(tracer) = tracer {
                tracer.push(step.clone());
            }
            emit(step);
        }
    }

    /// A shortest route through the cells still open.
    fn route(&self) -> Vec<Node> {
        let mut parent = HashMap::new();
        let mut queue = VecDeque::from([self.source]);
        while let Some(node) = queue.pop_front() {
            if node == self.destination {
                return reconstruct_path(node, &parent);
            }
            for next in self.ways(node) {
                if next != self.source && !parent.contains_key(&next) {
                    parent.insert(next, node);
                    queue.push_back(next);
                }
            }
        }
        Vec::new()
    }

    /// Fills dead ends until none is left, then every corridor that leaves a junction and comes
    /// straight back to it, until neither is found.
    fn culs_de_sac(&mut self, tracer: &mut Option<Tracer>, emit: &mut dyn FnMut(Trace), needs_trace: bool) {
        loop {
            let mut changed = false;
            let mut ends: VecDeque<Node> = self.order.iter().copied().filter(|&n| self.is_open(n)).collect();
            while let Some(node) = ends.pop_front() {
                if self.is_open(node) && !self.is_end(node) && self.ways(node).count() <= 1 {
                    ends.extend(self.ways(node));
                    self.fill(node, tracer, emit, needs_trace);
                    changed = true;
                }
            }
            for at in 0..self.order.len() {
                let junction = self.order[at];
                if !self.is_open(junction) || (!self.is_end(junction) && self.ways(junction).count() < 3) {
                    continue;
                }
                let starts: Vec<Node> = self.ways(junction).collect();
                for start in starts {
                    let mut corridor = vec![];
                    let (mut previous, mut node) = (junction, start);
                    while self.is_open(node) && !self.is_end(node) && self.ways(node).count() == 2 {
                        let Some(next) = self.ways(node).find(|&next| next != previous) else {
                            break;
                        };
                        corridor.push(node);
                        (previous, node) = (node, next);
                    }
                    if node == junction && !corridor.is_empty() {
                        for cell in corridor {
                            self.fill(cell, tracer, emit, needs_trace);
                        }
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
    }

    /// Which cells lie on some route from the source to the destination that repeats no cell:
    /// the cells that cannot be separated from a link between the two ends by removing any one
    /// cell. The destination must be reachable.
    fn on_some_route(&self) -> Vec<bool> {
        let mut keep = vec![false; self.open.len()];
        keep[self.index(self.source)] = true;
        if self.source == self.destination {
            return keep;
        }
        // Depth first from the source, taking the destination first as if they were linked.
        let mut found = vec![usize::MAX; self.open.len()];
        let mut low = vec![usize::MAX; self.open.len()];
        let (start, first) = (self.index(self.source), self.index(self.destination));
        found[start] = 0;
        found[first] = 1;
        low[first] = 1;
        let mut tree: Vec<(Node, Node)> = vec![];
        let ways = |node| self.ways(node).collect::<Vec<_>>();
        let mut stack = vec![(self.destination, self.source, ways(self.destination))];
        let mut count = 2;
        while let Some((node, parent, left)) = stack.last_mut() {
            let (node, parent) = (*node, *parent);
            let at = self.index(node);
            match left.pop() {
                Some(next) if next != parent => {
                    let to = self.index(next);
                    if found[to] == usize::MAX {
                        found[to] = count;
                        low[to] = count;
                        count += 1;
                        tree.push((next, node));
                        stack.push((next, node, ways(next)));
                    } else {
                        low[at] = low[at].min(found[to]);
                    }
                }
                Some(_) => {}
                None => {
                    stack.pop();
                    if parent != self.source {
                        let above = self.index(parent);
                        low[above] = low[above].min(low[at]);
                    }
                }
            }
        }
        keep[first] = true;
        // In the order found, so a parent is always decided before its children.
        for (child, parent) in tree {
            let (child, parent) = (self.index(child), self.index(parent));
            keep[child] = keep[parent] && low[child] < found[parent];
        }
        keep
    }
}

macro_rules! filler {
    ($plain:ident, $stream:ident, $implementation:ident) => {
        pub fn $plain(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
            let needs_trace = tracer.is_some();
            let mut noop = |_| {};
            $implementation(maze, source, destination, tracer, &mut noop, needs_trace)
        }

        pub fn $stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
            let mut tracer = None;
            $implementation(maze, source, destination, &mut tracer, emit, true)
        }
    };
}

filler!(cul_de_sac_filling, cul_de_sac_filling_stream, cul_de_sac_impl);
filler!(blind_alley_filling, blind_alley_filling_stream, blind_alley_impl);
filler!(flood_all_shortest, flood_all_shortest_stream, flood_impl);

fn cul_de_sac_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);
    let mut filling = Filling::new(maze, source, destination);
    if !filling.is_open(destination) {
        return Vec::new();
    }
    filling.culs_de_sac(tracer, emit, needs_trace);
    filling.route()
}

fn blind_alley_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);
    let mut filling = Filling::new(maze, source, destination);
    if !filling.is_open(destination) {
        return Vec::new();
    }
    let keep = filling.on_some_route();
    for at in (0..filling.order.len()).rev() {
        let node = filling.order[at];
        if !keep[filling.index(node)] {
            filling.fill(node, tracer, emit, needs_trace);
        }
    }
    filling.route()
}

/// Steps from `from` to every cell, as far as the layer that holds `until`.
fn flood(maze: &Maze, from: Node, until: Node, mut reached: impl FnMut(Node, &HashMap<Node, Node>)) -> Vec<usize> {
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut distance = vec![usize::MAX; maze.rows() * cols];
    distance[index(from)] = 0;
    let mut parent = HashMap::new();
    let mut queue = VecDeque::from([from]);
    reached(from, &parent);
    while let Some(node) = queue.pop_front() {
        let next_distance = distance[index(node)] + 1;
        if next_distance > distance[index(until)] {
            break;
        }
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if distance[index(next)] == usize::MAX {
                distance[index(next)] = next_distance;
                parent.insert(next, node);
                reached(next, &parent);
                queue.push_back(next);
            }
        }
    }
    distance
}

/// Every cell that some shortest route in steps goes through; none when there is no route.
pub fn shortest_cells(maze: &Maze, source: Node, destination: Node) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let to = flood(maze, destination, source, |_, _| {});
    if to[index(source)] == usize::MAX {
        return Vec::new();
    }
    // Walk down the distances from the source: every cell met leads to the destination.
    let mut cells = vec![source];
    let mut added = vec![false; to.len()];
    let mut cursor = 0;
    while cursor < cells.len() {
        let node = cells[cursor];
        cursor += 1;
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if to[index(next)] != usize::MAX
                && to[index(next)] + 1 == to[index(node)]
                && !std::mem::replace(&mut added[index(next)], true)
            {
                cells.push(next);
            }
        }
    }
    cells
}

/// Floods from the destination until the source is reached, then goes down the distances.
fn flood_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let to = flood(maze, destination, source, |node, parent| {
        emit_step(node, parent, tracer, emit, needs_trace);
    });
    if to[source.row * cols + source.col] == usize::MAX {
        return Vec::new();
    }
    let mut path = vec![source];
    let mut node = source;
    while node != destination {
        let here = to[node.row * cols + node.col];
        let Some(next) = node
            .neighbours_open_iter(maze, &maze.unit_shape)
            .find(|next| to[next.row * cols + next.col] == here - 1)
        else {
            return Vec::new();
        };
        node = next;
        path.push(node);
    }
    path
}

pub fn fringe_search(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    fringe_impl(maze, source, destination, heu, tracer, &mut noop, needs_trace)
}

pub fn fringe_search_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let mut tracer = None;
    fringe_impl(maze, source, destination, heu, &mut tracer, emit, true)
}

/// Fringe search: goes through a list of cells depth first, up to a limit on the estimated total
/// cost, putting off those over it for the next round. Unlike `ida-star` it remembers costs.
fn fringe_impl(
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
    let mut cost = vec![u32::MAX; maze.rows() * cols];
    cost[index(source)] = 0;
    let mut parent = HashMap::new();
    let mut now = vec![(source, 0)];
    let mut later = vec![];
    let mut limit = heu(source, destination);
    loop {
        // The smallest estimate over the limit becomes the next limit.
        let mut over = u32::MAX;
        while let Some((node, so_far)) = now.pop() {
            // A cheaper way here has replaced this entry.
            if so_far != cost[index(node)] {
                continue;
            }
            let estimate = so_far.saturating_add(heu(node, destination));
            if estimate > limit {
                over = over.min(estimate);
                later.push((node, so_far));
                continue;
            }
            emit_step(node, &parent, tracer, emit, needs_trace);
            if node == destination {
                return reconstruct_path(node, &parent);
            }
            let first = now.len();
            for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
                let total = so_far.saturating_add(HEURISTIC_SCALE.saturating_mul(maze.cost(next)));
                if total < cost[index(next)] {
                    cost[index(next)] = total;
                    parent.insert(next, node);
                    now.push((next, total));
                }
            }
            // Taken from the end, so this keeps neighbour order.
            now[first..].reverse();
        }
        if later.is_empty() {
            return Vec::new();
        }
        limit = over;
        later.reverse();
        std::mem::swap(&mut now, &mut later);
    }
}
