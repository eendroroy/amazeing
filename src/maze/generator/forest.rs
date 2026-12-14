//! Mazes grown in separate pieces that are joined at the end.

use super::{Unsealer, can_carve, factory_cells, take_candidate};
use crate::maze::helper::{emit_step, validate_node};
use crate::maze::random::Random;
use crate::maze::steps::{Emitter, streamed_per_root, traced_per_root};
use crate::maze::types::{Trace, Tracer};
use crate::maze::{BLOCK, Maze, Node, OPEN};
use std::collections::{HashMap, HashSet, VecDeque};

pub fn growing_forest(maze: &mut Maze, random: &mut Random, sources: &[Node], mix: u8, tracer: &mut Option<Tracer>) {
    traced_per_root(tracer, async |steps| growing_forest_impl(maze, random, sources, mix, steps).await)
}

pub fn growing_forest_stream(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    mix: u8,
    emit: &mut dyn FnMut(Trace),
) {
    streamed_per_root(emit, async |steps| growing_forest_impl(maze, random, sources, mix, steps).await)
}

/// Growing forest: many trees grow from scattered cells at once, and a cell touching different
/// trees joins them. Cells never touch the same tree twice, so no loop closes.
pub(crate) async fn growing_forest_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    mix: u8,
    steps: &Emitter,
) {
    /// Cells for each tree that is planted besides the sources.
    const SPACING: usize = 60;
    sources.iter().for_each(|source| validate_node(maze, *source));
    if sources.is_empty() {
        return;
    }
    let (rows, cols) = (maze.rows(), maze.cols());
    let index = |node: Node| node.row * cols + node.col;
    let mut trees = crate::maze::cycles::Components::new(rows * cols);
    let mut parent: HashMap<Node, Node> = HashMap::new();
    let mut candidates: Vec<Node> = vec![];

    let mut seeds: Vec<Node> = factory_cells(rows, cols)
        .into_iter()
        .filter(|&node| maze[node] == BLOCK)
        .collect();
    let planted = sources.len() + seeds.len() / SPACING + 1;
    random.shuffle(&mut seeds);
    let mut count = 0;
    for &node in sources.iter().chain(&seeds) {
        if count == planted {
            break;
        }
        // A tree starts clear of the others.
        if maze[node] == BLOCK && node.neighbours_open_iter(maze, &maze.unit_shape).next().is_none() {
            maze[node] = OPEN;
            emit_step(node, &parent, steps).await;
            for next in node.neighbours_block(maze, &maze.unit_shape) {
                parent.insert(next, node);
                candidates.push(next);
            }
            count += 1;
        }
    }

    while !candidates.is_empty() {
        let current = take_candidate(&mut candidates, random, mix);
        if maze[current] != BLOCK {
            continue;
        }
        let around = current.neighbours_open(maze, &maze.unit_shape);
        let mut roots: Vec<usize> = around.iter().map(|&node| trees.root(index(node))).collect();
        roots.sort_unstable();
        roots.dedup();
        if around.is_empty() || roots.len() != around.len() {
            continue;
        }
        maze[current] = OPEN;
        for &node in &around {
            trees.union(index(current), index(node));
        }
        emit_step(current, &parent, steps).await;
        let mut next: Vec<Node> = current.neighbours_block(maze, &maze.unit_shape);
        random.shuffle(&mut next);
        for node in next {
            parent.insert(node, current);
            candidates.push(node);
        }
    }

    keep_reached_and_regrow(maze, random, sources, &mut parent, steps).await;
}

pub fn kruskal(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    traced_per_root(tracer, async |steps| kruskal_impl(maze, random, sources, steps).await)
}

pub fn kruskal_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    streamed_per_root(emit, async |steps| kruskal_impl(maze, random, sources, steps).await)
}

/// Kruskal: visits blocked cells in random order and opens one only when its open neighbours
/// all belong to different components, so merging never closes a loop. Regions that can only be
/// joined by closing a loop are removed afterwards.
pub(crate) async fn kruskal_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));

    let (rows, cols) = (maze.rows(), maze.cols());
    let index = |node: Node| node.row * cols + node.col;
    let mut components = crate::maze::cycles::Components::new(rows * cols);
    let mut parent: HashMap<Node, Node> = HashMap::new();

    let mut open_cell = async |maze: &mut Maze, node: Node, components: &mut crate::maze::cycles::Components| {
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
        emit_step(node, &parent, steps).await;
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
            open_cell(maze, node, &mut components).await;
        }
    }

    let mut cells: Vec<Node> = all_cells.into_iter().filter(|node| maze[*node] == BLOCK).collect();
    random.shuffle(&mut cells);
    for node in cells {
        open_cell(maze, node, &mut components).await;
    }

    keep_reached_and_regrow(maze, random, sources, &mut parent, steps).await;
}

/// Finishes a maze grown in separate pieces: drops what no source reaches and grows on from
/// what is left, without closing a loop.
async fn keep_reached_and_regrow(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    parent: &mut HashMap<Node, Node>,
    steps: &Emitter,
) {
    let (rows, cols) = (maze.rows(), maze.cols());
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
    let mut unsealer = Unsealer::new(maze);
    loop {
        while let Some(node) = frontier.pop() {
            let mut next: Vec<Node> = node.neighbours_block(maze, &maze.unit_shape);
            random.shuffle(&mut next);
            for candidate in next {
                if can_carve(maze, candidate) {
                    maze[candidate] = OPEN;
                    parent.insert(candidate, node);
                    emit_step(candidate, parent, steps).await;
                    frontier.push(candidate);
                }
            }
        }
        let Some(swap) = unsealer.swap(maze, sources, parent, steps).await else {
            break;
        };
        frontier.push(swap.cell);
        frontier.extend(swap.freed.into_iter().map(|(_, from)| from));
    }
}
