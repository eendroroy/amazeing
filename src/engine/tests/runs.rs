//! Stepped runs, the Penrose grid, and every algorithm on the newer shapes.

use super::*;

fn stepped<T: 'static>(mut run: Run<T>) -> (Vec<Trace>, T) {
    let mut traces = vec![];
    loop {
        match run.step() {
            Step::Trace(trace) => traces.push(trace),
            Step::Done(result) => return (traces, result),
        }
    }
}

#[test]
fn stepped_runs_show_what_streamed_ones_do_on_every_shape() {
    let factory = NodeFactory::new(11, 11);
    let (source, destination) = (factory.at(5, 5).unwrap(), factory.at(9, 9).unwrap());
    for shape in UnitShape::ALL {
        for &generator in GeneratorKind::value_variants() {
            let blank = Maze::new(shape, 11, 11, BLOCK);
            if generator.refusal(&blank, 1).is_some() {
                continue;
            }
            let options = generate_options(generator);
            let mut maze = blank.clone();
            let mut traces = vec![];
            generate_maze_stream(&mut maze, &[source], Some(destination), &options, &mut |t| traces.push(t));
            let (steps, made) = stepped(generation_run(blank, vec![source], Some(destination), options));
            assert_eq!(made.maze.data, maze.data, "{shape} {generator}");
            assert!(steps == traces, "{shape} {generator}");
        }
        let (maze, source, destination) = looped(shape, 1, 11);
        for &solver in SolverKind::value_variants() {
            let options = solve_options(solver);
            let mut traces = vec![];
            let path = solve_maze_stream(&maze, source, destination, &options, &mut |t| traces.push(t));
            let (steps, stepped_path) = stepped(solve_run(maze.clone(), source, destination, options));
            assert_eq!(stepped_path, path, "{shape} {solver}");
            assert!(steps == traces, "{shape} {solver}");
        }
    }
}

#[test]
fn a_landmarks_run_first_shows_them_getting_ready_then_searches_as_streamed() {
    use crate::maze::Phase;
    use crate::maze::heuristics::Heuristic;
    for shape in [UnitShape::Square, UnitShape::Hexagon] {
        let (maze, source, destination) = looped(shape, 3, 15);
        for (solver, heuristic, wanted, shows) in [
            (SolverKind::AStar, Heuristic::Landmarks, true, true),
            (SolverKind::AStar, Heuristic::Landmarks, false, false),
            (SolverKind::Bfs, Heuristic::Landmarks, true, false),
            (SolverKind::AStar, Heuristic::Manhattan, true, false),
        ] {
            let options = SolveOptions {
                heuristic,
                show_landmarks: wanted,
                ..solve_options(solver)
            };
            let mut traces = vec![];
            let path = solve_maze_stream(&maze, source, destination, &options, &mut |t| traces.push(t));
            assert!(traces.iter().all(|t| t.phase == Phase::Search), "streamed runs show no preparation");
            let (steps, stepped_path) = stepped(solve_run(maze.clone(), source, destination, options));
            assert_eq!(stepped_path, path, "{shape} {solver}");
            let ready = steps.iter().take_while(|t| t.phase != Phase::Search).count();
            assert_eq!(ready > 0, shows, "{shape} {solver} {heuristic:?} {wanted}");
            // Every preparing step comes first; the search after it is the streamed one.
            assert!(steps[ready..] == traces, "{shape} {solver}");
            let picked: Vec<u8> = steps[..ready]
                .iter()
                .filter_map(|t| match t.phase {
                    Phase::Landmarks { picked, .. } => Some(picked),
                    Phase::Search => None,
                })
                .collect();
            assert!(picked.windows(2).all(|pair| pair[0] <= pair[1]));
            if let Some(&last) = picked.last()
                && let Phase::Landmarks { of, .. } = steps[0].phase
            {
                assert!(last == of && picked[0] == 1);
            }
        }
    }
}

