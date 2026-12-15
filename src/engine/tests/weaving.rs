//! Weave crossings: tunnels under bridges on flat square grids.

use super::*;
use crate::engine::wrapped_blank;
use crate::maze::heuristics::Heuristic;
use crate::maze::weave::Axis;
use crate::maze::{Wrap, solver};

const TREES: [GeneratorKind; 3] = [GeneratorKind::Dfs, GeneratorKind::Kruskal, GeneratorKind::GrowingTree];

fn woven(generator: GeneratorKind, seed: u32, weave: u8) -> (Maze, Node) {
    let mut maze = Maze::new(UnitShape::Square, 21, 21, BLOCK);
    let source = maze.factory().at(10, 10).unwrap();
    let options = GenerateOptions {
        seed,
        weave,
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
    let open = open_cells(maze);
    let links: usize = open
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
fn links_are_mutual_and_tunnels_skip_their_bridge() {
    let (maze, _) = woven(GeneratorKind::Dfs, 3, 100);
    let crossings: Vec<(Node, Axis)> = maze.crossings().collect();
    assert!(!crossings.is_empty());
    for node in open_cells(&maze) {
        for next in node.neighbours_open_iter(&maze, &maze.unit_shape) {
            assert!(next.neighbours_open_iter(&maze, &maze.unit_shape).any(|back| back == node), "{node:?} {next:?}");
        }
    }
    for (bridge, axis) in crossings {
        let (dr, dc) = axis.step();
        let end = |sign: isize| {
            let row = bridge.row.checked_add_signed(dr * sign).unwrap();
            maze.factory()
                .at(row, bridge.col.checked_add_signed(dc * sign).unwrap())
                .unwrap()
        };
        let (near, far) = (end(-1), end(1));
        let from_bridge: Vec<Node> = bridge.neighbours_open_iter(&maze, &maze.unit_shape).collect();
        assert_eq!(from_bridge.len(), 2, "a bridge carries one straight passage");
        assert!(!from_bridge.contains(&near) && !from_bridge.contains(&far));
        assert!(near.neighbours_open_iter(&maze, &maze.unit_shape).any(|n| n == far), "the tunnel joins its ends");
        assert!(!near.neighbours_open_iter(&maze, &maze.unit_shape).any(|n| n == bridge));
    }
}

#[test]
fn a_woven_tree_stays_a_tree_and_every_solver_walks_it() {
    for generator in TREES {
        for seed in 1..4 {
            let (maze, source) = woven(generator, seed, 60);
            let case = format!("{generator} seed {seed}");
            assert!(maze.is_woven(), "{case}: no crossing laid");
            let open = open_cells(&maze);
            let (reached, links) = reach_and_links(&maze, source);
            assert_eq!(reached, open.len(), "{case}: a cell is cut off");
            assert_eq!(links, open.len() - 1, "{case}: a loop was made");
            // A goal past a tunnel: the farthest open cell from the source.
            let goal = *open
                .iter()
                .max_by_key(|&&n| solver::bfs(&maze, source, n, &mut None).len())
                .unwrap();
            let shortest = solver::bfs(&maze, source, goal, &mut None);
            for &kind in SolverKind::value_variants() {
                let options = SolveOptions {
                    heuristic: Heuristic::Auto,
                    ..solve_options(kind)
                };
                let path = solve_maze(&maze, source, goal, &options);
                let case = format!("{case} {kind}");
                if path.is_empty() && matches!(kind, SolverKind::Pledge | SolverKind::RandomMouse) {
                    continue;
                }
                assert_route(&maze, &path, source, goal, &case);
                // A tree has one route, which every solver must find.
                assert_eq!(path.len(), shortest.len(), "{case}");
            }
        }
    }
}

#[test]
fn a_route_through_a_tunnel_is_one_step_and_guided_heuristics_turn_unsafe() {
    // Two passages crossing at (2, 2): one across row 2, the other down column 2 under it.
    let mut maze = Maze::new(UnitShape::Square, 5, 5, BLOCK);
    let factory = maze.factory();
    for i in 0..5 {
        maze[factory.at(2, i).unwrap()] = OPEN;
        maze[factory.at(i, 2).unwrap()] = OPEN;
    }
    maze.set_crossing(factory.at(2, 2).unwrap(), Some(Axis::Down));
    let (top, bottom) = (factory.at(0, 2).unwrap(), factory.at(4, 2).unwrap());
    let (left, right) = (factory.at(2, 0).unwrap(), factory.at(2, 4).unwrap());
    assert_eq!(solver::bfs(&maze, top, bottom, &mut None).len(), 4, "under the bridge: 1, 3 then 4");
    assert_eq!(solver::bfs(&maze, left, right, &mut None).len(), 5);
    assert!(solver::bfs(&maze, top, left, &mut None).is_empty(), "the passages do not meet");
    assert!(!Heuristic::Manhattan.safe_for(&maze));
    assert!(Heuristic::Dijkstra.safe_for(&maze));
    // Estimates that stay safe across a tunnel find the one-step way under it.
    for heuristic in [Heuristic::Auto, Heuristic::Geometric, Heuristic::Landmarks] {
        let options = SolveOptions {
            heuristic,
            ..solve_options(SolverKind::AStar)
        };
        assert_eq!(solve_maze(&maze, top, bottom, &options).len(), 4, "{heuristic:?}");
    }
    // Closing the bridge by hand takes the tunnel with it.
    maze[factory.at(2, 2).unwrap()] = BLOCK;
    assert!(!maze.is_woven());
    assert!(solver::bfs(&maze, top, bottom, &mut None).is_empty());
}

#[test]
fn no_weave_draws_nothing_extra_and_only_flat_squares_weave() {
    for generator in TREES {
        let (plain, _) = woven(generator, 7, 0);
        let mut maze = Maze::new(UnitShape::Square, 21, 21, BLOCK);
        let source = maze.factory().at(10, 10).unwrap();
        generate_maze(
            &mut maze,
            &[source],
            None,
            &GenerateOptions {
                seed: 7,
                ..generate_options(generator)
            },
        );
        assert_eq!(plain.data, maze.data, "{generator}");
        assert!(!plain.is_woven());
    }
    for (shape, wrap) in [(UnitShape::Hexagon, Wrap::None), (UnitShape::Square, Wrap::Both)] {
        let mut maze = wrapped_blank(shape, 12, 12, wrap, 1.0).unwrap();
        let source = maze.factory().at(6, 6).unwrap();
        let options = GenerateOptions {
            weave: 100,
            ..generate_options(GeneratorKind::Dfs)
        };
        generate_maze(&mut maze, &[source], None, &options);
        assert!(maze.crossings().next().is_none(), "{shape} {wrap}");
        assert!(crate::maze::weave::refusal(&maze).is_some());
    }
}

#[test]
fn a_woven_maze_file_reads_back_woven_and_bad_crossings_are_dropped() {
    let (maze, _) = woven(GeneratorKind::Dfs, 5, 80);
    let text = crate::file::maze_text(&maze);
    assert!(text.lines().next().unwrap().contains(" weave="), "{text}");
    let back = crate::file::parse_maze(&text).unwrap();
    assert_eq!(back.crossings().collect::<Vec<_>>(), maze.crossings().collect::<Vec<_>>());
    assert!(!back.settings.contains_key("weave"));
    assert_eq!(crate::file::maze_text(&back), text);
    // Off the grid, on its edge, malformed or on another shape: left out, never a panic.
    let odd = "square weave=0,0a/9,9d/1,1x/zz/1,1a/,a\n1 1 1\n1 1 1\n1 1 1\n";
    let read = crate::file::parse_maze(odd).unwrap();
    assert_eq!(read.crossings().map(|(n, a)| (n.row, n.col, a)).collect::<Vec<_>>(), [(1, 1, Axis::Across)]);
    let hex = crate::file::parse_maze("hexagon weave=1,1a\n1 1 1\n1 1 1\n1 1 1\n").unwrap();
    assert!(hex.crossings().next().is_none());
}
