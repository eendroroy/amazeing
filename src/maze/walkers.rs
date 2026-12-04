//! Solvers that only look around the cell they stand in: a random mouse, Pledge's method and the
//! chain algorithm. Their steps are moves, and their routes are the moves with the loops cut out.

use super::helper::validate;
use super::random::Random;
use super::solver::wall_follower_step;
use super::types::{Trace, Tracer};
use super::{Maze, Node, OPEN};
use crate::geometry::cell_layout;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::f32::consts::{PI, TAU};

/// Moves after which a walker gives up.
pub const STEP_LIMIT: usize = 100_000;

/// The way walked, with every loop cut out as soon as it closes.
struct Trail {
    path: Vec<Node>,
    position: HashMap<Node, usize>,
}

impl Trail {
    fn new(source: Node) -> Self {
        Self {
            path: vec![source],
            position: HashMap::from([(source, 0)]),
        }
    }

    fn visit(&mut self, node: Node) {
        match self.position.get(&node).copied() {
            Some(at) => {
                for dropped in self.path.drain(at + 1..) {
                    self.position.remove(&dropped);
                }
            }
            None => {
                self.position.insert(node, self.path.len());
                self.path.push(node);
            }
        }
    }
}

macro_rules! forms {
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

forms!(random_mouse, random_mouse_stream, random_mouse_impl);
forms!(pledge, pledge_stream, pledge_impl);
forms!(chain, chain_stream, chain_impl);

/// Takes a random way at every cell, turning back only at dead ends. The same ends always give
/// the same walk.
fn random_mouse_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);
    let cols = maze.cols();
    let seed = (source.row * cols + source.col) as u32 ^ ((destination.row * cols + destination.col) as u32) << 16;
    let mut random = Random::new(seed);
    let mut trail = Trail::new(source);
    let (mut current, mut back) = (source, None);
    let mut ways = Vec::with_capacity(8);
    wall_follower_step(&trail.path, tracer, emit, needs_trace);
    for _ in 0..STEP_LIMIT {
        if current == destination {
            return trail.path;
        }
        ways.clear();
        ways.extend(
            current
                .neighbours_open_iter(maze, &maze.unit_shape)
                .filter(|&next| Some(next) != back),
        );
        let next = if ways.is_empty() {
            let Some(back) = back else { break };
            back
        } else {
            ways[random.below(ways.len())]
        };
        (back, current) = (Some(current), next);
        trail.visit(current);
        wall_follower_step(&trail.path, tracer, emit, needs_trace);
    }
    Vec::new()
}

/// Where the middle of every cell is drawn.
fn centres(maze: &Maze) -> Vec<(f32, f32)> {
    let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), 1.0);
    polygons
        .iter()
        .map(|corners| {
            let sum = corners.iter().fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
            (sum.0 / corners.len() as f32, sum.1 / corners.len() as f32)
        })
        .collect()
}

/// An angle brought into the half-open turn from -PI to PI.
fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// Pledge's method: heads in the direction the destination lay at the start. When that way is
/// shut it follows a wall with the right hand, adding up its turns, and leaves the wall once it
/// faces that direction again without having wound round. It gives up on repeating itself.
fn pledge_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);
    /// How far from the chosen direction a way may point and still count as going that way.
    const AHEAD: f32 = 61.0 * PI / 180.0;

    let centres = centres(maze);
    let cols = maze.cols();
    let heading = |a: Node, b: Node| {
        let (a, b) = (centres[a.row * cols + a.col], centres[b.row * cols + b.col]);
        (b.1 - a.1).atan2(b.0 - a.0)
    };
    let preferred = heading(source, destination);

    let mut trail = Trail::new(source);
    let (mut current, mut back) = (source, None);
    // Turning added up while following a wall; the heading is `preferred + turned`.
    let mut turned = 0.0f32;
    let mut following = false;
    let mut seen = HashSet::new();
    wall_follower_step(&trail.path, tracer, emit, needs_trace);
    for _ in 0..STEP_LIMIT {
        if current == destination {
            return trail.path;
        }
        if !seen.insert((current, back, following, (turned * 10.0).round() as i64)) {
            break;
        }
        let ways: Vec<Node> = current.neighbours_open_iter(maze, &maze.unit_shape).collect();
        let gap = |node: Node| {
            let (a, b) = (centres[node.row * cols + node.col], centres[destination.row * cols + destination.col]);
            (b.0 - a.0).hypot(b.1 - a.1)
        };
        let off = |node: Node| wrap(heading(current, node) - preferred).abs();
        let ahead = ways
            .iter()
            .copied()
            .filter(|&node| off(node) <= AHEAD)
            // Of the ways ahead, the one that ends nearest, so that open ground leads there.
            .min_by(|&a, &b| gap(a).total_cmp(&gap(b)).then(off(a).total_cmp(&off(b))));

        let next = match ahead {
            Some(next) if !following || turned.abs() <= AHEAD => {
                following = false;
                turned = wrap(heading(current, next) - preferred);
                next
            }
            _ => {
                let turn = |node: Node| {
                    let turn = wrap(heading(current, node) - preferred - turned);
                    if !following {
                        // Meeting a wall: turn left until a way opens, keeping it on the right.
                        if turn > 0.01 { turn - TAU } else { turn }
                    } else if Some(node) == back {
                        -PI
                    } else {
                        turn
                    }
                };
                // Following: the way furthest to the right, back only when there is no other.
                let next = ways
                    .iter()
                    .copied()
                    .filter(|&node| !following || Some(node) != back)
                    .max_by(|&a, &b| turn(a).total_cmp(&turn(b)))
                    .or(back);
                let Some(next) = next else { break };
                turned += turn(next);
                following = true;
                next
            }
        };
        (back, current) = (Some(current), next);
        trail.visit(current);
        wall_follower_step(&trail.path, tracer, emit, needs_trace);
    }
    Vec::new()
}

