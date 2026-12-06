//! Solvers added after the first twenty: the wave method of Lee, iterative deepening, a search
//! that jumps along corridors, a search from both ends that follows the heuristic, and a colony
//! of ants.

use super::helper::{reconstruct_indexed_path, reconstruct_indexed_trace_path, validate};
use super::heuristics::SCALE as HEURISTIC_SCALE;
use super::random::Random;
use super::solver::wall_follower_step;
use super::types::{Trace, Tracer};
use super::walkers::STEP_LIMIT;
use super::{Maze, Node, NodeHeuFn};
use crate::maze::steps::{Emitter, streamed, traced};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

async fn indexed_step(current: Node, parent: &[Option<Node>], cols: usize, steps: &Emitter) {
    if steps.wants() {
        steps.emit(reconstruct_indexed_trace_path(current, parent, cols)).await;
    }
}

macro_rules! forms {
    ($plain:ident, $stream:ident, $implementation:ident) => {
        pub fn $plain(maze: &Maze, source: Node, destination: Node, tracer: &mut Option<Tracer>) -> Vec<Node> {
            traced(tracer, async |steps| $implementation(maze, source, destination, steps).await)
        }

        pub fn $stream(maze: &Maze, source: Node, destination: Node, emit: &mut dyn FnMut(Trace)) -> Vec<Node> {
            streamed(emit, async |steps| $implementation(maze, source, destination, steps).await)
        }
    };
    ($plain:ident, $stream:ident, $implementation:ident, heuristic) => {
        pub fn $plain(
            maze: &Maze,
            source: Node,
            destination: Node,
            heu: NodeHeuFn,
            tracer: &mut Option<Tracer>,
        ) -> Vec<Node> {
            traced(tracer, async |steps| $implementation(maze, source, destination, heu, steps).await)
        }

        pub fn $stream(
            maze: &Maze,
            source: Node,
            destination: Node,
            heu: NodeHeuFn,
            emit: &mut dyn FnMut(Trace),
        ) -> Vec<Node> {
            streamed(emit, async |steps| $implementation(maze, source, destination, heu, steps).await)
        }
    };
}

forms!(lee, lee_stream, lee_impl);
forms!(iterative_deepening, iterative_deepening_stream, iterative_deepening_impl);
forms!(jump_search, jump_search_stream, jump_search_impl, heuristic);
forms!(swarm, swarm_stream, swarm_impl, heuristic);
forms!(ant_colony, ant_colony_stream, ant_colony_impl);

/// Lee's wave method: marks every cell with its distance, one wave at a time, until the wave
/// reaches the destination, then walks back from the destination to a neighbour one step nearer
/// each time. The route is a shortest one in steps.
pub(crate) async fn lee_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut distance = vec![usize::MAX; maze.rows() * cols];
    let mut parent: Vec<Option<Node>> = vec![None; distance.len()];
    distance[index(source)] = 0;
    let mut wave = vec![source];
    let mut reached = source == destination;
    while !wave.is_empty() && !reached {
        let mut next_wave = Vec::new();
        for current in wave {
            indexed_step(current, &parent, cols, steps).await;
            for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
                if distance[index(next)] == usize::MAX {
                    distance[index(next)] = distance[index(current)] + 1;
                    parent[index(next)] = Some(current);
                    reached |= next == destination;
                    next_wave.push(next);
                }
            }
        }
        wave = next_wave;
    }
    if !reached {
        return Vec::new();
    }
    let mut path = vec![destination];
    let mut current = destination;
    while current != source {
        // Any neighbour one wave nearer will do; the first one is taken.
        current = current
            .neighbours_open_iter(maze, &maze.unit_shape)
            .find(|&node| distance[index(node)] == distance[index(current)] - 1)
            .expect("every marked cell has a neighbour one wave nearer");
        path.push(current);
    }
    path.reverse();
    path
}

/// Iterative deepening: depth-first searches with a rising depth limit, so the first route is a
/// shortest one in steps, using little memory. It gives up after as many steps as `ida-star`.
pub(crate) async fn iterative_deepening_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let mut on_path = vec![false; maze.rows() * cols];
    let mut path: Vec<Node> = Vec::new();
    let mut taken = 0;
    for limit in 0.. {
        let mut cut = false;
        let mut pending = vec![(source, 0usize)];
        while let Some((current, depth)) = pending.pop() {
            for dropped in path.drain(depth..) {
                on_path[index(dropped)] = false;
            }
            path.push(current);
            on_path[index(current)] = true;
            taken += 1;
            if taken > STEP_LIMIT {
                return Vec::new();
            }
            wall_follower_step(&path, steps).await;
            if current == destination {
                return path;
            }
            if depth == limit {
                cut = true;
                continue;
            }
            let first = pending.len();
            pending.extend(
                current
                    .neighbours_open_iter(maze, &maze.unit_shape)
                    .filter(|&next| !on_path[index(next)])
                    .map(|next| (next, depth + 1)),
            );
            pending[first..].reverse();
        }
        for dropped in path.drain(..) {
            on_path[index(dropped)] = false;
        }
        if !cut {
            break;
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
    heu: NodeHeuFn,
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
    open.push(Reverse((heu(source, destination), source, 0)));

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
            open.push(Reverse((total.saturating_add(heu(at, destination)), at, total)));
        }
    }
    Vec::new()
}

