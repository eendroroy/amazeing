//! Searches led by a heuristic towards the destination.

use super::{wall_follower_step, weighted_traverse_impl};
use crate::maze::NodeHeuFn;
use crate::maze::helper::{emit_indexed_step, emit_step, reconstruct_indexed_path, reconstruct_path, validate};
use crate::maze::heuristics::Estimate;
use crate::maze::heuristics::SCALE as HEURISTIC_SCALE;
use crate::maze::node::{DNodeWeightedForward, Node};
use crate::maze::steps::{Emitter, streamed, traced};
use crate::maze::structure::Maze;
use crate::maze::types::{Trace, Tracer};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

forms!(
    /// A* from both ends at once.
    bidirectional_a_star,
    bidirectional_a_star_stream,
    bidirectional_a_star_impl,
    heuristic
);
forms!(
    /// Iterative deepening A*: depth-first searches with a growing cost limit. It remembers little
    /// but repeats much work, above all with loops, so it gives up (an empty path) after
    /// 100,000 steps.
    ida_star,
    ida_star_stream,
    ida_star_impl,
    heuristic
);
forms!(beam_search, beam_search_stream, beam_search_impl, heuristic);
forms!(greedy_best_first, greedy_best_first_stream, greedy_best_first_impl, heuristic);
forms!(a_star, a_star_stream, (heu: NodeHeuFn) => weighted_traverse_impl(&heu.into(), 1.0));
forms!(
    /// [`a_star`] with an estimate made for the maze, such as `Heuristic::Auto.estimate(&maze)` or
    /// `Heuristic::Landmarks.estimate(&maze)`.
    a_star_estimated, a_star_estimated_stream, (heu: &Estimate) => weighted_traverse_impl(heu, 1.0)
);
forms!(
    /// A* with the heuristic counted `weight` times. A weight above 1 usually visits fewer cells;
    /// if the heuristic never overestimates, the route costs at most `weight` times the cheapest.
    weighted_a_star, weighted_a_star_stream, (heu: NodeHeuFn, weight: f32) => weighted_traverse_impl(&heu.into(), weight)
);
forms!(jump_search, jump_search_stream, jump_search_impl, heuristic);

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
pub(crate) async fn bidirectional_a_star_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: &Estimate,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let cells = maze.rows() * cols;
    let index = |node: Node| node.row * cols + node.col;
    // Twice the priority, to stay in whole numbers.
    let key = |side: usize, node: Node, cost: u32| {
        let towards = i64::from(heu.of(node, destination)) - i64::from(heu.of(source, node));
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
        emit_indexed_step(source, &sides[0].parent, cols, steps).await;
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
        emit_indexed_step(current, &sides[turn].parent, cols, steps).await;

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

/// How many cells [`ida_star`] may visit before it gives up.
pub(super) const IDA_STEP_LIMIT: usize = 100_000;

#[allow(clippy::too_many_arguments)]
pub(crate) async fn ida_star_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: &Estimate,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);

    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut on_path = vec![false; maze.rows() * cols];
    let mut path: Vec<Node> = Vec::new();
    let mut limit = heu.of(source, destination);
    let mut taken = 0;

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
            taken += 1;
            if taken > IDA_STEP_LIMIT {
                return Vec::new();
            }
            wall_follower_step(&path, steps).await;
            if current == destination {
                return path;
            }
            let first = pending.len();
            for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
                if on_path[index(next)] {
                    continue;
                }
                let next_cost = cost.saturating_add(HEURISTIC_SCALE.saturating_mul(maze.cost(next)));
                let estimate = next_cost.saturating_add(heu.of(next, destination));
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

pub(crate) async fn beam_search_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: &Estimate,
    steps: &Emitter,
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
            emit_step(current, &parent, steps).await;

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
            next_candidates.select_nth_unstable_by_key(BEAM_WIDTH, |n| heu.of(*n, destination));
            next_candidates.truncate(BEAM_WIDTH);
        }
        next_candidates.sort_by_key(|n| heu.of(*n, destination));
        current_layer = next_candidates;
    }

    Vec::new()
}

pub(crate) async fn greedy_best_first_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: &Estimate,
    steps: &Emitter,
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
        heu_cost: heu.of(source, destination),
    });

    while let Some(node) = storage.pop() {
        let current = node.node;
        if !visited.insert(current) {
            continue;
        }

        emit_step(current, &parent, steps).await;

        if current == destination {
            return reconstruct_path(destination, &parent);
        }

        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            if discovered.insert(next) {
                parent.insert(next, current);
                storage.push(DNodeWeightedForward {
                    node: next,
                    cost: 0,
                    heu_cost: heu.of(next, destination),
                });
            }
        }
    }

    Vec::new()
}

/// A* over the places where something happens: the two ends and every cell that is not simply a
/// corridor bend or straight (one that has other than two open neighbours). From each such cell
/// it jumps along every corridor to the next one, adding up the costs on the way. The cheapest
/// route is found, with a safe heuristic, and fewer cells are looked at.
pub(crate) async fn jump_search_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: &Estimate,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let key = |node: Node| {
        node == source || node == destination || node.neighbours_open_iter(maze, &maze.unit_shape).take(3).count() != 2
    };
    let scaled = |node: Node| HEURISTIC_SCALE.saturating_mul(maze.cost(node));

    let mut distance = vec![u32::MAX; maze.rows() * cols];
    // Where each key cell was reached from, and the cells strictly between (and itself last).
    let mut came: HashMap<usize, (Node, Vec<Node>)> = HashMap::new();
    let mut open: BinaryHeap<Reverse<(u32, Node, u32)>> = BinaryHeap::new();
    distance[index(source)] = 0;
    open.push(Reverse((heu.of(source, destination), source, 0)));

    let route_to = |node: Node, came: &HashMap<usize, (Node, Vec<Node>)>| {
        let mut parts: Vec<&Vec<Node>> = Vec::new();
        let mut at = node;
        while let Some((from, between)) = came.get(&index(at)) {
            parts.push(between);
            at = *from;
        }
        let mut path = vec![at];
        for part in parts.into_iter().rev() {
            path.extend(part.iter().copied());
        }
        path
    };

    while let Some(Reverse((_, current, cost))) = open.pop() {
        if cost != distance[index(current)] {
            continue;
        }
        if steps.wants() {
            wall_follower_step(&route_to(current, &came), steps).await;
        }
        if current == destination {
            return route_to(current, &came);
        }
        for first in current.neighbours_open_iter(maze, &maze.unit_shape) {
            let mut between = vec![first];
            let mut total = cost.saturating_add(scaled(first));
            let (mut back, mut at) = (current, first);
            while !key(at) {
                let Some(next) = at.neighbours_open_iter(maze, &maze.unit_shape).find(|&n| n != back) else {
                    break;
                };
                (back, at) = (at, next);
                between.push(at);
                total = total.saturating_add(scaled(at));
            }
            if at == current || total >= distance[index(at)] {
                continue;
            }
            distance[index(at)] = total;
            came.insert(index(at), (current, between));
            open.push(Reverse((total.saturating_add(heu.of(at, destination)), at, total)));
        }
    }
    Vec::new()
}
