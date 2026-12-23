//! Mazes on the rooms: every other row and column.

use super::{Rooms, open_cells};
use crate::maze::helper::{emit_step, validate_node};
use crate::maze::living::{Change, Living};
use crate::maze::random::Random;
use crate::maze::steps::{Algorithm, Emitter};
use crate::maze::{BLOCK, Maze, Node, OPEN};
use std::collections::HashMap;

forms!(binary_tree, binary_tree_impl);
forms!(origin_shift, origin_shift_impl);
forms!(eller, eller_impl);
forms!(aldous_broder, aldous_broder_impl);
forms!(wilson, wilson_impl);
forms!(spiral, spiral_impl);
forms!(unicursal, unicursal_impl);

/// Opens a chain of neighbouring rooms, with the passages between them.
pub(super) async fn open_chain(
    maze: &mut Maze,
    rooms: &Rooms,
    chain: impl IntoIterator<Item = (usize, usize)>,
    steps: &Emitter,
) {
    let parent = HashMap::new();
    let open = async |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, steps).await;
    };
    let mut previous = None;
    for room in chain {
        if let Some(previous) = previous {
            open(maze, rooms.between(previous, room)).await;
        }
        open(maze, rooms.at(2 * room.0, 2 * room.1)).await;
        previous = Some(room);
    }
}

/// One corridor winding from the first room to the middle.
pub(crate) async fn spiral_impl(maze: &mut Maze, _random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let (mut top, mut bottom, mut left, mut right) = (0, rooms.rows, 0, rooms.cols);
    let mut chain = Vec::with_capacity(rooms.rows * rooms.cols);
    // Each turn uses up one side of what remains; the bounds are one past the last room.
    while top < bottom && left < right {
        chain.extend((left..right).map(|col| (top, col)));
        top += 1;
        chain.extend((top..bottom).map(|row| (row, right - 1)));
        right -= 1;
        if top < bottom {
            chain.extend((left..right).rev().map(|col| (bottom - 1, col)));
            bottom -= 1;
        }
        if left < right {
            chain.extend((top..bottom).rev().map(|row| (row, left)));
            left += 1;
        }
    }
    open_chain(maze, &rooms, chain, steps).await;
}

/// A single path with no junctions: a random tree joins blocks of two by two rooms, the walk
/// around that tree visits every room of every block once, and the round is cut at one place.
/// A row or column of rooms left over by an odd count is not used. Needs four rows and columns.
pub(crate) async fn unicursal_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let (high, wide) = (rooms.rows / 2, rooms.cols / 2);
    if high == 0 || wide == 0 {
        return;
    }
    // The unused row or column goes on the side away from the source.
    let skip = |count: usize, at: usize| usize::from(count % 2 == 1 && at == count - 1);
    let offset = (skip(rooms.rows, source.row / 2), skip(rooms.cols, source.col / 2));
    let (height, width) = (2 * high, 2 * wide);
    let room = |row: usize, col: usize| row * width + col;

    let mut links: Vec<Vec<usize>> = vec![Vec::with_capacity(2); height * width];
    let join = |links: &mut Vec<Vec<usize>>, a: usize, b: usize| {
        links[a].push(b);
        links[b].push(a);
    };
    let cut = |links: &mut Vec<Vec<usize>>, a: usize, b: usize| {
        links[a].retain(|&n| n != b);
        links[b].retain(|&n| n != a);
    };
    for row in (0..height).step_by(2) {
        for col in (0..width).step_by(2) {
            join(&mut links, room(row, col), room(row, col + 1));
            join(&mut links, room(row + 1, col), room(row + 1, col + 1));
            join(&mut links, room(row, col), room(row + 1, col));
            join(&mut links, room(row, col + 1), room(row + 1, col + 1));
        }
    }

    // A random depth-first tree over the blocks, opening the two ring sides it crosses.
    let mut seen = vec![false; high * wide];
    seen[0] = true;
    let mut stack = vec![(0, 0)];
    while let Some(&(row, col)) = stack.last() {
        let next: Vec<(usize, usize)> = [
            (row > 0).then(|| (row - 1, col)),
            (col + 1 < wide).then(|| (row, col + 1)),
            (row + 1 < high).then(|| (row + 1, col)),
            (col > 0).then(|| (row, col - 1)),
        ]
        .into_iter()
        .flatten()
        .filter(|&(r, c)| !seen[r * wide + c])
        .collect();
        if next.is_empty() {
            stack.pop();
            continue;
        }
        let (r, c) = next[random.below(next.len())];
        seen[r * wide + c] = true;
        stack.push((r, c));
        let (first_row, first_col) = (2 * row.min(r), 2 * col.min(c));
        if row == r {
            let (a, b) = (first_col + 1, first_col + 2);
            cut(&mut links, room(first_row, a), room(first_row + 1, a));
            cut(&mut links, room(first_row, b), room(first_row + 1, b));
            join(&mut links, room(first_row, a), room(first_row, b));
            join(&mut links, room(first_row + 1, a), room(first_row + 1, b));
        } else {
            let (a, b) = (first_row + 1, first_row + 2);
            cut(&mut links, room(a, first_col), room(a, first_col + 1));
            cut(&mut links, room(b, first_col), room(b, first_col + 1));
            join(&mut links, room(a, first_col), room(b, first_col));
            join(&mut links, room(a, first_col + 1), room(b, first_col + 1));
        }
    }

    let start = random.below(height * width);
    let end = links[start][random.below(2)];
    cut(&mut links, start, end);
    let mut chain = Vec::with_capacity(height * width);
    let (mut previous, mut current) = (start, start);
    loop {
        chain.push((current / width + offset.0, current % width + offset.1));
        let Some(&next) = links[current].iter().find(|&&n| n != previous) else {
            break;
        };
        (previous, current) = (current, next);
    }
    open_chain(maze, &rooms, chain, steps).await;
}

