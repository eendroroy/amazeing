//! Dispatching solvers: routes in both modes, the newer solvers, fillers and wall followers.

use super::*;

#[test]
fn every_solver_finds_a_route_in_both_modes() {
    let maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
    let f = NodeFactory::new(3, 3);
    let (s, d) = (f.at(0, 0).unwrap(), f.at(2, 2).unwrap());

    // The wall follower needs a maze without open areas; it has its own test.
    for &solver in SolverKind::value_variants()
        .iter()
        .filter(|s| !matches!(s, SolverKind::WallFollower | SolverKind::LeftWallFollower))
    {
        let options = solve_options(solver);
        let path = solve_maze(&maze, s, d, &options);
        assert_eq!((path.first(), path.last()), (Some(&s), Some(&d)), "{solver}");

        let mut emitted = 0usize;
        let streamed = solve_maze_stream(&maze, s, d, &options, &mut |_| emitted += 1);
        assert!(!streamed.is_empty(), "{solver}");
        // Fillers have nothing to fill in an open grid.
        let fills =
            matches!(solver, SolverKind::DeadEndFilling | SolverKind::CulDeSacFilling | SolverKind::BlindAlleyFilling);
        assert!(emitted > 0 || fills, "{solver}");
    }
}

#[test]
fn newer_solvers_return_connected_routes_or_none() {
    use SolverKind::*;
    for shape in UnitShape::ALL {
        for seed in 0..12 {
            let (mut maze, source, destination) = looped(shape, seed, 15);
            let shortest = solver::bfs(&maze, source, destination, &mut None).len();
            for kind in [
                RandomMouse,
                Pledge,
                Chain,
                CulDeSacFilling,
                BlindAlleyFilling,
                FloodAllShortest,
                FringeSearch,
                Dijkstra,
                Lee,
                JumpSearch,
                Swarm,
            ] {
                let case = format!("{shape} {kind} seed {seed}");
                let path = solve_maze(&maze, source, destination, &solve_options(kind));
                let streamed = solve_maze_stream(&maze, source, destination, &solve_options(kind), &mut |_| {});
                assert_eq!(path, streamed, "{case}");
                // Pledge is not sure to arrive.
                if kind != Pledge || !path.is_empty() {
                    assert_route(&maze, &path, source, destination, &case);
                }
                if matches!(kind, CulDeSacFilling | BlindAlleyFilling | FloodAllShortest | Lee) {
                    assert_eq!(path.len(), shortest, "{case}");
                }
            }
            // Nothing may be claimed where there is no way.
            for next in destination.neighbours_open_iter(&maze, &shape).collect::<Vec<_>>() {
                maze[next] = BLOCK;
            }
            if source == destination || maze[source] != OPEN {
                continue;
            }
            // A random walker spends its whole step limit here, so a few seeds are enough.
            for &kind in SolverKind::value_variants().iter().filter(|_| seed < 2) {
                let path = solve_maze(&maze, source, destination, &solve_options(kind));
                assert!(path.last() != Some(&destination), "{shape} {kind} seed {seed}");
            }
        }
    }
}

#[test]
fn safe_heuristics_find_the_cheapest_route_over_terrain() {
    use crate::maze::Terrain;
    use crate::maze::heuristics::dijkstra_heuristic;
    use SolverKind::*;
    let cost = |maze: &Maze, path: &[Node]| path.iter().skip(1).map(|&n| maze.cost(n)).sum::<u32>();
    for shape in UnitShape::ALL {
        for seed in 0..20 {
            let (mut maze, source, destination) = looped(shape, seed, 17);
            let factory = NodeFactory::new(17, 17);
            let mut random = Random::new(seed);
            for i in 0..17 * 17 {
                let node = factory.at(i / 17, i % 17).unwrap();
                if maze[node] == OPEN && node != source && random.below(4) == 0 {
                    let terrain = if random.coin() { Terrain::Mud } else { Terrain::Water };
                    maze.set_terrain(node.row, node.col, terrain);
                }
            }
            let best = cost(&maze, &solver::a_star(&maze, source, destination, dijkstra_heuristic, &mut None));
            let safe = crate::cli::ArgHeuristic::value_variants().iter().filter(|h| h.safe_on(&shape));
            for heuristic in safe.map(|h| h.kind()) {
                for kind in [FringeSearch, JumpSearch, AStar, BidirectionalAStar, IdaStar] {
                    let options = SolveOptions {
                        heuristic,
                        ..solve_options(kind)
                    };
                    let path = solve_maze(&maze, source, destination, &options);
                    if path.is_empty() && kind == IdaStar {
                        continue; // gave up after its step limit
                    }
                    let what = format!("{kind} {heuristic:?} {shape} {seed}");
                    assert_route(&maze, &path, source, destination, &what);
                    assert_eq!(cost(&maze, &path), best, "{what}");
                }
            }
        }
    }
}