#[test]
fn the_penrose_grid_draws_and_braids() {
    let blank = crate::engine::blank_maze(UnitShape::Penrose, 21, 21, 1.0);
    let cells = blank.data.iter().flatten().filter(|&&c| c == BLOCK).count();
    let drawn = |maze: &Maze| {
        let svg = crate::svg::to_svg(maze, &Default::default(), Default::default(), &[], &vec![]);
        svg.matches("<polygon").count()
    };
    assert!(cells > 300);
    assert_eq!(drawn(&blank), cells);

    let source = crate::engine::middle_cell(&blank).unwrap();
    let mut maze = blank.clone();
    generate_maze(&mut maze, &[source], None, &generate_options(GeneratorKind::Dfs));
    let before = crate::engine::maze_stats(&maze);
    let braided = GenerateOptions {
        braid: 100,
        ..generate_options(GeneratorKind::Dfs)
    };
    let mut looped = blank.clone();
    generate_maze(&mut looped, &[source], None, &braided);
    let after = crate::engine::maze_stats(&looped);
    assert!(before.loops == 0 && after.loops > 0 && after.dead_ends < before.dead_ends);
}

#[test]
fn every_algorithm_runs_on_the_newer_shapes() {
    use UnitShape::*;
    for shape in [
        Circular,
        PrismaticPentagonal,
        Kisrhombille,
        Pythagorean,
        Basketweave,
        Voronoi(0),
        Voronoi(9),
        Penrose,
    ] {
        every_algorithm_runs_on(shape);
    }
}

fn every_algorithm_runs_on(shape: UnitShape) {
    let blank = crate::engine::blank_maze(shape, 21, 21, 1.0);
    let source = crate::engine::middle_cell(&blank).unwrap();
    let factory = NodeFactory::new(blank.rows(), blank.cols());
    let goal = factory.at(blank.rows() - 3, 5).unwrap();
    for &kind in GeneratorKind::value_variants() {
        if kind.refusal(&blank, 1).is_some() {
            continue;
        }
        let options = GenerateOptions {
            generator: kind,
            heuristic: crate::maze::heuristics::Heuristic::Dijkstra,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 0,
            braid: 0,
            sparse: 0,
            weave: 0,
            stairs: 1,
            terrain: 10,
            mix: 50,
            seed: 5,
            routes: Default::default(),
        };
        let mut maze = blank.clone();
        finished(async |steps| generate_with(&mut maze, &[source], Some(goal), options, steps).await);
        let open = |maze: &Maze| maze.data.iter().flatten().filter(|&&c| c == OPEN).count();
        assert!(open(&maze) > 20, "{shape} {kind}: {}", open(&maze));
        // Solve between the two open cells that are farthest apart in numbering.
        let cells: Vec<Node> = (0..maze.rows())
            .flat_map(|r| (0..maze.cols()).filter_map(move |c| factory.at(r, c)))
            .filter(|&node| maze[node] == OPEN)
            .collect();
        let (from, to) = (cells[0], cells[cells.len() - 1]);
        let shortest = solver::bfs(&maze, from, to, &mut None);
        for &solver in SolverKind::value_variants() {
            let options = SolveOptions {
                solver,
                heuristic: crate::maze::heuristics::Heuristic::Dijkstra,
                weight: DEFAULT_WEIGHT,
                all_paths: false,
                max_paths: 10,
                heatmap: None,
                show_landmarks: false,
            };
            let path = solve_maze(&maze, from, to, &options);
            // Some solvers give up honestly on a maze with loops, but a route given must be one.
            for pair in path.windows(2) {
                assert!(pair[0].neighbours(&maze.unit_shape).contains(&pair[1]), "{shape} {kind} {solver}");
            }
            assert!(path.iter().all(|&node| maze[node] == OPEN), "{shape} {kind} {solver}");
            if !path.is_empty() {
                assert_eq!((path[0], *path.last().unwrap()), (from, to), "{shape} {kind} {solver}");
            }
            // On a loop-free maze every solver finds the way, if there is one.
            if !matches!(kind, GeneratorKind::DrunkardsWalk | GeneratorKind::Bsp) {
                assert_eq!(path.is_empty(), shortest.is_empty(), "{shape} {kind} {solver}");
            }
        }
    }
}