/// Houston: wanders like Aldous-Broder until about a third of the rooms are in, then finishes
/// the rest with Wilson's walks, which are quicker at the end. Every maze on the rooms is
/// equally likely, as with either.
pub(crate) async fn houston_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let total = rooms.rows * rooms.cols;
    let index = |room: (usize, usize)| room.0 * rooms.cols + room.1;
    let mut joined = vec![false; total];
    let mut room = (source.row / 2, source.col / 2);
    joined[index(room)] = true;
    open_cells(maze, [source], steps).await;

    // First phase: a wander, until enough rooms are in.
    let enough = total.div_ceil(3);
    let mut count = 1;
    let mut around = Vec::with_capacity(4);
    while count < enough {
        around.clear();
        around.extend(rooms.next_to(room.0, room.1));
        let next = around[random.below(around.len())];
        if !joined[index(next)] {
            joined[index(next)] = true;
            count += 1;
            let cells = [rooms.between(room, next), rooms.at(2 * next.0, 2 * next.1)];
            open_cells(maze, cells, steps).await;
        }
        room = next;
    }

    // Second phase: walks from the rooms still out, as Wilson does.
    let mut way_out = vec![(0, 0); total];
    for start in 0..total {
        let start = (start / rooms.cols, start % rooms.cols);
        let mut room = start;
        while !joined[index(room)] {
            around.clear();
            around.extend(rooms.next_to(room.0, room.1));
            way_out[index(room)] = around[random.below(around.len())];
            room = way_out[index(room)];
        }
        let mut room = start;
        while !joined[index(room)] {
            joined[index(room)] = true;
            let next = way_out[index(room)];
            open_cells(maze, [rooms.at(2 * room.0, 2 * room.1), rooms.between(room, next)], steps).await;
            room = next;
        }
    }
}

