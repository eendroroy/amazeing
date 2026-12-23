//! Symmetric mazes: the halves match cell by cell, and what held for a maze without symmetry still holds.

use super::*;
use crate::engine::{Generation, Progress, maze_stats, start_cell};
use crate::golden::fnv;
use crate::maze::cycles::count_routes;
use crate::maze::{VOID, Wrap};

pub(super) const BOTH: [Symmetry; 2] = [Symmetry::Mirrored, Symmetry::HalfTurn];

fn square(rows: usize, cols: usize) -> Maze {
    Maze::new(UnitShape::Square, rows, cols, BLOCK)
}

pub(super) fn options(symmetry: Symmetry, generator: GeneratorKind, seed: u32) -> GenerateOptions {
    GenerateOptions {
        symmetry,
        seed,
        ..generate_options(generator)
    }
}

fn twin(maze: &Maze, symmetry: Symmetry, row: usize, col: usize) -> (usize, usize) {
    let row = if symmetry == Symmetry::HalfTurn { maze.rows() - 1 - row } else { row };
    (row, maze.cols() - 1 - col)
}

fn assert_symmetric(maze: &Maze, symmetry: Symmetry, case: &str) {
    for row in 0..maze.rows() {
        for col in 0..maze.cols() {
            let (r, c) = twin(maze, symmetry, row, col);
            assert_eq!(maze.data[row][col], maze.data[r][c], "{case}: {row},{col}");
            assert_eq!(maze.terrain(row, col), maze.terrain(r, c), "{case}: terrain of {row},{col}");
        }
    }
}

/// Open cells, and links between them.
fn cells_and_links(maze: &Maze) -> (usize, usize) {
    let factory = maze.factory();
    let open: Vec<Node> = (0..maze.rows() * maze.cols())
        .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
        .filter(|&node| maze[node] == OPEN)
        .collect();
    let links: usize = open
        .iter()
        .map(|node| node.neighbours_open_iter(maze, &maze.unit_shape).count())
        .sum();
    (open.len(), links / 2)
}

/// All open cells are joined, without a loop.
pub(super) fn assert_perfect(maze: &Maze, from: Node, case: &str) {
    let reached = crate::engine::reach::distances(maze, from).iter().flatten().count();
    let (open, links) = cells_and_links(maze);
    assert_eq!((reached, links), (open, open - 1), "{case}");
    assert_eq!(maze_stats(maze).loops, 0, "{case}");
}

/// The second half starts past the middle of the side the halves lie across.
fn sides(maze: &Maze, symmetry: Symmetry, node: Node) -> std::cmp::Ordering {
    let upright = symmetry == Symmetry::Mirrored || !maze.rows().is_multiple_of(2);
    let (deep, width) = if upright { (node.col, maze.cols()) } else { (node.row, maze.rows()) };
    (2 * deep + 1).cmp(&width)
}

#[test]
fn every_generator_makes_matching_halves_without_loops_on_odd_and_even_sizes() {
    let mut made = 0;
    for &generator in GeneratorKind::value_variants() {
        for symmetry in BOTH {
            for (rows, cols) in [(21, 21), (21, 22), (22, 21), (22, 22), (20, 43), (43, 20), (41, 61)] {
                for routes in [Routes::AsMade, Routes::UpTo(1)] {
                    for seed in 0..3 {
                        let case = format!("{generator} {symmetry} {rows}x{cols} {routes:?} seed {seed}");
                        let options = GenerateOptions {
                            routes,
                            ..options(symmetry, generator, seed)
                        };
                        let mut maze = square(rows, cols);
                        let source = symmetry.start_cell(&maze).or_else(|| start_cell(&maze)).unwrap();
                        let destination = options.generator.needs_destination().then(|| {
                            let (row, col) = twin(&maze, symmetry, source.row, source.col);
                            maze.factory().at(row, col).unwrap()
                        });
                        if options.symmetry_refusal(&maze, &[source], destination).is_some() {
                            continue;
                        }
                        let outcome = generate_maze(&mut maze, &[source], destination, &options);
                        made += 1;
                        assert_symmetric(&maze, symmetry, &case);
                        assert_eq!(maze[source], OPEN, "{case}");
                        if routes == Routes::UpTo(1) || !generator.row().loops {
                            assert_perfect(&maze, source, &case);
                        }
                        // Left to itself, the goal is on the other half.
                        let goal = outcome.goal.or_else(|| farthest_from(&maze, source)).expect(&case);
                        assert_eq!(maze[goal], OPEN, "{case}");
                        assert_eq!(
                            sides(&maze, symmetry, goal),
                            sides(&maze, symmetry, source).reverse(),
                            "{case}: {source:?} to {goal:?}"
                        );
                    }
                }
            }
        }
    }
    assert!(made > 1500, "{made}");
}