/// The cells of a line from one cell to another, ignoring walls.
fn guide_line(maze: &Maze, source: Node, destination: Node) -> Vec<Node> {
    let centres = centres(maze);
    let cols = maze.cols();
    let index = |node: Node| node.row * cols + node.col;
    let (from, to) = (centres[index(source)], centres[index(destination)]);
    let along = (to.0 - from.0, to.1 - from.1);
    let length = along.0.hypot(along.1).max(f32::EPSILON);
    // Distance between a cell and one beside it, as the unit of straying.
    let unit = source.neighbours_iter(&maze.unit_shape).next().map_or(1.0, |next| {
        let next = centres[index(next)];
        (next.0 - from.0).hypot(next.1 - from.1)
    });
    // Each step costs one, and more the further it strays from the straight line.
    let price = |node: Node| {
        let at = centres[index(node)];
        let away = ((at.0 - from.0) * along.1 - (at.1 - from.1) * along.0).abs() / length;
        1000 + (4000.0 * away / unit) as u64
    };

    let mut best = vec![u64::MAX; maze.rows() * cols];
    let mut parent = HashMap::new();
    best[index(source)] = 0;
    let mut queue = BinaryHeap::from([Reverse((0, index(source), source))]);
    while let Some(Reverse((cost, at, node))) = queue.pop() {
        if node == destination {
            break;
        }
        if cost > best[at] {
            continue;
        }
        for next in node.neighbours_iter(&maze.unit_shape) {
            if next.row >= maze.rows() || next.col >= cols {
                continue;
            }
            let total = cost + price(next);
            if total < best[index(next)] {
                best[index(next)] = total;
                parent.insert(next, node);
                queue.push(Reverse((total, index(next), next)));
            }
        }
    }
    super::helper::reconstruct_path(destination, &parent)
}

/// The chain algorithm: follows a straight line to the destination, and where a wall is in the
/// way, searches outwards for the nearest open cell further along the line. Only its moves are
/// reported, not the searching.
fn chain_impl(
    maze: &Maze,
    source: Node,
    destination: Node,
    tracer: &mut Option<Tracer>,
    emit: &mut dyn FnMut(Trace),
    needs_trace: bool,
) -> Vec<Node> {
    validate(maze, source, destination);
    let line = guide_line(maze, source, destination);
    // Some corners of some grids touch no other cell, and have no line to follow.
    if line.first() != Some(&source) {
        return Vec::new();
    }
    let place: HashMap<Node, usize> = line.iter().enumerate().map(|(i, &node)| (node, i)).collect();

    let mut trail = Trail::new(source);
    let mut current = source;
    let mut reached = 0;
    wall_follower_step(&trail.path, tracer, emit, needs_trace);
    while current != destination {
        let ahead = line[reached + 1];
        let way = if maze[ahead] == OPEN && current.neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == ahead) {
            vec![current, ahead]
        } else {
            let mut parent = HashMap::new();
            let mut found = HashSet::from([current]);
            let mut queue = VecDeque::from([current]);
            let mut goal = None;
            'search: while let Some(node) = queue.pop_front() {
                for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
                    if !found.insert(next) {
                        continue;
                    }
                    parent.insert(next, node);
                    if place.get(&next).is_some_and(|&at| at > reached) {
                        goal = Some(next);
                        break 'search;
                    }
                    queue.push_back(next);
                }
            }
            let Some(goal) = goal else { return Vec::new() };
            super::helper::reconstruct_path(goal, &parent)
        };
        for &node in &way[1..] {
            trail.visit(node);
            wall_follower_step(&trail.path, tracer, emit, needs_trace);
        }
        current = way[way.len() - 1];
        reached = place[&current];
    }
    trail.path
}
