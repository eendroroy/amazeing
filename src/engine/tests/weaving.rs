//! Weave crossings: tunnels under bridges on flat square and hexagon grids.

use super::*;
use crate::engine::wrapped_blank;
use crate::maze::heuristics::Heuristic;
use crate::maze::weave::Axis;
use crate::maze::{Wrap, solver};

const TREES: [GeneratorKind; 3] = [GeneratorKind::Dfs, GeneratorKind::Kruskal, GeneratorKind::GrowingTree];

const SHAPES: [UnitShape; 2] = [UnitShape::Square, UnitShape::Hexagon];

fn woven(shape: UnitShape, generator: GeneratorKind, seed: u32, weave: u8) -> (Maze, Node) {
    let mut maze = Maze::new(shape, 21, 21, BLOCK);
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
    for shape in SHAPES {
        let (maze, _) = woven(shape, GeneratorKind::Dfs, 3, 100);
        let ways = |node: Node| -> Vec<Node> { node.neighbours_open_iter(&maze, &shape).collect() };
        for node in open_cells(&maze) {
            for next in ways(node) {
                assert!(ways(next).contains(&node), "{shape} {node:?} {next:?}");
            }
        }
        let crossings: Vec<(Node, Axis)> = maze.crossings().collect();
        assert!(!crossings.is_empty());
        for (bridge, axis) in crossings {
            let end = |forwards: bool| {
                let (dr, dc) = axis.step(bridge.row, forwards);
                let row = bridge.row.checked_add_signed(dr).unwrap();
                let end = maze.factory().at(row, bridge.col.checked_add_signed(dc).unwrap()).unwrap();
                assert!(bridge.neighbours_iter(&shape).any(|next| next == end), "{shape} {axis:?}");
                end
            };
            let (near, far) = (end(false), end(true));
            let over = ways(bridge);
            assert_eq!(over.len(), 2, "a bridge carries one straight passage");
            assert!(!over.contains(&near) && !over.contains(&far));
            assert!(ways(near).contains(&far), "the tunnel joins its ends");
            assert!(!ways(near).contains(&bridge));
            // The passages do not meet beside the bridge either, where their cells touch.
            for end in [near, far] {
                assert!(over.iter().all(|cell| !ways(end).contains(cell)), "{shape} {bridge:?}");
            }
        }
    }
}