/// Gradient: a depth-first walk over the rooms that, `mix` percent of the time, goes south or
/// east when it can. At 0 it is a plain depth-first maze; at 100 corridors lean towards the far
/// corner.
pub(crate) async fn gradient_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], mix: u8, steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let index = |room: (usize, usize)| room.0 * rooms.cols + room.1;
    let mut visited = vec![false; rooms.rows * rooms.cols];
    let start = (source.row / 2, source.col / 2);
    visited[index(start)] = true;
    open_cells(maze, [source], steps).await;
    let mut stack = vec![start];
    while let Some(&room) = stack.last() {
        let options: Vec<(usize, usize)> =
            rooms.next_to(room.0, room.1).filter(|&next| !visited[index(next)]).collect();
        if options.is_empty() {
            stack.pop();
            continue;
        }
        let leaning: Vec<(usize, usize)> = options
            .iter()
            .copied()
            .filter(|&next| next.0 > room.0 || next.1 > room.1)
            .collect();
        let next = if !leaning.is_empty() && random.below(100) < usize::from(mix) {
            leaning[random.below(leaning.len())]
        } else {
            options[random.below(options.len())]
        };
        visited[index(next)] = true;
        open_cells(maze, [rooms.between(room, next), rooms.at(2 * next.0, 2 * next.1)], steps).await;
        stack.push(next);
    }
}

/// Edge Kruskal: takes every passage between two rooms in random order and opens it unless the
/// rooms are already joined. This is Kruskal's method as taught, on the rooms.
pub(crate) async fn edge_kruskal_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let index = |room: (usize, usize)| room.0 * rooms.cols + room.1;
    let mut edges: Vec<((usize, usize), (usize, usize))> = Vec::new();
    for row in 0..rooms.rows {
        for col in 0..rooms.cols {
            if col + 1 < rooms.cols {
                edges.push(((row, col), (row, col + 1)));
            }
            if row + 1 < rooms.rows {
                edges.push(((row, col), (row + 1, col)));
            }
        }
    }
    random.shuffle(&mut edges);
    let mut sets = crate::maze::cycles::Components::new(rooms.rows * rooms.cols);
    open_cells(maze, [source], steps).await;
    for (a, b) in edges {
        if sets.root(index(a)) == sets.root(index(b)) {
            continue;
        }
        sets.union(index(a), index(b));
        let cells = [rooms.at(2 * a.0, 2 * a.1), rooms.between(a, b), rooms.at(2 * b.0, 2 * b.1)];
        open_cells(maze, cells, steps).await;
    }
}

/// Every room links to the one above it or the one to its left, chosen at random.
pub(crate) async fn binary_tree_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let open = async |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, steps).await;
    };

    for row in 0..rooms.rows {
        for col in 0..rooms.cols {
            open(maze, rooms.at(2 * row, 2 * col)).await;
            let up = row > 0 && (col == 0 || random.coin());
            if up {
                open(maze, rooms.at(2 * row - 1, 2 * col)).await;
            } else if col > 0 {
                open(maze, rooms.at(2 * row, 2 * col - 1)).await;
            }
        }
    }
}

/// Shifts for each room of an `origin-shift` maze. The mix no longer changes past this, though about one room in
/// twenty keeps the link `binary-tree` gave it.
const SHIFTS: usize = 10;

/// Origin Shift: a `binary-tree` maze whose root wanders from room to room. Each move opens one passage and closes
/// another, so the maze stays perfect while it is mixed.
pub(crate) async fn origin_shift_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    binary_tree_impl(maze, random, sources, steps).await;
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let root = rooms.at(0, 0);
    // Only a grid that was not blank to begin with is refused.
    let Ok(mut living) = Living::on(maze, rooms, root) else { return };
    for _ in 0..SHIFTS * living.len() {
        if let Some(Change { opened, closed }) = living.shift(random, &[]) {
            maze[closed] = BLOCK;
            maze[opened] = OPEN;
            steps.emit_swap(opened, closed).await;
        }
    }
}