/// A search from both ends at once. Each side always goes on from the cell its heuristic thinks
/// is nearest to the other end, and the search stops as soon as the two have touched. The route
/// is a path, not always a short one.
pub(crate) async fn swarm_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: NodeHeuFn,
    steps: &Emitter,
) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let cells = maze.rows() * cols;
    if source == destination {
        return vec![source];
    }
    let mut parent: [Vec<Option<Node>>; 2] = [vec![None; cells], vec![None; cells]];
    let mut seen = [vec![false; cells], vec![false; cells]];
    let mut open: [BinaryHeap<Reverse<(u32, usize, Node)>>; 2] = [BinaryHeap::new(), BinaryHeap::new()];
    let ends = [source, destination];
    let mut order = 0;
    for side in 0..2 {
        seen[side][index(ends[side])] = true;
        open[side].push(Reverse((heu(ends[side], ends[1 - side]), order, ends[side])));
        order += 1;
    }
    let mut side = 0;
    while !open[0].is_empty() && !open[1].is_empty() {
        let Some(Reverse((_, _, current))) = open[side].pop() else { break };
        indexed_step(current, &parent[side], cols, steps).await;
        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            if seen[side][index(next)] {
                continue;
            }
            seen[side][index(next)] = true;
            parent[side][index(next)] = Some(current);
            if seen[1 - side][index(next)] {
                let mut path = reconstruct_indexed_path(next, &parent[0], cols);
                let mut rest = reconstruct_indexed_path(next, &parent[1], cols);
                rest.pop();
                rest.reverse();
                path.append(&mut rest);
                return path;
            }
            open[side].push(Reverse((heu(next, ends[1 - side]), order, next)));
            order += 1;
        }
        side = 1 - side;
    }
    Vec::new()
}

