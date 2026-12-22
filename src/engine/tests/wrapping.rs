//! Grids whose edges join: every generator that allows them, every solver, and routes over the seam.

use super::*;
use crate::engine::wrapped_blank;
use crate::maze::Wrap;
use crate::maze::heuristics::Heuristic;
use crate::maze::solver;

const WRAPPED: [(UnitShape, Wrap); 6] = [
    (UnitShape::Square, Wrap::Horizontal),
    (UnitShape::Square, Wrap::Both),
    (UnitShape::Hexagon, Wrap::Horizontal),
    (UnitShape::Hexagon, Wrap::Both),
    (UnitShape::Triangle, Wrap::Horizontal),
    (UnitShape::Triangle, Wrap::Both),
];

#[test]
fn wrapped_grids_have_mutual_neighbours_and_no_edge() {
    for (shape, wrap) in WRAPPED {
        let maze = wrapped_blank(shape, 8, 9, wrap, 1.0).unwrap();
        let factory = maze.factory();
        for (row, col) in (0..maze.rows()).flat_map(|row| (0..maze.cols()).map(move |col| (row, col))) {
            let node = factory.at(row, col).unwrap();
            let next: Vec<Node> = node.neighbours_iter(&shape).collect();
            assert!(!next.contains(&node), "{shape} {wrap} {node:?} is its own neighbour");
            let distinct: std::collections::HashSet<_> = next.iter().collect();
            assert_eq!(distinct.len(), next.len(), "{shape} {wrap} {node:?} has a neighbour twice");
            assert!(next.iter().all(|n| n.neighbours_iter(&shape).any(|back| back == node)), "{shape} {wrap}");
            // On a torus no cell lies on an edge; on a cylinder only the top and bottom rows do.
            let inner = (1..maze.rows() - 1).contains(&row);
            if wrap == Wrap::Both || inner {
                assert_eq!(next.len(), shape.sides(node), "{shape} {wrap} {node:?} lies on an edge");
            }
        }
    }
}

#[test]
fn a_flat_grid_keeps_its_neighbours_in_order() {
    // Seeds give the mazes they gave before wrapping was added.
    for shape in UnitShape::ALL {
        let flat = Maze::new(shape, 8, 9, BLOCK);
        let plain = NodeFactory::new(8, 9);
        for (row, col) in (0..8).flat_map(|row| (0..9).map(move |col| (row, col))) {
            let (Some(a), Some(b)) = (plain.at(row, col), flat.factory().at(row, col)) else {
                continue;
            };
            assert!(a.neighbours_iter(&shape).eq(b.neighbours_iter(&shape)), "{shape}");
        }
    }
}

#[test]
fn the_shortest_route_crosses_the_seam() {
    let mut maze = wrapped_blank(UnitShape::Square, 5, 9, Wrap::Horizontal, 1.0).unwrap();
    for cell in maze.data.iter_mut().flatten() {
        *cell = OPEN;
    }
    let factory = maze.factory();
    let (start, goal) = (factory.at(2, 0).unwrap(), factory.at(2, 8).unwrap());
    let options = SolveOptions {
        heuristic: Heuristic::Auto,
        ..solve_options(SolverKind::AStar)
    };
    for kind in [SolverKind::Bfs, SolverKind::AStar, SolverKind::Dijkstra, SolverKind::BidirectionalBfs] {
        let path = solve_maze(&maze, start, goal, &SolveOptions { solver: kind, ..options });
        assert_eq!(path, vec![start, goal], "{kind}");
    }
    // Ends made flat are taken as the maze's own.
    let flat = NodeFactory::new(5, 9);
    let path = solve_maze(&maze, flat.at(2, 0).unwrap(), flat.at(2, 8).unwrap(), &options);
    assert_eq!(path.len(), 2);
}