#[test]
fn fillers_keep_every_route_and_blind_alley_nothing_more() {
    for shape in UnitShape::ALL {
        for seed in 0..40 {
            let (maze, source, destination) = looped(shape, seed, 9);
            if source == destination {
                continue;
            }
            let found = paths::all_simple_paths(&maze, source, destination, 100_000);
            if found.truncated {
                continue;
            }
            let on_route: std::collections::HashSet<Node> = found.paths.iter().flatten().copied().collect();
            let left = |kind| {
                let mut filled = std::collections::HashSet::new();
                solve_maze_stream(&maze, source, destination, &solve_options(kind), &mut |step| {
                    filled.extend(step.shown.iter().map(|&(node, _)| node));
                });
                (0..81)
                    .filter_map(|i| NodeFactory::new(9, 9).at(i / 9, i % 9))
                    .filter(|&node| maze[node] == OPEN && !filled.contains(&node))
                    .filter(|&node| !solver::bfs(&maze, source, node, &mut None).is_empty())
                    .collect::<std::collections::HashSet<Node>>()
            };
            assert_eq!(left(SolverKind::BlindAlleyFilling), on_route, "{shape} {seed}");
            assert!(left(SolverKind::CulDeSacFilling).is_superset(&on_route), "{shape} {seed}");
            // The cells of the shortest routes are those of the paths of that length.
            let length = found.paths.iter().map(Vec::len).min().unwrap();
            let short: std::collections::HashSet<Node> =
                found.paths.iter().filter(|p| p.len() == length).flatten().copied().collect();
            let cells = fillers::shortest_cells(&maze, source, destination);
            assert_eq!(cells.into_iter().collect::<std::collections::HashSet<_>>(), short, "{shape} {seed}");
        }
    }
}

#[test]
fn chain_crosses_open_ground_and_pledge_where_it_can() {
    for shape in UnitShape::ALL {
        let factory = NodeFactory::new(21, 21);
        let open = Maze::new(shape, 21, 21, OPEN);
        let mut random = Random::new(1);
        for _ in 0..50 {
            let mut pick = || factory.at(random.below(21), random.below(21)).unwrap();
            let (source, destination) = (pick(), pick());
            let mut kinds = vec![SolverKind::Chain];
            // Pledge keeps one direction, which only some lattices let it correct along the way.
            if matches!(shape, UnitShape::Hexagon | UnitShape::OctagonSquare) {
                kinds.push(SolverKind::Pledge);
            }
            // Some corners of some grids touch no other cell.
            if solver::bfs(&open, source, destination, &mut None).is_empty() {
                continue;
            }
            for kind in kinds {
                let path = solve_maze(&open, source, destination, &solve_options(kind));
                assert_route(&open, &path, source, destination, &format!("{shape} {kind}"));
            }
        }
    }
}

#[test]
fn wall_follower_dispatch_solves_a_tree_maze() {
    let mut maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
    let f = NodeFactory::new(3, 3);
    [(1, 0), (1, 1)].iter().for_each(|&(r, c)| maze[f.at(r, c).unwrap()] = BLOCK);
    let (s, d) = (f.at(0, 0).unwrap(), f.at(2, 2).unwrap());
    let options = solve_options(SolverKind::WallFollower);
    let path = solve_maze(&maze, s, d, &options);
    assert_eq!((path.first(), path.last()), (Some(&s), Some(&d)));
    let mut emitted = 0usize;
    let streamed = solve_maze_stream(&maze, s, d, &options, &mut |_| emitted += 1);
    assert_eq!(streamed.len(), path.len());
    assert!(emitted > 0);
}