/// Ants: each round sends a few ants out from the source, who pick their way with a taste for
/// cells that earlier ants used on a short trip. The shortest trip found is the route, with its
/// loops cut. It gives up when no ant arrives. The same ends always give the same run.
pub(crate) async fn ant_colony_impl(maze: &Maze, source: Node, destination: Node, steps: &Emitter) -> Vec<Node> {
    const ANTS: usize = 8;
    const ROUNDS: usize = 40;
    const EVAPORATION: f32 = 0.7;
    validate(maze, source, destination);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let seed = (index(source)) as u32 ^ ((index(destination)) as u32) << 16 ^ 0xA5A5;
    let mut random = Random::new(seed);
    let mut scent = vec![1.0f32; maze.rows() * cols];
    let reach = (2 * maze.rows() * cols).clamp(1000, 20_000);
    let mut best: Vec<Node> = Vec::new();
    let mut ways: Vec<Node> = Vec::with_capacity(8);
    let mut weights: Vec<f32> = Vec::with_capacity(8);
    for _ in 0..ROUNDS {
        let mut trips: Vec<Vec<Node>> = Vec::new();
        for _ in 0..ANTS {
            let mut walk = vec![source];
            let mut position: HashMap<Node, usize> = HashMap::from([(source, 0)]);
            let (mut current, mut back) = (source, None);
            for _ in 0..reach {
                if current == destination {
                    break;
                }
                ways.clear();
                ways.extend(
                    current
                        .neighbours_open_iter(maze, &maze.unit_shape)
                        .filter(|&next| Some(next) != back),
                );
                if ways.is_empty() {
                    match back {
                        Some(node) => ways.push(node),
                        None => break,
                    }
                }
                weights.clear();
                weights.extend(ways.iter().map(|&next| scent[index(next)]));
                let total: f32 = weights.iter().sum();
                let mut pick = random.below(10_000) as f32 / 10_000.0 * total;
                let mut chosen = ways[ways.len() - 1];
                for (&way, &weight) in ways.iter().zip(&weights) {
                    if pick < weight {
                        chosen = way;
                        break;
                    }
                    pick -= weight;
                }
                (back, current) = (Some(current), chosen);
                match position.get(&current).copied() {
                    Some(at) => {
                        for dropped in walk.drain(at + 1..) {
                            position.remove(&dropped);
                        }
                    }
                    None => {
                        position.insert(current, walk.len());
                        walk.push(current);
                    }
                }
            }
            if current == destination {
                trips.push(walk);
            }
        }
        for value in scent.iter_mut() {
            *value = (*value * EVAPORATION).max(0.1);
        }
        for trip in &trips {
            for &node in trip {
                scent[index(node)] += 10.0 / trip.len() as f32;
            }
            if best.is_empty() || trip.len() < best.len() {
                best = trip.clone();
            }
        }
        wall_follower_step(&best, steps).await;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::heuristics::{dijkstra_heuristic, manhattan_heuristic};
    use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};

    /// An open square grid with a wall across the middle that leaves one gap.
    fn walled(gap: Option<usize>) -> (Maze, Node, Node) {
        let mut maze = Maze::new(UnitShape::Square, 7, 7, OPEN);
        let factory = NodeFactory::new(7, 7);
        for col in 0..7 {
            if Some(col) != gap {
                maze[factory.at(3, col).unwrap()] = BLOCK;
            }
        }
        (maze, factory.at(0, 0).unwrap(), factory.at(6, 6).unwrap())
    }

    fn check(maze: &Maze, path: &[Node], source: Node, destination: Node, case: &str) {
        assert_eq!((path.first(), path.last()), (Some(&source), Some(&destination)), "{case}");
        for pair in path.windows(2) {
            assert!(pair[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == pair[1]), "{case}");
        }
    }

    #[test]
    fn every_form_gives_the_same_route_and_a_streamed_one_shows_steps() {
        let (maze, source, destination) = walled(Some(5));
        let mut emitted = 0;
        let mut count = |_: Trace| emitted += 1;
        let heu = manhattan_heuristic;
        let routes = [
            ("lee", lee(&maze, source, destination, &mut None), lee_stream(&maze, source, destination, &mut count)),
            (
                "iterative deepening",
                iterative_deepening(&maze, source, destination, &mut None),
                iterative_deepening_stream(&maze, source, destination, &mut |_| {}),
            ),
            (
                "jump search",
                jump_search(&maze, source, destination, heu, &mut None),
                jump_search_stream(&maze, source, destination, heu, &mut |_| {}),
            ),
            (
                "swarm",
                swarm(&maze, source, destination, heu, &mut None),
                swarm_stream(&maze, source, destination, heu, &mut |_| {}),
            ),
            (
                "ant colony",
                ant_colony(&maze, source, destination, &mut None),
                ant_colony_stream(&maze, source, destination, &mut |_| {}),
            ),
        ];
        for (name, plain, streamed) in routes {
            assert_eq!(plain, streamed, "{name}");
            check(&maze, &plain, source, destination, name);
        }
        assert!(emitted > 0, "lee shows its waves");
    }

    #[test]
    fn no_solver_claims_a_route_through_a_closed_wall() {
        let (maze, source, destination) = walled(None);
        let heu = dijkstra_heuristic;
        assert!(lee(&maze, source, destination, &mut None).is_empty());
        assert!(iterative_deepening(&maze, source, destination, &mut None).is_empty());
        assert!(jump_search(&maze, source, destination, heu, &mut None).is_empty());
        assert!(swarm(&maze, source, destination, heu, &mut None).is_empty());
        assert!(ant_colony(&maze, source, destination, &mut None).is_empty());
    }

    #[test]
    fn a_route_from_a_cell_to_itself_is_that_cell() {
        let (maze, source, _) = walled(Some(0));
        for path in [
            lee(&maze, source, source, &mut None),
            jump_search(&maze, source, source, dijkstra_heuristic, &mut None),
            swarm(&maze, source, source, dijkstra_heuristic, &mut None),
            iterative_deepening(&maze, source, source, &mut None),
        ] {
            assert_eq!(path, vec![source]);
        }
    }

    #[test]
    fn the_shortest_searches_agree_on_length_with_a_gap_in_the_wall() {
        for gap in 0..7 {
            let (maze, source, destination) = walled(Some(gap));
            let shortest = lee(&maze, source, destination, &mut None).len();
            assert_eq!(iterative_deepening(&maze, source, destination, &mut None).len(), shortest, "gap {gap}");
            let jumped = jump_search(&maze, source, destination, dijkstra_heuristic, &mut None);
            assert_eq!(jumped.len(), shortest, "gap {gap}");
        }
    }
}