#[test]
fn every_generator_that_allows_a_wrap_makes_a_maze_every_solver_walks() {
    for (shape, wrap) in WRAPPED {
        for &generator in GeneratorKind::value_variants() {
            let mut maze = wrapped_blank(shape, 8, 9, wrap, 1.0).unwrap();
            if generator.needs_destination() {
                continue;
            }
            let refused = generator.refusal(&maze, 1);
            if refused.is_some() {
                assert!(!generator.row().limits.eq(&crate::engine::catalog::Limits::Any), "{generator}");
                continue;
            }
            let source = maze.factory().at(maze.rows() / 2, maze.cols() / 2).unwrap();
            generate_maze(&mut maze, &[source], None, &generate_options(generator));
            let case = format!("{shape} {wrap} {generator}");
            let factory = maze.factory();
            let open: Vec<Node> = (0..maze.rows() * maze.cols())
                .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
                .filter(|&node| maze[node] == OPEN)
                .collect();
            let goal = *open.iter().rev().find(|&&n| n != source).expect(&case);
            let shortest = solver::bfs(&maze, source, goal).run().len();
            assert!(shortest > 0, "{case}: the goal is cut off");
            for &kind in SolverKind::value_variants() {
                let options = SolveOptions {
                    heuristic: Heuristic::Auto,
                    ..solve_options(kind)
                };
                let path = solve_maze(&maze, source, goal, &options);
                let case = format!("{case} {kind}");
                // Wall followers need a maze without open areas, as on a flat grid.
                let walk = kind.row().walk;
                let followers = walk == crate::engine::catalog::Walk::FollowWall;
                if path.is_empty()
                    && (walk == crate::engine::catalog::Walk::Wander || followers && generator != GeneratorKind::Dfs)
                {
                    continue;
                }
                assert_route(&maze, &path, source, goal, &case);
                if kind.row().shortest {
                    assert_eq!(path.len(), shortest, "{case}");
                }
            }
        }
    }
}

#[test]
fn plain_grid_generators_refuse_a_wrapped_grid() {
    let maze = wrapped_blank(UnitShape::Square, 9, 9, Wrap::Both, 1.0).unwrap();
    for kind in [GeneratorKind::BinaryTree, GeneratorKind::Sidewinder, GeneratorKind::Classical] {
        assert_eq!(kind.refusal(&maze, 1), Some("needs a flat grid, not a wrapped one"), "{kind}");
    }
}

#[test]
fn only_distances_that_go_round_are_safe_across_a_seam() {
    let safe = |maze: &Maze, heuristic: Heuristic| heuristic.safe_for(maze);
    let square = wrapped_blank(UnitShape::Square, 9, 9, Wrap::Horizontal, 1.0).unwrap();
    for heuristic in [Heuristic::Manhattan, Heuristic::Euclidean, Heuristic::Auto, Heuristic::Dijkstra] {
        assert!(safe(&square, heuristic), "{heuristic:?}");
    }
    for heuristic in [Heuristic::Chebyshev, Heuristic::Octile, Heuristic::Hex] {
        assert!(!safe(&square, heuristic) && heuristic.safe_on(&square.unit_shape), "{heuristic:?}");
    }
    let hexagon = wrapped_blank(UnitShape::Hexagon, 8, 9, Wrap::Both, 1.0).unwrap();
    assert!(!safe(&hexagon, Heuristic::Manhattan) && !safe(&hexagon, Heuristic::Euclidean));
    assert!(!Heuristic::Manhattan.safe_with(&UnitShape::Square, Wrap::Both, true), "tunnels go further in a step");
}