/// Eller: works row by row, knowing which rooms of the row are already connected. Neighbours
/// from different sets may be joined, every set continues downwards at least once, and the last
/// row joins whatever is still apart.
pub(crate) async fn eller_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let open = async |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, steps).await;
    };
    let mut sets = crate::maze::cycles::Components::new(rooms.rows * rooms.cols);
    let index = |row: usize, col: usize| row * rooms.cols + col;

    for row in 0..rooms.rows {
        let last = row + 1 == rooms.rows;
        for col in 0..rooms.cols {
            open(maze, rooms.at(2 * row, 2 * col)).await;
            if col > 0 && sets.root(index(row, col)) != sets.root(index(row, col - 1)) && (last || random.coin()) {
                sets.union(index(row, col), index(row, col - 1));
                open(maze, rooms.at(2 * row, 2 * col - 1)).await;
            }
        }
        if last {
            break;
        }
        let mut members: Vec<(usize, usize)> = (0..rooms.cols).map(|col| (sets.root(index(row, col)), col)).collect();
        members.sort_unstable();
        for set in members.chunk_by(|a, b| a.0 == b.0) {
            let sure = random.below(set.len());
            for (position, &(_, col)) in set.iter().enumerate() {
                if position == sure || random.coin() {
                    sets.union(index(row, col), index(row + 1, col));
                    open(maze, rooms.at(2 * row + 1, 2 * col)).await;
                }
            }
        }
    }
}

/// Aldous-Broder: wanders over the rooms at random and carves the way into each room it enters
/// for the first time. Every maze on the rooms is equally likely.
pub(crate) async fn aldous_broder_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let open = async |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, steps).await;
    };

    let mut visited = vec![false; rooms.rows * rooms.cols];
    let mut room = (source.row / 2, source.col / 2);
    visited[room.0 * rooms.cols + room.1] = true;
    open(maze, source).await;
    let mut remaining = visited.len() - 1;
    let mut around = Vec::with_capacity(4);
    while remaining > 0 {
        around.clear();
        around.extend(rooms.next_to(room.0, room.1));
        let next = around[random.below(around.len())];
        let seen = &mut visited[next.0 * rooms.cols + next.1];
        if !*seen {
            *seen = true;
            remaining -= 1;
            open(maze, rooms.between(room, next)).await;
            open(maze, rooms.at(2 * next.0, 2 * next.1)).await;
        }
        room = next;
    }
}

/// Wilson: from each room not yet in the maze, walks at random until the maze is reached, keeping
/// only the last way out of every room, which erases the loops, then carves that way. Every maze
/// on the rooms is equally likely.
pub(crate) async fn wilson_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let open = async |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, steps).await;
    };
    let index = |room: (usize, usize)| room.0 * rooms.cols + room.1;

    let mut joined = vec![false; rooms.rows * rooms.cols];
    joined[index((source.row / 2, source.col / 2))] = true;
    open(maze, source).await;
    let mut way_out = vec![(0, 0); joined.len()];
    let mut around = Vec::with_capacity(4);
    for start in 0..joined.len() {
        let start = (start / rooms.cols, start % rooms.cols);
        let mut room = start;
        while !joined[index(room)] {
            around.clear();
            around.extend(rooms.next_to(room.0, room.1));
            way_out[index(room)] = around[random.below(around.len())];
            room = way_out[index(room)];
        }
        let mut room = start;
        while !joined[index(room)] {
            joined[index(room)] = true;
            open(maze, rooms.at(2 * room.0, 2 * room.1)).await;
            let next = way_out[index(room)];
            open(maze, rooms.between(room, next)).await;
            room = next;
        }
    }
}

pub fn sidewinder(maze: &mut Maze, random: &mut Random, sources: &[Node]) -> Algorithm<impl AsyncFnOnce(&Emitter)> {
    Algorithm::per_root(async move |steps: &Emitter| sidewinder_impl(maze, random, sources, steps).await)
}

/// Row by row: carves runs eastwards and joins each run to the row above at one random room.
pub(crate) async fn sidewinder_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    let open = async |maze: &mut Maze, node: Node| {
        maze[node] = OPEN;
        emit_step(node, &parent, steps).await;
    };

    for row in 0..rooms.rows {
        let mut first = 0;
        for col in 0..rooms.cols {
            open(maze, rooms.at(2 * row, 2 * col)).await;
            let last = col + 1 == rooms.cols;
            if !last && (row == 0 || random.coin()) {
                open(maze, rooms.at(2 * row, 2 * col + 1)).await;
            } else if row > 0 {
                let up = first + random.below(col - first + 1);
                open(maze, rooms.at(2 * row - 1, 2 * up)).await;
                first = col + 1;
            }
        }
    }
}
