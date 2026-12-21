//! Floors: mazes stacked top to bottom in one grid, joined by stairs.

use super::*;
use crate::engine::{Move, stacked_blank};
use crate::maze::heuristics::Heuristic;
use crate::maze::{VOID, Wrap, solver};

const TREES: [GeneratorKind; 3] = [GeneratorKind::Dfs, GeneratorKind::Kruskal, GeneratorKind::GrowingTree];

fn stacked(shape: UnitShape, generator: GeneratorKind, seed: u32, floors: usize, stairs: u8) -> (Maze, Node) {
    let mut maze = stacked_blank(shape, 9, 11, Wrap::None, floors, 1.0).unwrap();
    let source = crate::engine::middle_cell(&maze).unwrap();
    let options = GenerateOptions {
        seed,
        stairs,
        ..generate_options(generator)
    };
    generate_maze(&mut maze, &[source], None, &options);
    (maze, source)
}

fn open_cells(maze: &Maze) -> Vec<Node> {
    let factory = maze.factory();
    (0..maze.rows() * maze.cols())
        .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
        .filter(|&node| maze[node] == OPEN)
        .collect()
}

/// The open cells reached from `from`, and the links between open cells, each counted once.
fn reach_and_links(maze: &Maze, from: Node) -> (usize, usize) {
    let links: usize = open_cells(maze)
        .iter()
        .map(|node| node.neighbours_open_iter(maze, &maze.unit_shape).count())
        .sum();
    let mut seen = std::collections::HashSet::from([from]);
    let mut queue = vec![from];
    while let Some(node) = queue.pop() {
        for next in node.neighbours_open_iter(maze, &maze.unit_shape) {
            if seen.insert(next) {
                queue.push(next);
            }
        }
    }
    (seen.len(), links / 2)
}

#[test]
fn every_floor_is_carved_apart_and_one_stair_keeps_the_stack_a_tree() {
    for shape in [UnitShape::Square, UnitShape::Hexagon] {
        for generator in TREES {
            for seed in 1..4 {
                let case = format!("{shape} {generator} seed {seed}");
                let (maze, source) = stacked(shape, generator, seed, 3, 1);
                assert_eq!(maze.floors(), 3, "{case}");
                let band = maze.floor_band();
                for floor in 1..3 {
                    assert!(maze.data[floor * band - 1].iter().all(|&cell| cell == VOID), "{case}: row between floors");
                }
                for floor in 0..3 {
                    assert!(maze.floor_rows(floor).any(|row| maze.data[row].contains(&OPEN)), "{case}: floor {floor}");
                }
                assert_eq!(maze.live_stairs().count(), 2, "{case}");
                let open = open_cells(&maze);
                let (reached, links) = reach_and_links(&maze, source);
                assert_eq!(reached, open.len(), "{case}: a cell is cut off");
                assert_eq!(links, open.len() - 1, "{case}: a loop was made");
            }
        }
    }
}

#[test]
fn every_solver_climbs_the_stairs_to_the_top_floor() {
    for shape in [UnitShape::Square, UnitShape::Hexagon] {
        let (maze, _) = stacked(shape, GeneratorKind::Dfs, 7, 3, 1);
        let open = open_cells(&maze);
        let start = *open.iter().find(|&&n| maze.floor_of(n) == 0).unwrap();
        let goal = *open.iter().rev().find(|&&n| maze.floor_of(n) == 2).unwrap();
        let shortest = solver::bfs(&maze, start, goal).run();
        assert!(!shortest.is_empty(), "{shape}");
        assert!(!Heuristic::Manhattan.safe_for(&maze), "{shape}: stairs break planar estimates");
        for &kind in SolverKind::value_variants() {
            let options = SolveOptions {
                heuristic: Heuristic::Auto,
                ..solve_options(kind)
            };
            let path = solve_maze(&maze, start, goal, &options);
            let case = format!("{shape} {kind}");
            if path.is_empty() && kind.row().walk == crate::engine::catalog::Walk::Wander {
                continue;
            }
            assert_route(&maze, &path, start, goal, &case);
            assert_eq!(path.len(), shortest.len(), "{case}");
            let climbs = path.windows(2).filter(|w| maze.floor_of(w[0]) != maze.floor_of(w[1])).count();
            assert_eq!(climbs, 2, "{case}: one stair per floor");
        }
    }
}

#[test]
fn more_stairs_make_loops_and_one_floor_changes_nothing() {
    let (maze, source) = stacked(UnitShape::Square, GeneratorKind::Dfs, 2, 2, 3);
    assert_eq!(maze.live_stairs().count(), 3);
    let (_, links) = reach_and_links(&maze, source);
    assert_eq!(links, open_cells(&maze).len() + 1, "two stairs beyond the first are two loops");
    // One floor: the same maze as before floors, no setting and no draws.
    let (one, _) = stacked(UnitShape::Square, GeneratorKind::Dfs, 2, 1, 5);
    let mut plain = crate::engine::blank_maze(UnitShape::Square, 9, 11, 1.0);
    let source = crate::engine::middle_cell(&plain).unwrap();
    generate_maze(
        &mut plain,
        &[source],
        None,
        &GenerateOptions {
            seed: 2,
            ..generate_options(GeneratorKind::Dfs)
        },
    );
    assert_eq!(crate::file::maze_text(&one), crate::file::maze_text(&plain));
    assert!(!crate::file::maze_text(&one).contains("floors"));
}

