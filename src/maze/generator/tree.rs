//! Trees grown by a search from the sources.

use super::{DEFAULT_MIX, Unsealer, can_carve, has_room, randomized_priority, take_candidate};
use crate::maze::helper::{emit_step, validate_node};
use crate::maze::heuristics::Estimate;
use crate::maze::heuristics::SCALE as HEURISTIC_SCALE;
use crate::maze::node::DNodeWeighted;
use crate::maze::random::Random;
use crate::maze::steps::{Emitter, streamed_per_root, traced_per_root};
use crate::maze::types::{Trace, Tracer};
use crate::maze::{BLOCK, Maze, Node, NodeHeuFn, OPEN};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

pub fn bfs(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    traced_per_root(tracer, async |steps| bfs_impl(maze, random, sources, steps).await)
}

pub fn bfs_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    streamed_per_root(emit, async |steps| bfs_impl(maze, random, sources, steps).await)
}

pub(crate) async fn bfs_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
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

    let mut unsealer = Unsealer::new(maze);
    loop {
        while !storage.is_empty() {
            let idx = random.below(storage.len());
            let current = storage.swap_remove(idx);

            if has_room(maze, current) {
                maze[current] = OPEN;
                emit_step(current, &parent, steps).await;
                for next in current.neighbours_block_iter(maze, &maze.unit_shape) {
                    parent.insert(next, current);
                    storage.push(next);
                }
            }
        }
        let Some(swap) = unsealer.swap(maze, sources, &mut parent, steps).await else {
            break;
        };
        let around = swap.cell.neighbours_block(maze, &maze.unit_shape);
        for (next, from) in around.into_iter().map(|next| (next, swap.cell)).chain(swap.freed) {
            parent.insert(next, from);
            storage.push(next);
        }
    }
}

pub fn dfs(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    traced_per_root(tracer, async |steps| dfs_impl(maze, random, sources, steps).await)
}

pub fn dfs_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    streamed_per_root(emit, async |steps| dfs_impl(maze, random, sources, steps).await)
}

pub fn prim(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    traced_per_root(tracer, async |steps| prim_impl(maze, random, sources, steps).await)
}

pub fn prim_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    streamed_per_root(emit, async |steps| prim_impl(maze, random, sources, steps).await)
}

pub(crate) async fn prim_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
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

        emit_step(*source, &parent, steps).await;

        for n in source.neighbours_block_iter(maze, &maze.unit_shape) {
            frontier.push((n, *source));
        }
    }

    let mut unsealer = Unsealer::new(maze);
    loop {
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

            emit_step(current, &parent, steps).await;

            for next in current.neighbours_block_iter(maze, &maze.unit_shape) {
                if !visited.contains(&next) {
                    frontier.push((next, current));
                }
            }
        }
        let Some(swap) = unsealer.swap(maze, sources, &mut parent, steps).await else {
            break;
        };
        visited.insert(swap.cell);
        for leaf in &swap.leaves {
            visited.remove(leaf);
        }
        for next in swap.cell.neighbours_block_iter(maze, &maze.unit_shape) {
            frontier.push((next, swap.cell));
        }
        frontier.extend(swap.freed);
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
    traced_per_root(tracer, async |steps| {
        beam_search_impl(maze, random, sources, destination, &heu.into(), jumble_factor, steps).await
    })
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
    streamed_per_root(emit, async |steps| {
        beam_search_impl(maze, random, sources, destination, &heu.into(), jumble_factor, steps).await
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn beam_search_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    destination: Node,
    heu: &Estimate,
    jumble_factor: u32,
    steps: &Emitter,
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
        emit_step(*source, &parent, steps).await;

        for next in source.neighbours_block_iter(maze, &maze.unit_shape) {
            frontier.push((next, *source));
        }
    }

    let mut unsealer = Unsealer::new(maze);
    loop {
        while !frontier.is_empty() {
            let mut candidates: Vec<(Node, Node, u32)> = frontier
                .iter()
                .filter(|(node, _)| maze[*node] == BLOCK)
                .map(|(node, from)| {
                    (*node, *from, randomized_priority(random, 0, heu.of(*node, destination), jumble_factor))
                })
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

                emit_step(node, &parent, steps).await;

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

                    emit_step(node, &parent, steps).await;

                    for next in node.neighbours_block_iter(maze, &maze.unit_shape) {
                        frontier.push((next, node));
                    }
                    frontier.retain(|(n, _)| maze[*n] == BLOCK);
                    continue;
                }

                break;
            }
        }
        let Some(swap) = unsealer.swap(maze, sources, &mut parent, steps).await else {
            break;
        };
        discovered.insert(swap.cell);
        // Cells touching two open ones stay closed; dropping them keeps each round short.
        frontier.retain(|(node, _)| has_room(maze, *node));
        for next in swap.cell.neighbours_block_iter(maze, &maze.unit_shape) {
            frontier.push((next, swap.cell));
        }
        frontier.extend(swap.freed);
    }
}

