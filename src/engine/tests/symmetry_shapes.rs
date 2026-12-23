//! Symmetric mazes on every shape but the square: what matches is checked by how the cells are drawn.

use super::symmetry::{BOTH, assert_perfect, options};
use super::*;
use crate::engine::blank_maze;
use crate::geometry::centres::centre;
use crate::geometry::{Point, cell_layout};
use crate::golden::fnv;
use crate::maze::VOID;
use std::cmp::Ordering;

/// Where the cells `is` holds of are drawn, by cell.
fn drawn(maze: &Maze, is: impl Fn(i8) -> bool) -> Vec<(Node, Point)> {
    let (_, polygons) = cell_layout(maze.unit_shape, maze.rows(), maze.cols(), 1.0);
    let factory = maze.factory();
    (0..maze.rows() * maze.cols())
        .filter_map(|cell| Some((factory.at(cell / maze.cols(), cell % maze.cols())?, centre(&polygons[cell]))))
        .filter(|&(node, _)| is(maze[node]))
        .collect()
}

/// The middle of the smallest box around these places. A symmetric set has it on its mirror, or turns about it.
fn middle(cells: &[(Node, Point)]) -> Point {
    let mid = |of: fn(&Point) -> f32| {
        let places = || cells.iter().map(|(_, place)| of(place));
        (places().fold(f32::MAX, f32::min) + places().fold(f32::MIN, f32::max)) / 2.0
    };
    (mid(|place| place.0), mid(|place| place.1))
}

/// Flips every open cell and every wall about the middle: each lands on another of its kind.
fn assert_matches(maze: &Maze, symmetry: Symmetry, case: &str) {
    let about = middle(&drawn(maze, |cell| cell != VOID));
    for kind in [OPEN, BLOCK] {
        let mut places: Vec<(f32, f32)> = drawn(maze, |cell| cell == kind).into_iter().map(|(_, at)| at).collect();
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        for &(x, y) in &places {
            let y = if symmetry == Symmetry::HalfTurn { 2.0 * about.1 - y } else { y };
            let x = 2.0 * about.0 - x;
            let from = places.partition_point(|place| place.0 < x - 0.5);
            let lands = places[from..]
                .iter()
                .take_while(|place| place.0 <= x + 0.5)
                .any(|place| (place.1 - y).abs() <= 0.5);
            assert!(lands, "{case}: nothing of kind {kind} at {x},{y}");
        }
    }
}

fn shapes() -> impl Iterator<Item = (UnitShape, Symmetry)> {
    UnitShape::ALL
        .into_iter()
        .filter(|&shape| shape != UnitShape::Square)
        .flat_map(|shape| BOTH.map(|symmetry| (shape, symmetry)))
}

fn allowed() -> impl Iterator<Item = (UnitShape, Symmetry)> {
    shapes().filter(|(shape, symmetry)| symmetry.shape_refusal(*shape).is_none())
}

#[test]
fn every_shape_makes_matching_halves_without_loops() {
    let kinds = GeneratorKind::value_variants();
    let mut made = 0;
    for (place, (shape, symmetry)) in allowed().enumerate() {
        for (rows, cols) in [(9, 9), (10, 13), (13, 10), (16, 16), (21, 30), (30, 21)] {
            if symmetry.size_refusal(shape, rows, cols).is_some() {
                let small = rows * cols < 200 || shape == UnitShape::AmmannBeenker;
                assert!(small, "{shape} {symmetry} {rows}x{cols}");
                continue;
            }
            for routes in [Routes::AsMade, Routes::UpTo(1)] {
                for (turn, &generator) in kinds.iter().enumerate() {
                    // Each shape takes every generator on some size.
                    if rows * cols > 300 && !(turn + place + rows).is_multiple_of(3) {
                        continue;
                    }
                    let case = format!("{shape} {symmetry} {rows}x{cols} {generator} {routes:?}");
                    let options = GenerateOptions {
                        routes,
                        terrain: 20,
                        ..options(symmetry, generator, turn as u32)
                    };
                    let mut maze = blank_maze(shape, rows, cols, 1.0);
                    let blank = maze.clone();
                    let source = symmetry.start_cell(&maze).expect(&case);
                    let goal = options.generator.needs_destination().then(|| {
                        let mut across = drawn(&maze, |cell| cell == BLOCK).into_iter().map(|(node, _)| node);
                        across
                            .rfind(|&node| options.symmetry_refusal(&blank, &[source], Some(node)).is_none())
                            .expect(&case)
                    });
                    if let Some(refusal) = options.symmetry_refusal(&maze, &[source], goal) {
                        assert!(matches!(refusal, SymmetryRefusal::Half(_)), "{case}: {refusal:?}");
                        continue;
                    }
                    let outcome = generate_maze(&mut maze, &[source], goal, &options);
                    made += 1;
                    assert_matches(&maze, symmetry, &case);
                    assert_eq!(maze[source], OPEN, "{case}");
                    if routes == Routes::UpTo(1) || !generator.row().loops {
                        assert_perfect(&maze, source, &case);
                    }
                    let end = outcome.goal.or(goal).or_else(|| farthest_from(&maze, source)).expect(&case);
                    assert_eq!(maze[end], OPEN, "{case}");
                    // Trimming the blank first, as the window does, changes nothing.
                    let mut trimmed = blank;
                    symmetry.trim(&mut trimmed);
                    generate_maze(&mut trimmed, &[source], goal, &options);
                    assert_eq!(trimmed.data, maze.data, "{case}");
                }
            }
        }
    }
    assert!(made > 2000, "{made}");
}