#[test]
fn a_woven_tree_stays_a_tree_and_every_solver_walks_it() {
    for (shape, generator) in SHAPES.into_iter().flat_map(|shape| TREES.map(|generator| (shape, generator))) {
        for seed in 1..4 {
            let (maze, source) = woven(shape, generator, seed, 60);
            let case = format!("{shape} {generator} seed {seed}");
            assert!(maze.is_woven(), "{case}: no crossing laid");
            let open = open_cells(&maze);
            let (reached, links) = reach_and_links(&maze, source);
            assert_eq!(reached, open.len(), "{case}: a cell is cut off");
            assert_eq!(links, open.len() - 1, "{case}: a loop was made");
            // A goal past a tunnel: the farthest open cell from the source.
            let goal = *open.iter().max_by_key(|&&n| solver::bfs(&maze, source, n).run().len()).unwrap();
            let shortest = solver::bfs(&maze, source, goal).run();
            for &kind in SolverKind::value_variants() {
                let options = SolveOptions {
                    heuristic: Heuristic::Auto,
                    ..solve_options(kind)
                };
                let path = solve_maze(&maze, source, goal, &options);
                let case = format!("{case} {kind}");
                if path.is_empty() && kind.row().walk == crate::engine::catalog::Walk::Wander {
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
    assert_eq!(solver::bfs(&maze, top, bottom).run().len(), 4, "under the bridge: 1, 3 then 4");
    assert_eq!(solver::bfs(&maze, left, right).run().len(), 5);
    assert!(solver::bfs(&maze, top, left).run().is_empty(), "the passages do not meet");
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
    assert!(solver::bfs(&maze, top, bottom).run().is_empty());
}

#[test]
fn no_weave_draws_nothing_extra_and_only_flat_squares_and_hexagons_weave() {
    for generator in TREES {
        let (plain, _) = woven(UnitShape::Square, generator, 7, 0);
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
    for (shape, wrap) in
        [(UnitShape::Brick, Wrap::None), (UnitShape::Square, Wrap::Both), (UnitShape::Hexagon, Wrap::Both)]
    {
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
    for shape in SHAPES {
        let (maze, _) = woven(shape, GeneratorKind::Dfs, 5, 80);
        let text = crate::file::maze_text(&maze);
        assert!(text.lines().next().unwrap().contains(" weave="), "{text}");
        let back = crate::file::parse_maze(&text).unwrap();
        assert_eq!(back.crossings().collect::<Vec<_>>(), maze.crossings().collect::<Vec<_>>());
        assert!(!back.settings.contains_key("weave"));
        assert_eq!(crate::file::maze_text(&back), text);
    }
    // Off the grid, on its edge, malformed or on another shape: left out, never a panic.
    let odd = "square weave=0,0a/9,9d/1,1x/zz/1,1a/,a\n1 1 1\n1 1 1\n1 1 1\n";
    let read = crate::file::parse_maze(odd).unwrap();
    assert_eq!(read.crossings().map(|(n, a)| (n.row, n.col, a)).collect::<Vec<_>>(), [(1, 1, Axis::Across)]);
    let odd = "hexagon weave=1,1d/0,0r/1,1l\n1 1 1\n1 1 1\n1 1 1\n";
    let read = crate::file::parse_maze(odd).unwrap();
    assert_eq!(read.crossings().map(|(n, a)| (n.row, n.col, a)).collect::<Vec<_>>(), [(1, 1, Axis::DownLeft)]);
    let brick = crate::file::parse_maze("brick weave=1,1a\n1 1 1\n1 1 1\n1 1 1\n").unwrap();
    assert!(brick.crossings().next().is_none());
}

#[test]
fn hexagon_passages_cross_without_meeting_and_a_wall_shows_it() {
    use crate::geometry::walls::outlines;
    // Across row 2, and from the upper left to the lower right under it, meeting at (2, 2).
    let mut maze = Maze::new(UnitShape::Hexagon, 5, 5, BLOCK);
    let factory = maze.factory();
    let node = |(row, col)| factory.at(row, col).unwrap();
    for cell in [(2, 0), (2, 1), (2, 2), (2, 3), (2, 4), (0, 1), (1, 1), (3, 2), (4, 3)] {
        maze[node(cell)] = OPEN;
    }
    let steps = |maze: &Maze, from, to| solver::bfs(maze, node(from), node(to)).run().len();
    assert_ne!(steps(&maze, (0, 1), (2, 0)), 0, "without a bridge they meet");
    maze.set_crossing(node((2, 2)), Some(Axis::DownRight));
    assert_eq!(steps(&maze, (0, 1), (4, 3)), 4, "under the bridge in one step");
    assert_eq!(steps(&maze, (2, 0), (2, 4)), 5, "over it, cell by cell");
    assert_eq!(steps(&maze, (0, 1), (2, 0)), 0, "the passages do not meet");
    // (1, 1) touches the passage at (2, 1), and (3, 2) at (2, 3): walls there, and on the bridge's two sides.
    assert_eq!(maze.parted_by(node((2, 2))), [(node((1, 1)), node((2, 1))), (node((3, 2)), node((2, 3)))]);
    let polygons = outlines(&maze, 1.0);
    assert_eq!(crate::geometry::centres::bridge_sides(&maze, &polygons, 0.3).len(), 4);
    maze[node((2, 2))] = BLOCK;
    assert_ne!(steps(&maze, (0, 1), (2, 0)), 0, "blocking the bridge takes its walls away");
}

#[test]
fn finishing_steps_keep_a_woven_hexagon_maze_whole() {
    for seed in 0..12 {
        for (braid, max_extra_cycles, sparse, routes) in [
            (100, 0, 0, Routes::AsMade),
            (0, 20, 0, Routes::AsMade),
            (50, 5, 40, Routes::AsMade),
            (0, 0, 20, Routes::UpTo(3)),
        ] {
            let mut maze = Maze::new(UnitShape::Hexagon, 21, 21, BLOCK);
            let source = maze.factory().at(10, 10).unwrap();
            let options = GenerateOptions {
                seed,
                weave: 80,
                braid,
                max_extra_cycles,
                sparse,
                routes,
                ..generate_options(GeneratorKind::Dfs)
            };
            let goal = generate_maze(&mut maze, &[source], None, &options).goal;
            let case = format!("seed {seed} braid {braid} loops {max_extra_cycles} sparse {sparse}");
            assert!(maze.is_woven(), "{case}");
            assert_eq!(reach_and_links(&maze, source).0, open_cells(&maze).len(), "{case}: a cell is cut off");
            if let (Routes::UpTo(limit), Some(goal)) = (routes, goal) {
                let found = solve_all_paths(&maze, source, goal, 10).paths.len();
                assert!((1..=usize::from(limit)).contains(&found), "{case}: {found} routes");
            }
        }
    }
}
