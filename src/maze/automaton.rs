//! Mazes grown by a cellular automaton, for square and octagon grids.

use super::cycles::Components;
use super::helper::{emit_step, validate_node};
use super::random::Random;
use super::types::{Trace, Tracer};
use super::{BLOCK, Maze, Node, NodeFactory, OPEN, VOID};
use std::collections::{HashMap, VecDeque};

/// Which walls stay standing. A wall appears beside exactly three walls in both rules.
#[derive(Debug, Clone, Copy)]
pub enum Rule {
    /// B3/S12345: long passages.
    Maze,
    /// B3/S1234: shorter, more broken passages.
    Mazectric,
}

/// Rounds after which a pattern that is still changing is taken as it is.
const ROUNDS: usize = 100;

pub fn cellular(maze: &mut Maze, random: &mut Random, sources: &[Node], rule: Rule, tracer: &mut Option<Tracer>) {
    let needs_trace = tracer.is_some();
    let mut noop = |_| {};
    cellular_impl(maze, random, sources, rule, tracer, &mut noop, needs_trace);
}

pub fn cellular_stream(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    rule: Rule,
    emit: &mut dyn FnMut(Trace),
) {
    let mut tracer = None;
    cellular_impl(maze, random, sources, rule, &mut tracer, emit, true);
}

/// Runs the automaton from random walls, tunnels between the separate areas it leaves, then
/// shows the result spreading out from the sources.
fn cellular_impl(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    rule: Rule,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    if sources.is_empty() {
        return;
    }
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = NodeFactory::new(rows, cols);
    let cells: Vec<Node> = (0..rows * cols)
        .filter_map(|i| factory.at(i / cols, i % cols))
        .filter(|&node| maze[node] != VOID)
        .collect();

    let walls = settle(maze, random, &cells, rule);
    for &node in &cells {
        if !walls[node.row * cols + node.col] {
            maze[node] = OPEN;
        }
    }
    for &source in sources {
        maze[source] = OPEN;
    }
    connect(maze, &cells);

    // Everything is decided; open it again in order of distance from the sources.
    let mut parent: HashMap<Node, Node> = HashMap::new();
    let mut reached = vec![false; rows * cols];
    let mut queue = VecDeque::new();
    for &source in sources {
        if !std::mem::replace(&mut reached[source.row * cols + source.col], true) {
            queue.push_back(source);
        }
    }
    while let Some(node) = queue.pop_front() {
        emit_step(node, &parent, tracer, emit, needs_trace);
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if !std::mem::replace(&mut reached[next.row * cols + next.col], true) {
                parent.insert(next, node);
                queue.push_back(next);
            }
        }
    }
    // Areas that voids cut off from every source stay walls.
    for &node in &cells {
        if maze[node] == OPEN && !reached[node.row * cols + node.col] {
            maze[node] = BLOCK;
        }
    }
}

/// Which cells are walls once the pattern stops changing.
fn settle(maze: &Maze, random: &mut Random, cells: &[Node], rule: Rule) -> Vec<bool> {
    let (rows, cols) = (maze.rows(), maze.cols());
    let mut walls = vec![false; rows * cols];
    for node in cells {
        walls[node.row * cols + node.col] = random.coin();
    }
    let most = match rule {
        Rule::Maze => 5,
        Rule::Mazectric => 4,
    };
    let mut next = walls.clone();
    for _ in 0..ROUNDS {
        for node in cells {
            let mut around = 0;
            for row in node.row.saturating_sub(1)..(node.row + 2).min(rows) {
                for col in node.col.saturating_sub(1)..(node.col + 2).min(cols) {
                    around += usize::from((row, col) != (node.row, node.col) && walls[row * cols + col]);
                }
            }
            let at = node.row * cols + node.col;
            next[at] = if walls[at] { (1..=most).contains(&around) } else { around == 3 };
        }
        if next == walls {
            break;
        }
        walls.copy_from_slice(&next);
    }
    walls
}

/// Opens the shortest tunnels that join the separate open areas.
fn connect(maze: &mut Maze, cells: &[Node]) {
    let (rows, cols) = (maze.rows(), maze.cols());
    let index = |node: Node| node.row * cols + node.col;
    let mut areas = Components::new(rows * cols);
    for &node in cells.iter().filter(|&&node| maze[node] == OPEN) {
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            areas.union(index(node), index(next));
        }
    }

    // Spread out from every area at once, noting where each wall cell was reached from.
    let mut owner: Vec<Option<(usize, usize)>> = vec![None; rows * cols];
    let mut from: Vec<Option<Node>> = vec![None; rows * cols];
    let mut queue = VecDeque::new();
    for &node in cells.iter().filter(|&&node| maze[node] == OPEN) {
        owner[index(node)] = Some((areas.root(index(node)), 0));
        queue.push_back(node);
    }
    // Places where two areas meet: the length of the tunnel and its two middle cells.
    let mut meetings = vec![];
    while let Some(node) = queue.pop_front() {
        let (area, far) = owner[index(node)].expect("queued cells have an owner");
        let around = node
            .neighbours_open_iter(maze, &maze.unit_shape)
            .chain(node.neighbours_block_iter(maze, &maze.unit_shape));
        for next in around {
            match owner[index(next)] {
                None => {
                    owner[index(next)] = Some((area, far + 1));
                    from[index(next)] = Some(node);
                    queue.push_back(next);
                }
                Some((other, distance)) if other != area => meetings.push((far + distance, node, next)),
                Some(_) => {}
            }
        }
    }
    meetings.sort_by_key(|&(length, a, b)| (length, index(a), index(b)));
    for (_, a, b) in meetings {
        let area = |node: Node| owner[index(node)].expect("meeting cells have an owner").0;
        let (first, second) = (area(a), area(b));
        if areas.root(first) == areas.root(second) {
            continue;
        }
        areas.union(first, second);
        for end in [a, b] {
            let mut node = Some(end);
            while let Some(cell) = node {
                maze[cell] = OPEN;
                node = from[index(cell)];
            }
        }
    }
}