#[test]
fn iterative_deepening_and_the_ants_find_routes_on_small_mazes() {
    for shape in UnitShape::ALL {
        for seed in 0..6 {
            let (maze, source, destination) = looped(shape, seed, 9);
            if source == destination {
                continue;
            }
            let shortest = solver::bfs(&maze, source, destination, &mut None).len();
            let path = solve_maze(&maze, source, destination, &solve_options(SolverKind::IterativeDeepening));
            let case = format!("{shape} seed {seed}");
            assert_route(&maze, &path, source, destination, &case);
            assert_eq!(path.len(), shortest, "{case}");
            let ants = solve_maze(&maze, source, destination, &solve_options(SolverKind::AntColony));
            assert_route(&maze, &ants, source, destination, &case);
        }
    }
}

#[test]
fn heuristics_never_overestimate_where_marked_safe() {
    use crate::cli::ArgHeuristic;
    use crate::maze::Topology;
    let mut bad = std::collections::BTreeSet::new();
    for shape in UnitShape::ALL
        .into_iter()
        .chain([UnitShape::Voronoi(7), UnitShape::Voronoi(99)])
    {
        for (rows, cols) in [(9, 9), (16, 21), (25, 14)] {
            let maze = Maze::new(shape, rows, cols, OPEN);
            let grid = maze.grid();
            let safe: Vec<&ArgHeuristic> =
                ArgHeuristic::value_variants().iter().filter(|h| h.safe_on(&shape)).collect();
            let estimates: Vec<_> = safe.iter().map(|h| h.kind().estimate(&maze)).collect();
            let factory = NodeFactory::new(rows, cols);
            let node = |i: usize| factory.at(i / cols, i % cols).unwrap();
            for start in (0..rows * cols).step_by(7) {
                let mut steps = vec![u32::MAX; rows * cols];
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
                for (i, heu) in safe.iter().enumerate() {
                    for (goal, &true_steps) in steps.iter().enumerate().filter(|&(_, &s)| s != u32::MAX) {
                        let estimate = estimates[i].of(node(start), node(goal));
                        if estimate > true_steps * crate::maze::heuristics::SCALE {
                            bad.insert(format!("{heu} on {shape} {rows}x{cols}"));
                        }
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "overestimates: {bad:?}");
}

#[test]
fn a_star_walks_straight_across_open_ground_with_an_exact_heuristic() {
    let maze = Maze::new(UnitShape::Square, 21, 21, OPEN);
    let f = NodeFactory::new(21, 21);
    let (s, d) = (f.at(0, 0).unwrap(), f.at(20, 20).unwrap());
    let mut visited = 0usize;
    let path = solve_maze_stream(&maze, s, d, &solve_options(SolverKind::AStar), &mut |_| visited += 1);
    assert_eq!(path.len(), 41);
    assert!(visited <= 2 * path.len(), "{visited} steps for a route of {}", path.len());
}

#[test]
fn auto_is_exact_on_open_grids_of_repeating_shapes() {
    use crate::maze::Topology;
    use crate::maze::heuristics::Heuristic;
    let repeating = UnitShape::ALL
        .into_iter()
        .filter(|shape| !matches!(shape, UnitShape::Circular | UnitShape::Voronoi(_) | UnitShape::Penrose));
    for shape in repeating {
        let (rows, cols) = (16, 21);
        let maze = Maze::new(shape, rows, cols, OPEN);
        let grid = maze.grid();
        let factory = NodeFactory::new(rows, cols);
        let node = |i: usize| factory.at(i / cols, i % cols).unwrap();
        let estimate = Heuristic::Auto.estimate(&maze);
        let (mut exact, mut pairs) = (0, 0);
        for start in (0..rows * cols).step_by(13) {
            let mut steps = vec![u32::MAX; rows * cols];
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
            for (goal, &true_steps) in steps.iter().enumerate().filter(|&(_, &s)| s != u32::MAX) {
                pairs += 1;
                exact +=
                    usize::from(estimate.of(node(start), node(goal)) == true_steps * crate::maze::heuristics::SCALE);
            }
        }
        // Cells by the edge may have to go round; nearly every pair is exact.
        assert!(exact * 100 >= pairs * 95, "{shape}: {exact} of {pairs}");
    }
}