#[test]
fn safe_heuristics_never_overestimate_on_wrapped_grids() {
    use crate::cli::ArgHeuristic;
    use crate::maze::Topology;
    use crate::maze::heuristics::SCALE;
    for (shape, wrap) in WRAPPED {
        for (rows, cols) in [(8, 9), (12, 4), (16, 21)] {
            let mut maze = wrapped_blank(shape, rows, cols, wrap, 1.0).unwrap();
            maze.data.iter_mut().flatten().for_each(|cell| *cell = OPEN);
            let (grid, factory, cols) = (maze.grid(), maze.factory(), maze.cols());
            let node = |i: usize| factory.at(i / cols, i % cols).unwrap();
            let estimates: Vec<_> = ArgHeuristic::value_variants()
                .iter()
                .filter(|heuristic| heuristic.safe_for(&maze))
                .map(|heuristic| (heuristic, heuristic.kind().estimate(&maze)))
                .collect();
            for start in 0..maze.rows() * cols {
                let mut steps = vec![u32::MAX; maze.rows() * cols];
                steps[start] = 0;
                let mut queue = std::collections::VecDeque::from([start]);
                while let Some(cell) = queue.pop_front() {
                    for next in grid.neighbours(cell) {
                        if steps[next] == u32::MAX {
                            steps[next] = steps[cell] + 1;
                            queue.push_back(next);
                        }
                    }
                }
                for (goal, &true_steps) in steps.iter().enumerate() {
                    for (heuristic, estimate) in &estimates {
                        let (guess, cost) = (estimate.of(node(start), node(goal)), true_steps * SCALE);
                        let case = format!("{heuristic} on {shape} {wrap} {rows}x{cols}, {start} to {goal}");
                        assert!(guess <= cost, "{case}: {guess} over {cost}");
                        if shape == UnitShape::Square
                            && matches!(heuristic, ArgHeuristic::Auto | ArgHeuristic::Manhattan)
                        {
                            assert_eq!(guess, cost, "{case} is not exact");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn landmarks_kept_for_one_wrap_are_not_used_for_another() {
    // The same cells each time, so only the joined edges tell the mazes apart.
    let open = |wrap| {
        let mut maze = wrapped_blank(UnitShape::Square, 10, 11, wrap, 1.0).unwrap();
        maze.data.iter_mut().flatten().for_each(|cell| *cell = OPEN);
        maze
    };
    let guess = |maze: &Maze| {
        let factory = maze.factory();
        Heuristic::Landmarks
            .estimate(maze)
            .of(factory.at(0, 0).unwrap(), factory.at(9, 0).unwrap())
    };
    assert_eq!(guess(&open(Wrap::Horizontal)), 900);
    assert_eq!(guess(&open(Wrap::Both)), 100);
}

#[test]
fn a_star_finds_a_cheapest_route_over_the_seam_and_looks_at_fewer_cells() {
    for wrap in [Wrap::Horizontal, Wrap::Both] {
        let mut maze = wrapped_blank(UnitShape::Square, 21, 21, wrap, 1.0).unwrap();
        let factory = maze.factory();
        let source = factory.at(10, 10).unwrap();
        let options = GenerateOptions {
            braid: 60,
            ..generate_options(GeneratorKind::Dfs)
        };
        generate_maze(&mut maze, &[source], None, &options);
        let open: Vec<Node> = (0..21 * 21)
            .filter_map(|i| factory.at(i / 21, i % 21))
            .filter(|&n| maze[n] == OPEN)
            .collect();
        let search = |heuristic, from, to| {
            let mut visited = 0;
            let options = SolveOptions {
                heuristic,
                ..solve_options(SolverKind::AStar)
            };
            (solving(&maze, from, to, &options).each(&mut |_| visited += 1).len(), visited)
        };
        let mut looked = std::collections::BTreeMap::new();
        for (&from, &to) in open.iter().step_by(11).zip(open.iter().rev().step_by(7)) {
            let (shortest, blind) = search(Heuristic::Dijkstra, from, to);
            *looked.entry("dijkstra").or_insert(0) += blind;
            for (name, heuristic) in
                [("manhattan", Heuristic::Manhattan), ("euclidean", Heuristic::Euclidean), ("auto", Heuristic::Auto)]
            {
                let (length, visited) = search(heuristic, from, to);
                assert_eq!(length, shortest, "{name} {wrap} {from:?} {to:?}");
                *looked.entry(name).or_insert(0) += visited;
            }
        }
        assert!(looked["manhattan"] < looked["dijkstra"], "{wrap}: {looked:?}");
        assert_eq!(looked["auto"], looked["manhattan"], "{wrap}");
    }
}

#[test]
fn a_seed_keeps_its_wrapped_maze_with_a_guided_generator() {
    let mut maze = wrapped_blank(UnitShape::Square, 7, 12, Wrap::Both, 1.0).unwrap();
    let factory = maze.factory();
    let options = GenerateOptions {
        heuristic: Heuristic::Manhattan,
        ..generate_options(GeneratorKind::AStar)
    };
    generate_maze(&mut maze, &[factory.at(1, 1).unwrap()], factory.at(5, 10), &options);
    let row = |row: &Vec<i8>| -> String { row.iter().map(|&cell| if cell == OPEN { '.' } else { '#' }).collect() };
    let rows: Vec<String> = maze.data.iter().map(row).collect();
    // Made before distances went round joined edges.
    let before = [
        ".#.#.#.#.#.#",
        "#...........",
        "#.#.#.#####.",
        "#.#.#......#",
        "...#..#.#.#.",
        "#.#.#.#..#..",
        ".#..#.#.###.",
    ];
    assert_eq!(rows, before);
}

#[test]
fn a_bad_wrap_is_refused_and_a_hand_edited_one_ignored() {
    assert!(wrapped_blank(UnitShape::Circular, 9, 9, Wrap::Both, 1.0).is_err());
    assert!(wrapped_blank(UnitShape::Square, 9, 2, Wrap::Horizontal, 1.0).is_err());
    // Triangles lay out twice the rows, then keep whole repeats of four.
    let triangle = wrapped_blank(UnitShape::Triangle, 9, 9, Wrap::Both, 1.0).unwrap();
    assert_eq!((triangle.rows() % 4, triangle.wrap()), (0, Wrap::Both));
    // Four rows asked lay out as seven, one repeat of four: too few; five lay out as nine, two repeats.
    assert!(wrapped_blank(UnitShape::Triangle, 4, 9, Wrap::Both, 1.0).is_err());
    assert!(wrapped_blank(UnitShape::Triangle, 5, 9, Wrap::Both, 1.0).is_ok());
    let mut maze = Maze::new(UnitShape::Hexagon, 7, 9, OPEN);
    for value in ["both", "sideways"] {
        maze.settings.insert("wrap".to_owned(), value.to_owned());
        assert_eq!(maze.wrap(), Wrap::None, "{value}");
    }
    maze.settings.insert("wrap".to_owned(), "horizontal".to_owned());
    assert_eq!(maze.wrap(), Wrap::Horizontal);
}

#[test]
fn a_wrapped_maze_file_reads_back_wrapped() {
    let mut maze = wrapped_blank(UnitShape::Hexagon, 6, 7, Wrap::Both, 1.0).unwrap();
    let source = maze.factory().at(3, 3).unwrap();
    generate_maze(&mut maze, &[source], None, &generate_options(GeneratorKind::Prim));
    let text = crate::file::maze_text(&maze);
    let back = crate::file::parse_maze(&text).unwrap();
    assert_eq!((back.wrap(), &back.data), (Wrap::Both, &maze.data));
}

/// Whether some open cell on a joined edge opens onto its neighbour across it.
fn crosses_the_seam(maze: &Maze) -> bool {
    let factory = maze.factory();
    (0..maze.rows() * maze.cols())
        .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
        .filter(|&node| maze[node] == OPEN)
        .any(|node| {
            node.neighbours_open_iter(maze, &maze.unit_shape).any(|next| {
                let across = node.col.abs_diff(next.col) > 1;
                let down = maze.wrap() == Wrap::Both && node.row.abs_diff(next.row) > 1;
                across || down
            })
        })
}

#[test]
fn generators_carve_across_the_seam() {
    for (shape, wrap) in WRAPPED {
        for generator in [GeneratorKind::Dfs, GeneratorKind::Prim, GeneratorKind::Kruskal] {
            let mut maze = wrapped_blank(shape, 12, 13, wrap, 1.0).unwrap();
            let source = maze.factory().at(maze.rows() / 2, maze.cols() / 2).unwrap();
            generate_maze(&mut maze, &[source], None, &generate_options(generator));
            assert!(crosses_the_seam(&maze), "{shape} {wrap} {generator}");
        }
    }
}

#[test]
fn every_solver_returns_on_open_and_looped_wrapped_grids() {
    for (shape, wrap) in WRAPPED {
        let mut open = wrapped_blank(shape, 8, 9, wrap, 1.0).unwrap();
        open.data.iter_mut().flatten().for_each(|cell| *cell = OPEN);
        let mut braided = wrapped_blank(shape, 8, 9, wrap, 1.0).unwrap();
        let source = braided.factory().at(4, 4).unwrap();
        let looped = GenerateOptions {
            braid: 80,
            max_extra_cycles: 6,
            ..generate_options(GeneratorKind::Dfs)
        };
        generate_maze(&mut braided, &[source], None, &looped);
        for (ground, maze) in [("open", &open), ("braided", &braided)] {
            let factory = maze.factory();
            let goal = (0..maze.rows() * maze.cols())
                .rev()
                .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
                .find(|&node| maze[node] == OPEN && node != source)
                .unwrap();
            let shortest = solver::bfs(maze, source, goal).run().len();
            for &kind in SolverKind::value_variants() {
                let case = format!("{shape} {wrap} {ground} {kind}");
                let options = SolveOptions {
                    heuristic: Heuristic::Auto,
                    ..solve_options(kind)
                };
                let path = solve_maze(maze, source, goal, &options);
                if !path.is_empty() {
                    assert_route(maze, &path, source, goal, &case);
                }
                if kind.row().shortest {
                    assert_eq!(path.len(), shortest, "{case}");
                }
            }
        }
    }
}
