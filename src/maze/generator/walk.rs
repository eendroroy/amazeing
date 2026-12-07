//! Mazes and caves carved by walkers.

use super::{can_carve, factory_cells};
use crate::maze::helper::{emit_step, validate_node};
use crate::maze::random::Random;
use crate::maze::steps::{Emitter, streamed_per_root, traced_per_root};
use crate::maze::types::{Trace, Tracer};
use crate::maze::{BLOCK, Maze, Node, OPEN};
use std::collections::HashMap;

pub fn random_walk(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    traced_per_root(tracer, async |steps| random_walk_impl(maze, random, sources, steps).await)
}

pub fn random_walk_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    streamed_per_root(emit, async |steps| random_walk_impl(maze, random, sources, steps).await)
}

/// Wanders from each source, carving as it goes. When boxed in, it starts again from a cell
/// picked at random among those passed by, unlike hunt-and-kill's scan from the top.
pub(crate) async fn random_walk_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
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
            emit_step(current, &parent, steps).await;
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
    traced_per_root(tracer, async |steps| loop_erased_walk_impl(maze, random, sources, steps).await)
}

pub fn loop_erased_walk_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    streamed_per_root(emit, async |steps| loop_erased_walk_impl(maze, random, sources, steps).await)
}

/// Wilson's method adapted to blocked cells: walk from somewhere untouched until the maze is one
/// step away, forgetting any loop on the way, then carve the walk. A walk also forgets back to
/// an earlier cell when it brushes past it, so that carving never closes a loop. This does not
/// sample mazes uniformly as the original does. What no walk reached is filled in at the end.
pub(crate) async fn loop_erased_walk_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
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
            emit_step(source, &parent, steps).await;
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
            emit_step(node, &parent, steps).await;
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
        emit_step(node, &parent, steps).await;
        edge.extend(node.neighbours_block_iter(maze, &maze.unit_shape));
    }
}

/// Ants: several walkers carve at once, each going on from its newest cell like `dfs`. When one
/// is boxed in it starts again beside a random cell already carved, so there are always a few
/// long corridors growing at the same time. The maze has no loops.
pub(crate) async fn ant_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    const ANTS: usize = 4;
    sources.iter().for_each(|source| validate_node(maze, *source));
    if sources.is_empty() {
        return;
    }
    let mut parent: HashMap<Node, Node> = HashMap::new();
    let mut trail: Vec<Node> = Vec::new();
    let mut ants: Vec<Vec<Node>> = vec![Vec::new(); ANTS.max(sources.len())];
    for (ant, &source) in ants.iter_mut().zip(sources) {
        ant.push(source);
    }

    let mut turn = 0;
    let mut idle = 0;
    while idle < ants.len() {
        let at = turn % ants.len();
        turn += 1;
        let Some(current) = ants[at].pop() else {
            // Starts again beside a cell that still has room around it.
            let mut start = None;
            for _ in 0..8 {
                if trail.is_empty() {
                    break;
                }
                let node = trail[random.below(trail.len())];
                if node
                    .neighbours_block_iter(maze, &maze.unit_shape)
                    .any(|next| can_carve(maze, next))
                {
                    start = Some(node);
                    break;
                }
            }
            if start.is_none() {
                trail.retain(|&node| node.neighbours_block_iter(maze, &maze.unit_shape).any(|n| can_carve(maze, n)));
                if !trail.is_empty() {
                    start = Some(trail[random.below(trail.len())]);
                }
            }
            match start {
                Some(node) => {
                    let mut around = node.neighbours_block(maze, &maze.unit_shape);
                    random.shuffle(&mut around);
                    for next in around {
                        parent.insert(next, node);
                        ants[at].push(next);
                    }
                    idle = 0;
                }
                None => idle += 1,
            }
            continue;
        };
        if !can_carve(maze, current) {
            continue;
        }
        idle = 0;
        maze[current] = OPEN;
        trail.push(current);
        emit_step(current, &parent, steps).await;
        let mut around = current.neighbours_block(maze, &maze.unit_shape);
        random.shuffle(&mut around);
        for next in around {
            parent.insert(next, current);
            ants[at].push(next);
        }
    }
}

/// Drunkard's walk: wanders from each source, one cell at a time, opening every blocked cell it
/// stumbles on, until about two cells in five are open. The result is a cave: wide in places,
/// with loops, and one piece for each source.
pub(crate) async fn drunkards_walk_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    if sources.is_empty() {
        return;
    }
    let eligible = factory_cells(maze.rows(), maze.cols())
        .into_iter()
        .filter(|&node| maze[node] == BLOCK)
        .count();
    let target = (eligible * 2 / 5).max(1);
    let mut parent: HashMap<Node, Node> = HashMap::new();
    let mut opened = 0;
    for &source in sources {
        if maze[source] == BLOCK {
            maze[source] = OPEN;
            opened += 1;
            emit_step(source, &parent, steps).await;
        }
    }
    let mut walkers: Vec<Node> = sources.to_vec();
    let mut ways: Vec<Node> = Vec::with_capacity(8);
    let mut moves = 0usize;
    let limit = 60 * eligible + 1000;
    'walk: while opened < target {
        for walker in walkers.iter_mut() {
            moves += 1;
            if moves > limit {
                break 'walk;
            }
            ways.clear();
            ways.extend(walker.neighbours_open_iter(maze, &maze.unit_shape));
            ways.extend(walker.neighbours_block_iter(maze, &maze.unit_shape));
            if ways.is_empty() {
                break 'walk;
            }
            let next = ways[random.below(ways.len())];
            if maze[next] == BLOCK {
                maze[next] = OPEN;
                opened += 1;
                parent.insert(next, *walker);
                emit_step(next, &parent, steps).await;
            }
            *walker = next;
        }
    }
}