#[test]
fn a_maze_of_floors_reads_back_and_bad_stairs_or_floors_are_dropped() {
    let (maze, _) = stacked(UnitShape::Hexagon, GeneratorKind::Kruskal, 4, 3, 2);
    let text = crate::file::maze_text(&maze);
    let head = text.lines().next().unwrap();
    assert!(head.contains(" floors=3") && head.contains(" stairs="), "{head}");
    let back = crate::file::parse_maze(&text).unwrap();
    assert_eq!(back.floors(), 3);
    assert_eq!(back.stairs().collect::<Vec<_>>(), maze.stairs().collect::<Vec<_>>());
    assert!(!back.settings.contains_key("stairs"));
    assert_eq!(crate::file::maze_text(&back), text);
    // Two floors of two rows: a stair on the top floor's rows only; others are dropped.
    let odd = "square floors=2 stairs=0,0/1,2/2,1/3,1/9,9/x/1,\n1 1 1\n1 1 1\n-1 -1 -1\n1 1 1\n1 1 1\n";
    let read = crate::file::parse_maze(odd).unwrap();
    assert_eq!(read.floors(), 2);
    assert_eq!(read.stairs().map(|(n, m)| (n.row, n.col, m.row)).collect::<Vec<_>>(), [(0, 0, 3), (1, 2, 4)]);
    // Floors that do not fit the rows, the shape or the edges count as one.
    let misfit = crate::file::parse_maze("square floors=2 stairs=0,0\n1 1\n1 1\n1 1\n1 1\n").unwrap();
    assert_eq!(misfit.floors(), 1);
    assert!(misfit.stairs().next().is_none());
    let triangle = crate::file::parse_maze("triangle floors=2\n1 1\n1 1\n-1 -1\n1 1\n1 1\n").unwrap();
    assert_eq!(triangle.floors(), 1);
}

#[test]
fn floors_are_refused_where_they_cannot_stack() {
    assert!(stacked_blank(UnitShape::Triangle, 9, 9, Wrap::None, 2, 1.0).is_err());
    assert!(stacked_blank(UnitShape::Square, 9, 9, Wrap::Horizontal, 2, 1.0).is_err());
    assert!(stacked_blank(UnitShape::Square, 9, 9, Wrap::None, 9, 1.0).is_err());
    let blank = stacked_blank(UnitShape::Square, 9, 9, Wrap::None, 2, 1.0).unwrap();
    assert!(GeneratorKind::Dfs.refusal(&blank, 1).is_none());
    let rooms = GeneratorKind::value_variants()
        .iter()
        .filter(|kind| kind.refusal(&blank, 1).is_some())
        .count();
    assert!(rooms > 0, "plain-grid generators are refused");
    // A hexagon floor and the row after it span whole repeats of its rows.
    let hex = stacked_blank(UnitShape::Hexagon, 8, 9, Wrap::None, 2, 1.0).unwrap();
    assert_eq!(hex.floors(), 2);
    assert!(hex.floor_band().is_multiple_of(2));
}

#[test]
fn thinning_loops_and_braiding_keep_every_floor_reachable() {
    for seed in 1..6 {
        let mut maze = stacked_blank(UnitShape::Square, 9, 11, Wrap::None, 3, 1.0).unwrap();
        let source = crate::engine::middle_cell(&maze).unwrap();
        let options = GenerateOptions {
            seed,
            sparse: 60,
            braid: 50,
            max_extra_cycles: 4,
            ..generate_options(GeneratorKind::Dfs)
        };
        generate_maze(&mut maze, &[source], None, &options);
        let (reached, _) = reach_and_links(&maze, source);
        assert_eq!(reached, open_cells(&maze).len(), "seed {seed}");
        assert_eq!(maze.live_stairs().count(), 2, "seed {seed}");
    }
}

#[test]
fn a_player_takes_stairs_on_their_own_key_and_never_by_an_arrow() {
    let (maze, _) = stacked(UnitShape::Square, GeneratorKind::Dfs, 3, 2, 1);
    let (lower, upper) = maze.live_stairs().next().unwrap();
    let goal = *open_cells(&maze).iter().rev().find(|&&n| n != upper && n != lower).unwrap();
    let mut play = crate::engine::Play::new(&maze, lower, goal).unwrap();
    for quarter in 0..4 {
        let angle = quarter as f32 * std::f32::consts::FRAC_PI_2;
        let mut tried = crate::engine::Play::new(&maze, lower, goal).unwrap();
        if tried.play(&maze, Move::Toward(angle)) {
            assert_ne!(tried.position(), upper, "an arrow took the stair");
        }
    }
    assert!(play.play(&maze, Move::Climb));
    assert_eq!(play.position(), upper);
    assert!(play.play(&maze, Move::Climb), "and back down");
    assert_eq!(play.position(), lower);
}