pub(crate) async fn dfs_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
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
                if has_room(maze, current) {
                    random.shuffle(&mut neighbours);
                    maze[current] = OPEN;
                    emit_step(current, &parent, steps).await;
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

pub fn growing_tree(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    growing_tree_mixed(maze, random, sources, DEFAULT_MIX, tracer);
}

/// Like [`growing_tree`], taking the newest candidate `mix` percent of the time.
pub fn growing_tree_mixed(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    mix: u8,
    tracer: &mut Option<Tracer>,
) {
    traced_per_root(tracer, async |steps| growing_tree_impl(maze, random, sources, mix, steps).await)
}

pub fn growing_tree_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    growing_tree_mixed_stream(maze, random, sources, DEFAULT_MIX, emit);
}

pub fn growing_tree_mixed_stream(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    mix: u8,
    emit: &mut dyn FnMut(Trace),
) {
    streamed_per_root(emit, async |steps| growing_tree_impl(maze, random, sources, mix, steps).await)
}

/// Growing tree: picks the newest candidate (DFS-like) or a random one (Prim-like).
pub(crate) async fn growing_tree_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    mix: u8,
    steps: &Emitter,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));

    let mut parent: HashMap<Node, Node> = HashMap::new();
    let mut candidates: Vec<Node> = vec![];

    for source in sources {
        if maze[*source] == BLOCK {
            maze[*source] = OPEN;
            emit_step(*source, &parent, steps).await;
            for node in source.neighbours_block(maze, &maze.unit_shape) {
                parent.insert(node, *source);
                candidates.push(node);
            }
        }
    }

    while !candidates.is_empty() {
        let current = take_candidate(&mut candidates, random, mix);
        if !can_carve(maze, current) {
            continue;
        }
        maze[current] = OPEN;
        emit_step(current, &parent, steps).await;
        let mut next: Vec<Node> = current.neighbours_block(maze, &maze.unit_shape);
        random.shuffle(&mut next);
        for node in next {
            parent.insert(node, current);
            candidates.push(node);
        }
    }
}

pub fn hunt_and_kill(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    traced_per_root(tracer, async |steps| hunt_and_kill_impl(maze, random, sources, steps).await)
}

pub fn hunt_and_kill_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    streamed_per_root(emit, async |steps| hunt_and_kill_impl(maze, random, sources, steps).await)
}

/// Hunt-and-kill: random walks that stop when boxed in, then a row-major scan "hunts" for a
/// blocked cell next to the maze and resumes from it. Produces long winding corridors.
pub(crate) async fn hunt_and_kill_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));

    let mut parent: HashMap<Node, Node> = HashMap::new();
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = crate::maze::NodeFactory::new(rows, cols);

    let walk_from = async |maze: &mut Maze, random: &mut Random, start: Node, parent: &mut HashMap<Node, Node>| {
        let mut current = start;
        maze[current] = OPEN;
        emit_step(current, parent, steps).await;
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
            emit_step(next, parent, steps).await;
            current = next;
        }
    };

    for source in sources {
        if maze[*source] == BLOCK {
            walk_from(maze, random, *source, &mut parent).await;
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
        walk_from(maze, random, node, &mut parent).await;
    }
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
    traced_per_root(tracer, async |steps| {
        a_star_impl::<T>(maze, random, sources, destination, &heu.into(), jumble_factor, steps).await
    })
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
    streamed_per_root(emit, async |steps| {
        a_star_impl::<T>(maze, random, sources, destination, &heu.into(), jumble_factor, steps).await
    })
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn a_star_impl<T: DNodeWeighted>(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    destination: Node,
    heu: &Estimate,
    jumble_factor: u32,
    steps: &Emitter,
) {
    sources.iter().for_each(|source| {
        validate_node(maze, *source);
    });

    validate_node(maze, destination);

    let mut storage: BinaryHeap<T> = BinaryHeap::new();
    let mut parent: HashMap<Node, Node> = HashMap::new();

    sources.iter().for_each(|source| {
        storage.push(T::new(*source, 0, randomized_priority(random, 0, heu.of(*source, destination), jumble_factor)));
    });

    let mut unsealer = Unsealer::new(maze);
    loop {
        while let Some(node) = storage.pop() {
            let (current, cost, _) = (node.node(), node.cost(), node.heu_cost());

            let neighbours = current.neighbours_block(maze, &maze.unit_shape);

            if has_room(maze, current) {
                maze[current] = OPEN;
                emit_step(current, &parent, steps).await;
                for next in neighbours {
                    parent.insert(next, current);
                    let next_cost = cost.saturating_add(HEURISTIC_SCALE);
                    storage.push(T::new(
                        next,
                        next_cost,
                        randomized_priority(random, next_cost, heu.of(next, destination), jumble_factor),
                    ));
                }
            }
        }
        let Some(swap) = unsealer.swap(maze, sources, &mut parent, steps).await else {
            break;
        };
        let around = swap.cell.neighbours_block(maze, &maze.unit_shape);
        for (next, from) in around.into_iter().map(|next| (next, swap.cell)).chain(swap.freed) {
            parent.insert(next, from);
            storage.push(T::new(next, 0, randomized_priority(random, 0, heu.of(next, destination), jumble_factor)));
        }
    }
}