/// The table in [`Symmetry::shape_refusal`] says what the drawings do.
#[test]
fn a_shape_is_refused_only_where_its_pattern_has_no_match() {
    for (shape, symmetry) in shapes() {
        let found = crate::engine::symmetry::has_halves(symmetry, shape, 28, 28);
        assert_eq!(found, symmetry.shape_refusal(shape).is_none(), "{shape} {symmetry}");
    }
}

/// How much of the grid is left once the rim is trimmed and the line drawn, and how much of what a generator makes on
/// a half stays once the halves are joined.
#[test]
fn little_of_the_grid_is_lost() {
    let cells = |maze: &Maze, kind: fn(i8) -> bool| maze.data.iter().flatten().filter(|&&cell| kind(cell)).count();
    for (shape, symmetry) in allowed() {
        let blank = blank_maze(shape, 30, 30, 1.0);
        let mut trimmed = blank.clone();
        symmetry.trim(&mut trimmed);
        let half = crate::engine::symmetry::half_of(shape, symmetry, 30, 30).unwrap();
        let [whole, kept, side] = [&blank, &trimmed, &half].map(|maze| cells(maze, |cell| cell != VOID));
        let least = if shape == UnitShape::AmmannBeenker { 80 } else { 90 };
        assert!(100 * kept >= least * whole, "{shape} {symmetry}: {kept} of {whole}");
        assert!(200 * side >= 85 * kept, "{shape} {symmetry}: two halves of {side} of {kept}");
        for generator in [GeneratorKind::Dfs, GeneratorKind::Kruskal, GeneratorKind::RandomWalk] {
            for seed in 0..12 {
                let source = symmetry.start_cell(&blank).unwrap();
                let mut maze = half.clone();
                generate_maze(&mut maze, &[source], None, &options(Symmetry::None, generator, seed));
                let alone = 2 * cells(&maze, |cell| cell == OPEN);
                for routes in [Routes::AsMade, Routes::UpTo(1)] {
                    let options = GenerateOptions {
                        routes,
                        ..options(symmetry, generator, seed)
                    };
                    let mut maze = blank.clone();
                    generate_maze(&mut maze, &[source], None, &options);
                    let joined = cells(&maze, |cell| cell == OPEN);
                    let case = format!("{shape} {symmetry} {generator} {routes:?} seed {seed}");
                    assert!(100 * joined >= 95 * alone, "{case}: {joined} of {alone}");
                }
            }
        }
    }
}

#[test]
fn an_end_can_be_anywhere_but_on_a_line_without_its_doorway() {
    for (shape, symmetry) in allowed() {
        let mut blank = blank_maze(shape, 14, 14, 1.0);
        symmetry.trim(&mut blank);
        if symmetry.size_refusal(shape, 14, 14).is_some() {
            continue;
        }
        let far = symmetry.start_cell(&blank).unwrap();
        let mut refused = 0;
        let cells = drawn(&blank, |cell| cell == BLOCK);
        for &(end, _) in cells.iter().filter(|&&(node, _)| node != far) {
            let case = format!("{shape} {symmetry} from {},{}", end.row, end.col);
            let options = GenerateOptions {
                routes: Routes::UpTo(1),
                ..options(symmetry, GeneratorKind::Dfs, 3)
            };
            for (source, goal) in [(end, far), (far, end)] {
                if let Some(refusal) = options.symmetry_refusal(&blank, &[source], Some(goal)) {
                    assert_eq!(refusal, SymmetryRefusal::EndOnLine, "{case}");
                    refused += 1;
                    continue;
                }
                let mut maze = blank.clone();
                generate_maze(&mut maze, &[source], Some(goal), &options);
                assert_eq!((maze[source], maze[goal]), (OPEN, OPEN), "{case}");
                assert_matches(&maze, symmetry, &case);
                assert_perfect(&maze, source, &case);
            }
        }
        assert!(refused < cells.len(), "{shape} {symmetry}: {refused} of {}", 2 * cells.len());
    }
}