/// Joining the halves and the ends takes a few cells of what the generator made, not whole branches.
#[test]
fn next_to_nothing_of_a_half_is_lost() {
    let carving = [GeneratorKind::Dfs, GeneratorKind::Prim, GeneratorKind::Kruskal, GeneratorKind::RandomWalk];
    let rooms = [GeneratorKind::Wilson, GeneratorKind::RecursiveDivision, GeneratorKind::Eller];
    for generator in carving.into_iter().chain(rooms) {
        for symmetry in BOTH {
            let mut totals = (0, 0);
            for seed in 0..40 {
                let blank = square(21, 40);
                let factory = blank.factory();
                let source = factory.at(3, 5).unwrap();
                // Anywhere at all, so often a wall.
                let goal = factory.at((seed as usize * 7) % 21, 22 + (seed as usize * 5) % 18).unwrap();
                let asked = GenerateOptions {
                    routes: Routes::UpTo(1),
                    ..options(symmetry, generator, seed)
                };
                let case = format!("{generator} {symmetry} seed {seed} to {goal:?}");
                let mut half = square(21, 19);
                let root = half.factory().at(3, 5).unwrap();
                generate_maze(&mut half, &[root], None, &options(Symmetry::None, generator, seed));
                let mut maze = blank;
                generate_maze(&mut maze, &[source], Some(goal), &asked);
                let (kept, made) = (maze_stats(&maze).open, 2 * maze_stats(&half).open);
                assert!(kept * 10 >= made * 9, "{case}: {kept} of {made}");
                totals = (totals.0 + kept, totals.1 + made);
            }
            assert!(totals.0 * 100 >= totals.1 * 99, "{generator} {symmetry}: {totals:?}");
        }
    }
}

#[test]
fn picked_ends_stay_open_wherever_they_are() {
    let mut random = Random::new(3);
    let mut made = 0;
    for generator in [GeneratorKind::Dfs, GeneratorKind::Kruskal, GeneratorKind::Wilson, GeneratorKind::AStar] {
        for symmetry in BOTH {
            for round in 0..150 {
                let (rows, cols) = (3 + random.below(12), 3 + random.below(12));
                let mut maze = square(rows, cols);
                let factory = maze.factory();
                let mut pick = || factory.at(random.below(rows), random.below(cols)).unwrap();
                let (source, goal) = (pick(), pick());
                let options = GenerateOptions {
                    routes: Routes::UpTo(1),
                    ..options(symmetry, generator, round)
                };
                if source == goal || options.symmetry_refusal(&maze, &[source], Some(goal)).is_some() {
                    continue;
                }
                let case = format!("{generator} {symmetry} {rows}x{cols} {source:?} to {goal:?}");
                let outcome = generate_maze(&mut maze, &[source], Some(goal), &options);
                assert_eq!(outcome.goal, Some(goal), "{case}");
                assert_symmetric(&maze, symmetry, &case);
                assert_perfect(&maze, source, &case);
                assert_eq!((maze[source], maze[goal]), (OPEN, OPEN), "{case}");
                made += 1;
            }
        }
    }
    assert!(made > 600, "{made}");
}

