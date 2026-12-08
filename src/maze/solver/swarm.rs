//! Many walkers searching at once.

use super::wall_follower_step;
use crate::maze::NodeHeuFn;
use crate::maze::helper::{emit_indexed_step, reconstruct_indexed_path, validate};
use crate::maze::heuristics::Estimate;
use crate::maze::node::Node;
use crate::maze::random::Random;
use crate::maze::steps::{Emitter, streamed, traced};
use crate::maze::structure::Maze;
use crate::maze::types::{Trace, Tracer};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

forms!(swarm, swarm_stream, swarm_impl, heuristic);
forms!(ant_colony, ant_colony_stream, ant_colony_impl);

/// A search from both ends at once. Each side always goes on from the cell its heuristic thinks
/// is nearest to the other end, and the search stops as soon as the two have touched. The route
/// is a path, not always a short one.
pub(crate) async fn swarm_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    heu: &Estimate,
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
        open[side].push(Reverse((heu.of(ends[side], ends[1 - side]), order, ends[side])));
        order += 1;
    }
    let mut side = 0;
    while !open[0].is_empty() && !open[1].is_empty() {
        let Some(Reverse((_, _, current))) = open[side].pop() else { break };
        emit_indexed_step(current, &parent[side], cols, steps).await;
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
            open[side].push(Reverse((heu.of(next, ends[1 - side]), order, next)));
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