#[test]
fn a_start_nobody_picked_is_before_the_middle_and_the_goal_past_it() {
    for (shape, symmetry) in allowed() {
        let mut maze = blank_maze(shape, 24, 24, 1.0);
        let source = symmetry.start_cell(&maze).unwrap();
        let outcome = generate_maze(
            &mut maze,
            &[source],
            None,
            &GenerateOptions {
                routes: Routes::UpTo(1),
                ..options(symmetry, GeneratorKind::Dfs, 5)
            },
        );
        let cells = drawn(&maze, |cell| cell != VOID);
        let about = middle(&cells);
        let at = |node: Node| cells.iter().find(|(cell, _)| *cell == node).unwrap().1;
        // A half turn may be cut across instead.
        let side = |node: Node, level: bool| {
            let (x, y) = at(node);
            if level { y.total_cmp(&about.1) } else { x.total_cmp(&about.0) }
        };
        let goal = outcome.goal.unwrap();
        let levels = if symmetry == Symmetry::HalfTurn {
            &[false, true][..]
        } else {
            &[false][..]
        };
        let apart = |&level: &bool| (side(source, level), side(goal, level)) == (Ordering::Less, Ordering::Greater);
        assert!(levels.iter().any(apart), "{shape} {symmetry}: {source:?} to {goal:?}");
    }
}

/// Links carry a seed, so what one makes must stay the same.
#[test]
fn symmetric_seeds_keep_their_mazes_on_every_shape() {
    let mut each = vec![];
    let found = BOTH.map(|symmetry| {
        let mut all = String::new();
        for (shape, _) in allowed().filter(|&(_, other)| other == symmetry) {
            let mut maze = blank_maze(shape, 20, 27, 1.0);
            let source = symmetry.start_cell(&maze).unwrap();
            let options = GenerateOptions {
                routes: Routes::UpTo(2),
                braid: 20,
                ..options(symmetry, GeneratorKind::Dfs, 7)
            };
            generate_maze(&mut maze, &[source], None, &options);
            let text = crate::file::maze_text(&maze);
            each.push(format!("{shape} {symmetry} {:#018x}", fnv(text.as_bytes())));
            all += &text;
        }
        fnv(all.as_bytes())
    });
    let kept = [0xeebe_55f1_7e7e_841f, 0x3ea5_9a57_2852_2e6c];
    assert_eq!(found, kept, "{found:#x?}\n{}", each.join("\n"));
}

#[test]
fn watching_a_shape_ends_with_the_maze_made_at_once() {
    for (shape, symmetry) in allowed() {
        let case = format!("{shape} {symmetry}");
        if symmetry.size_refusal(shape, 20, 21).is_some() {
            continue;
        }
        let options = options(symmetry, GeneratorKind::Dfs, 3);
        let mut whole = blank_maze(shape, 20, 21, 1.0);
        let mut watched = whole.clone();
        let source = symmetry.start_cell(&whole).expect(&case);
        generate_maze(&mut whole, &[source], None, &options);
        let (_, steps) = generating(&mut watched, &[source], None, &options).traced();
        assert_eq!(watched.data, whole.data, "{case}");
        // Each step shows a cell and its match, which is in the other half.
        let about = middle(&drawn(&whole, |cell| cell != VOID));
        let places = drawn(&whole, |cell| cell != VOID);
        let mut sides = [false; 2];
        for (node, _) in steps.iter().take(20).flat_map(|step| &step.shown) {
            let (_, at) = places.iter().find(|(place, _)| place == node).expect(&case);
            let first = if (at.0 - about.0).abs() > 0.5 { at.0 < about.0 } else { at.1 < about.1 };
            sides[usize::from(first)] = true;
        }
        assert_eq!(sides, [true; 2], "{case}: only one half grew");
    }
}