#[test]
fn a_start_in_the_middle_is_the_doorway() {
    for symmetry in BOTH {
        for (rows, cols) in [(9, 9), (9, 10), (15, 21)] {
            let mut maze = square(rows, cols);
            let middle = start_cell(&maze).unwrap();
            generate_maze(&mut maze, &[middle], None, &options(symmetry, GeneratorKind::Dfs, 4));
            let case = format!("{symmetry} {rows}x{cols}");
            assert_symmetric(&maze, symmetry, &case);
            assert_perfect(&maze, middle, &case);
            assert_eq!(maze[middle], OPEN, "{case}");
        }
    }
}

#[test]
fn alternate_routes_loops_braid_sparse_and_terrain_hold_on_the_whole_maze() {
    for symmetry in BOTH {
        for limit in 1..=6u8 {
            for seed in 0..4 {
                let options = GenerateOptions {
                    routes: Routes::UpTo(limit),
                    max_extra_cycles: 3,
                    braid: 30,
                    sparse: 10,
                    terrain: 25,
                    ..options(symmetry, GeneratorKind::Dfs, seed)
                };
                let case = format!("{symmetry} {limit} routes seed {seed}");
                let mut maze = square(25, 31);
                let source = symmetry.start_cell(&maze).unwrap();
                let goal = generate_maze(&mut maze, &[source], None, &options).goal.unwrap();
                assert_symmetric(&maze, symmetry, &case);
                assert!(maze.has_terrain(), "{case}");
                let routes = count_routes(&maze, source, goal, 100);
                assert!((1..=usize::from(limit)).contains(&routes), "{case}: {routes}");
                assert!(maze_stats(&maze).loops > 0, "{case}");
            }
        }
        // Without a limit, each half takes half of the loops.
        let options = GenerateOptions {
            max_extra_cycles: 6,
            ..options(symmetry, GeneratorKind::Prim, 2)
        };
        let mut maze = square(25, 31);
        let source = symmetry.start_cell(&maze).unwrap();
        let outcome = generate_maze(&mut maze, &[source], None, &options);
        assert_symmetric(&maze, symmetry, "loops");
        assert_eq!((maze_stats(&maze).loops, outcome.notes.len()), (6, 0), "{symmetry}");
    }
}

#[test]
fn a_watched_maze_grows_in_both_halves_and_ends_as_the_one_made_at_once() {
    for symmetry in BOTH {
        for generator in [GeneratorKind::Dfs, GeneratorKind::Kruskal, GeneratorKind::Eller, GeneratorKind::Cellular] {
            let case = format!("{symmetry} {generator}");
            let blank = square(17, 24);
            let source = symmetry.start_cell(&blank).unwrap();
            let options = options(symmetry, generator, 8);
            let mut whole = blank.clone();
            generate_maze(&mut whole, &[source], None, &options);

            let mut watched = blank.clone();
            let (_, steps) = generating(&mut watched, &[source], None, &options).traced();
            assert_eq!(watched.data, whole.data, "{case}");
            assert!(steps.len() > 20, "{case}");
            for step in &steps[..20] {
                let shown: std::collections::HashSet<_> =
                    step.shown.iter().map(|&(node, rank)| (node.row, node.col, rank)).collect();
                assert!(!shown.is_empty(), "{case}");
                for &(row, col, rank) in &shown {
                    let (row, col) = twin(&blank, symmetry, row, col);
                    assert!(shown.contains(&(row, col, rank)), "{case}");
                }
            }

            let selection = Selection::new(Some(source), None);
            let mut run = Generation::default();
            assert!(run.start(blank, &selection, options), "{case}");
            let made = loop {
                match run.poll(7, &selection).1 {
                    Progress::Running => {}
                    Progress::Finished(made) => break made,
                    Progress::Failed => panic!("{case}: failed"),
                }
            };
            assert_eq!(made.maze.data, whole.data, "{case}");
        }
    }
}

