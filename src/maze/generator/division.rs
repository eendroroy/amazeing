//! Mazes made by dividing the grid again and again.

use super::{Rooms, open_cells};
use crate::maze::helper::{emit_step, validate_node};
use crate::maze::random::Random;
use crate::maze::steps::{Emitter, streamed_per_root, traced_per_root};
use crate::maze::types::{Trace, Tracer};
use crate::maze::{Maze, Node, OPEN};
use std::collections::HashMap;

/// A rectangle of rooms: first row and column, then how many of each.
type Area = (usize, usize, usize, usize);

/// Fractal: halves the rooms again and again, makes each half a small maze the same way, then
/// joins the halves by random passages that form a tree, so each part is a maze in its own right.
fn fractal_cells(rooms: &Rooms, random: &mut Random, area: Area, out: &mut Vec<Node>) {
    let (row, col, height, width) = area;
    if height == 1 && width == 1 {
        out.push(rooms.at(2 * row, 2 * col));
        return;
    }
    let split = |start: usize, length: usize| {
        if length > 1 {
            vec![(start, length / 2), (start + length / 2, length - length / 2)]
        } else {
            vec![(start, 1)]
        }
    };
    let (bands, columns) = (split(row, height), split(col, width));
    for &(r, h) in &bands {
        for &(c, w) in &columns {
            fractal_cells(rooms, random, (r, c, h, w), out);
        }
    }
    let part = |i: usize, j: usize| i * columns.len() + j;
    let mut edges: Vec<((usize, usize), (usize, usize))> = Vec::new();
    for i in 0..bands.len() {
        for j in 0..columns.len() {
            if j + 1 < columns.len() {
                edges.push(((i, j), (i, j + 1)));
            }
            if i + 1 < bands.len() {
                edges.push(((i, j), (i + 1, j)));
            }
        }
    }
    random.shuffle(&mut edges);
    let mut label: Vec<usize> = (0..bands.len() * columns.len()).collect();
    for ((i, j), (k, l)) in edges {
        let (from, to) = (label[part(i, j)], label[part(k, l)]);
        if from == to {
            continue;
        }
        label.iter_mut().filter(|value| **value == to).for_each(|value| *value = from);
        out.push(if i == k {
            // Side by side: a random row of the shared edge.
            let (r, h) = bands[i];
            let last = columns[j].0 + columns[j].1 - 1;
            rooms.at(2 * (r + random.below(h)), 2 * last + 1)
        } else {
            let (c, w) = columns[j];
            let last = bands[i].0 + bands[i].1 - 1;
            rooms.at(2 * last + 1, 2 * (c + random.below(w)))
        });
    }
}

pub(crate) async fn fractal_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let mut cells = Vec::new();
    fractal_cells(&rooms, random, (0, 0, rooms.rows, rooms.cols), &mut cells);
    open_cells(maze, std::iter::once(source).chain(cells), steps).await;
}

/// Binary space partition: splits the rooms again and again into smaller blocks, opens every
/// room of a small block as one chamber, and joins the two sides of each split by a passage.
fn bsp_cells(rooms: &Rooms, random: &mut Random, area: Area, out: &mut Vec<Node>) {
    let (row, col, height, width) = area;
    let small = height * width <= 9 && random.coin();
    if (height <= 2 && width <= 2) || small {
        for r in 0..height {
            for c in 0..width {
                let (y, x) = (2 * (row + r), 2 * (col + c));
                out.push(rooms.at(y, x));
                if c + 1 < width {
                    out.push(rooms.at(y, x + 1));
                }
                if r + 1 < height {
                    out.push(rooms.at(y + 1, x));
                }
            }
        }
        return;
    }
    if height > width || (height == width && random.coin()) {
        let upper = 1 + random.below(height - 1);
        bsp_cells(rooms, random, (row, col, upper, width), out);
        bsp_cells(rooms, random, (row + upper, col, height - upper, width), out);
        out.push(rooms.at(2 * (row + upper) - 1, 2 * (col + random.below(width))));
    } else {
        let left = 1 + random.below(width - 1);
        bsp_cells(rooms, random, (row, col, height, left), out);
        bsp_cells(rooms, random, (row, col + left, height, width - left), out);
        out.push(rooms.at(2 * (row + random.below(height)), 2 * (col + left) - 1));
    }
}

pub(crate) async fn bsp_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let mut cells = Vec::new();
    bsp_cells(&rooms, random, (0, 0, rooms.rows, rooms.cols), &mut cells);
    open_cells(maze, std::iter::once(source).chain(cells), steps).await;
}

pub fn recursive_division(maze: &mut Maze, random: &mut Random, sources: &[Node], tracer: &mut Option<Tracer>) {
    traced_per_root(tracer, async |steps| recursive_division_impl(maze, random, sources, steps).await)
}

pub fn recursive_division_stream(maze: &mut Maze, random: &mut Random, sources: &[Node], emit: &mut dyn FnMut(Trace)) {
    streamed_per_root(emit, async |steps| recursive_division_impl(maze, random, sources, steps).await)
}

/// Splits the grid in two with a wall that has one gap, then splits each half the same way.
/// Only the gaps and the single rooms are ever opened; whatever is left forms the walls.
pub(crate) async fn recursive_division_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let parent = HashMap::new();
    // Areas still to split: first row and column of rooms, then how many of each.
    let mut areas = vec![(0, 0, rooms.rows, rooms.cols)];

    while let Some((row, col, height, width)) = areas.pop() {
        let opened = if height == 1 && width == 1 {
            rooms.at(2 * row, 2 * col)
        } else if height > width || (height == width && random.coin()) {
            let upper = 1 + random.below(height - 1);
            let gap = col + random.below(width);
            areas.push((row + upper, col, height - upper, width));
            areas.push((row, col, upper, width));
            rooms.at(2 * (row + upper) - 1, 2 * gap)
        } else {
            let left = 1 + random.below(width - 1);
            let gap = row + random.below(height);
            areas.push((row, col + left, height, width - left));
            areas.push((row, col, height, left));
            rooms.at(2 * gap, 2 * (col + left) - 1)
        };
        maze[opened] = OPEN;
        emit_step(opened, &parent, steps).await;
    }
}