#[test]
fn what_cannot_be_symmetric_is_refused_with_its_reason() {
    let refusal = |maze: &Maze, symmetry, generator, ends: &[(usize, usize)]| {
        let ends: Vec<Node> = ends.iter().map(|&(row, col)| maze.factory().at(row, col).unwrap()).collect();
        options(symmetry, generator, 1).symmetry_refusal(maze, &ends[..1], ends.get(1).copied())
    };
    let (dfs, corner) = (GeneratorKind::Dfs, [(0, 0)]);
    let (mirrored, turned) = (Symmetry::Mirrored, Symmetry::HalfTurn);
    let mut holed = crate::engine::blank_maze(UnitShape::Hexagon, 9, 9, 1.0);
    holed.data[4][2] = VOID;
    let mut wrapped = square(9, 9);
    wrapped.set_wrap(Wrap::Horizontal);
    let mut cut = square(9, 9);
    cut.data[0][4] = VOID;
    for maze in [&holed, &wrapped, &cut] {
        assert_eq!(refusal(maze, mirrored, dfs, &corner), Some(SymmetryRefusal::NotPlain));
        assert_eq!(refusal(maze, Symmetry::None, dfs, &corner), None);
    }
    let woven = GenerateOptions {
        weave: 10,
        ..options(mirrored, dfs, 1)
    };
    let start = square(9, 9).factory().at(0, 0).unwrap();
    assert_eq!(woven.symmetry_refusal(&square(9, 9), &[start], None), Some(SymmetryRefusal::NotPlain));

    assert_eq!(refusal(&square(9, 2), mirrored, dfs, &corner), Some(SymmetryRefusal::TooSmall));
    assert_eq!(refusal(&square(1, 3), mirrored, dfs, &corner), None);
    assert_eq!(refusal(&square(1, 1), turned, dfs, &corner), Some(SymmetryRefusal::TooSmall));
    assert_eq!(refusal(&square(3, 1), turned, dfs, &corner), None);
    assert_eq!(refusal(&square(8, 10), turned, dfs, &corner), Some(SymmetryRefusal::EvenSides));
    assert_eq!(refusal(&square(8, 10), mirrored, dfs, &corner), None);

    // One end on the middle line is the doorway of a mirrored maze; a half turn has it in the middle.
    assert_eq!(refusal(&square(9, 9), mirrored, dfs, &[(2, 4), (0, 0)]), None);
    assert_eq!(refusal(&square(9, 9), mirrored, dfs, &[(2, 4), (6, 4)]), Some(SymmetryRefusal::EndOnLine));
    assert_eq!(refusal(&square(9, 9), turned, dfs, &[(4, 4), (0, 0)]), None);
    assert_eq!(refusal(&square(9, 9), turned, dfs, &[(2, 4), (0, 0)]), Some(SymmetryRefusal::EndOnLine));

    // A generator needs its room on half of the grid.
    let classical = GeneratorKind::Classical;
    assert_eq!(classical.refusal(&square(20, 20), 1), None);
    assert!(matches!(refusal(&square(20, 20), mirrored, classical, &corner), Some(SymmetryRefusal::Half(_))));
    assert_eq!(refusal(&square(20, 40), mirrored, classical, &corner), None);
}

/// Kept here and not in the seeds' golden file, which pins what mazes without symmetry are.
#[test]
fn symmetric_seeds_keep_their_mazes() {
    let hash = |symmetry: Symmetry, generator| {
        let mut maze = square(21, 26);
        let source = symmetry.start_cell(&maze).unwrap();
        let options = GenerateOptions {
            routes: Routes::UpTo(2),
            braid: 20,
            ..options(symmetry, generator, 7)
        };
        generate_maze(&mut maze, &[source], None, &options);
        fnv(crate::file::maze_text(&maze).as_bytes())
    };
    let found = BOTH.map(|symmetry| [GeneratorKind::Dfs, GeneratorKind::Wilson].map(|kind| hash(symmetry, kind)));
    let kept = [[0x8bab_0157_2686_5a10, 0xfa93_1fdf_1db4_b836], [0x8a89_7b81_4bc0_cb60, 0xec47_4252_ca3b_1906]];
    assert_eq!(found, kept, "{found:#x?}");
}
