//! Dispatching generators: every family on every shape, seeds, terrain and refusals.

use super::*;

#[test]
fn every_generator_emits_and_completes_in_both_modes() {
    let factory = NodeFactory::new(5, 5);
    let source = factory.at(2, 2).unwrap();
    let destination = factory.at(3, 3).unwrap();
    for &generator in GeneratorKind::value_variants() {
        let options = generate_options(generator);
        let mut plain = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        generate_maze(&mut plain, &[source], Some(destination), &options);
        assert_eq!(plain[source], OPEN, "{generator}");

        let mut streamed = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let mut events = 0;
        generate_maze_stream(&mut streamed, &[source], Some(destination), &options, &mut |_| events += 1);
        assert_eq!(streamed[source], OPEN, "{generator}");
        assert!(events > 0, "{generator}");
    }
}

#[test]
fn both_generation_modes_apply_and_persist_sparse_cycles() {
    let source = NodeFactory::new(3, 3).at(2, 1).unwrap();
    let options = GenerateOptions {
        max_extra_cycles: 1,
        braid: 0,
        sparse: 0,
        terrain: 0,
        mix: 50,
        ..generate_options(GeneratorKind::Bfs)
    };
    for streaming in [false, true] {
        let mut maze = Maze::from(
            UnitShape::Square,
            vec![vec![OPEN, BLOCK, OPEN], vec![OPEN, BLOCK, OPEN], vec![OPEN, OPEN, OPEN]],
        );
        if streaming {
            generate_maze_stream(&mut maze, &[source], None, &options, &mut |_| {});
        } else {
            generate_maze(&mut maze, &[source], None, &options);
        }
        assert_eq!(maze.data.iter().flatten().filter(|&&cell| cell == OPEN).count(), 8);
        assert_eq!(maze[source], OPEN);

        let path = std::env::temp_dir().join(format!("amazeing-cycles-{}-{streaming}.maze", std::process::id()));
        crate::file::dump_maze_to_file(&path, &maze).unwrap();
        let loaded = crate::file::load_maze_from_file(&path).unwrap();
        assert_eq!(loaded.unit_shape, maze.unit_shape);
        assert_eq!(loaded.data, maze.data);
        std::fs::remove_file(path).unwrap();
    }
}

#[test]
fn walking_generators_carve_a_loopless_maze_over_much_of_every_shape() {
    let source = NodeFactory::new(31, 31).at(15, 15).unwrap();
    for (shape, generator) in UnitShape::ALL
        .into_iter()
        .flat_map(|shape| [GeneratorKind::RandomWalk, GeneratorKind::LoopErasedWalk].map(|kind| (shape, kind)))
    {
        let mut maze = Maze::new(shape, 31, 31, BLOCK);
        generate_maze(&mut maze, &[source], None, &generate_options(generator));
        assert_eq!(maze[source], OPEN);
        let stats = crate::engine::maze_stats(&maze);
        assert!(stats.open > 31 * 31 / 5, "{shape} {generator}: {}", stats.open);
        // A connected tree has one fewer link than it has cells.
        let factory = NodeFactory::new(31, 31);
        let links: usize = (0..31 * 31)
            .filter_map(|i| factory.at(i / 31, i % 31))
            .filter(|&node| maze[node] == OPEN)
            .map(|node| node.neighbours_open_iter(&maze, &shape).count())
            .sum();
        assert_eq!(links / 2, stats.open - 1, "{shape} {generator}");
    }
}

#[test]
fn square_only_generators_make_a_tree_through_every_room() {
    for (rows, cols) in [(1, 1), (1, 9), (9, 1), (15, 22), (16, 21)] {
        for (row, col) in [(0, 0), (1, 1), (0, 1)] {
            if row >= rows || col >= cols {
                continue;
            }
            let factory = NodeFactory::new(rows, cols);
            let source = factory.at(row, col).unwrap();
            for &generator in GeneratorKind::value_variants().iter().filter(|kind| kind.works_on_rooms()) {
                if matches!(generator, GeneratorKind::Unicursal | GeneratorKind::Bsp) {
                    continue;
                }
                for seed in 0..20 {
                    let mut maze = Maze::new(UnitShape::Square, rows, cols, BLOCK);
                    let options = GenerateOptions {
                        seed,
                        ..generate_options(generator)
                    };
                    generate_maze(&mut maze, &[source], None, &options);
                    assert_eq!(maze[source], OPEN);
                    let rooms = (rows - row % 2).div_ceil(2) * (cols - col % 2).div_ceil(2);
                    let stats = crate::engine::maze_stats(&maze);
                    // A tree over the rooms has one passage fewer than rooms.
                    assert_eq!(stats.open, 2 * rooms - 1, "{generator} {rows}x{cols}");
                    let reached = (0..rows * cols)
                        .filter_map(|i| factory.at(i / cols, i % cols))
                        .filter(|&node| maze[node] == OPEN)
                        .filter(|&node| !solver::bfs(&maze, source, node, &mut None).is_empty())
                        .count();
                    assert_eq!(reached, stats.open, "{generator} {rows}x{cols} seed {seed}");
                }
            }
        }
    }
}

/// Open cells, dead ends, junctions and how many open cells the first one reaches.
fn shape_of(maze: &Maze) -> (usize, usize, usize, usize) {
    let (rows, cols) = (maze.rows(), maze.cols());
    let factory = NodeFactory::new(rows, cols);
    let open: Vec<Node> = (0..rows * cols)
        .filter_map(|i| factory.at(i / cols, i % cols))
        .filter(|&node| maze[node] == OPEN)
        .collect();
    let reached = open
        .iter()
        .filter(|&&node| !solver::bfs(maze, open[0], node, &mut None).is_empty())
        .count();
    let stats = crate::engine::maze_stats(maze);
    (stats.open, stats.dead_ends, stats.junctions, reached)
}

#[test]
fn spiral_and_unicursal_are_single_paths_through_their_rooms() {
    for (rows, cols) in [(4, 4), (4, 11), (10, 5), (21, 21), (23, 18)] {
        for (row, col) in [(0, 0), (1, 1), (rows - 1, cols - 1), (rows / 2, 0)] {
            let source = NodeFactory::new(rows, cols).at(row, col).unwrap();
            for generator in [GeneratorKind::Spiral, GeneratorKind::Unicursal] {
                for seed in 0..10 {
                    let mut maze = Maze::new(UnitShape::Square, rows, cols, BLOCK);
                    let options = GenerateOptions {
                        seed,
                        ..generate_options(generator)
                    };
                    generate_maze(&mut maze, &[source], None, &options);
                    assert_eq!(maze[source], OPEN);
                    let (mut high, mut wide) = ((rows - row % 2).div_ceil(2), (cols - col % 2).div_ceil(2));
                    if generator == GeneratorKind::Unicursal {
                        (high, wide) = (high / 2 * 2, wide / 2 * 2);
                    }
                    let (open, dead_ends, junctions, reached) = shape_of(&maze);
                    let case = format!("{generator} {rows}x{cols} from {row},{col} seed {seed}");
                    assert_eq!((open, dead_ends, junctions, reached), (2 * high * wide - 1, 2, 0, open), "{case}");
                }
            }
        }
    }
    let small = Maze::new(UnitShape::Square, 3, 9, BLOCK);
    assert!(GeneratorKind::Unicursal.refusal(&small, 1).is_some());
    assert_eq!(GeneratorKind::Spiral.refusal(&small, 1), None);
}

#[test]
fn growing_forest_makes_one_loopless_maze_on_every_shape_at_every_mix() {
    let factory = NodeFactory::new(41, 41);
    let source = factory.at(20, 20).unwrap();
    for shape in UnitShape::ALL {
        for mix in [0, 50, 100] {
            let mut maze = Maze::new(shape, 41, 41, BLOCK);
            let options = GenerateOptions {
                mix,
                ..generate_options(GeneratorKind::GrowingForest)
            };
            generate_maze(&mut maze, &[source], None, &options);
            let stats = crate::engine::maze_stats(&maze);
            assert_eq!(maze[source], OPEN);
            assert_eq!(stats.loops, 0, "{shape} {mix}");
            assert!(stats.open > 41 * 41 / 5, "{shape} {mix}: {}", stats.open);
            assert_eq!(shape_of(&maze).3, stats.open, "{shape} {mix}");
        }
    }
}

#[test]
fn bsp_joins_chambers_and_opens_every_room() {
    for (rows, cols) in [(1, 1), (1, 9), (9, 1), (15, 22), (16, 21), (41, 41)] {
        let factory = NodeFactory::new(rows, cols);
        let source = factory.at(0, 0).unwrap();
        for seed in 0..20 {
            let mut maze = Maze::new(UnitShape::Square, rows, cols, BLOCK);
            let options = GenerateOptions {
                seed,
                ..generate_options(GeneratorKind::Bsp)
            };
            generate_maze(&mut maze, &[source], None, &options);
            let (open, _, _, reached) = shape_of(&maze);
            assert_eq!(reached, open, "{rows}x{cols} seed {seed}");
            for row in (0..rows).step_by(2) {
                for col in (0..cols).step_by(2) {
                    assert_eq!(maze[factory.at(row, col).unwrap()], OPEN, "{rows}x{cols} seed {seed}");
                }
            }
        }
    }
}

#[test]
fn ants_make_one_loopless_maze_and_a_walk_makes_a_connected_cave_on_every_shape() {
    let factory = NodeFactory::new(41, 41);
    let source = factory.at(20, 20).unwrap();
    for shape in UnitShape::ALL {
        for seed in 0..3 {
            for generator in [GeneratorKind::Ant, GeneratorKind::DrunkardsWalk] {
                let mut maze = Maze::new(shape, 41, 41, BLOCK);
                let options = GenerateOptions {
                    seed,
                    ..generate_options(generator)
                };
                generate_maze(&mut maze, &[source], None, &options);
                let stats = crate::engine::maze_stats(&maze);
                let case = format!("{shape} {generator} seed {seed}");
                assert_eq!(maze[source], OPEN, "{case}");
                assert!(stats.open > 41 * 41 / 8, "{case}: {}", stats.open);
                assert_eq!(shape_of(&maze).3, stats.open, "{case}");
                if generator == GeneratorKind::Ant {
                    assert_eq!(stats.loops, 0, "{case}");
                }
            }
        }
    }
}

#[test]
fn walkers_work_from_several_sources_and_around_a_mask() {
    let factory = NodeFactory::new(31, 31);
    let sources = [factory.at(2, 2).unwrap(), factory.at(28, 28).unwrap(), factory.at(2, 28).unwrap()];
    for generator in [GeneratorKind::Ant, GeneratorKind::DrunkardsWalk] {
        for seed in 0..4 {
            let mut maze = Maze::new(UnitShape::Square, 31, 31, BLOCK);
            for row in 10..21 {
                for col in 10..21 {
                    maze[factory.at(row, col).unwrap()] = crate::maze::VOID;
                }
            }
            let options = GenerateOptions {
                seed,
                ..generate_options(generator)
            };
            generate_maze(&mut maze, &sources, None, &options);
            let case = format!("{generator} seed {seed}");
            for &source in &sources {
                assert_eq!(maze[source], OPEN, "{case}");
            }
            assert!(
                (10..21).all(|row| (10..21).all(|col| maze[factory.at(row, col).unwrap()] == crate::maze::VOID)),
                "{case}: the mask is left alone"
            );
            assert!(crate::engine::maze_stats(&maze).open > 100, "{case}");
        }
    }
}

#[test]
fn room_generators_cope_with_every_source_and_thin_grids() {
    for generator in [GeneratorKind::Bsp, GeneratorKind::Fractal, GeneratorKind::Gradient, GeneratorKind::Houston] {
        for (rows, cols) in [(1, 1), (1, 2), (2, 1), (3, 3), (2, 9), (9, 2), (12, 13)] {
            let factory = NodeFactory::new(rows, cols);
            for (row, col) in [(0, 0), (rows - 1, cols - 1), (rows / 2, cols / 2), (0, cols - 1)] {
                let source = factory.at(row, col).unwrap();
                let mut maze = Maze::new(UnitShape::Square, rows, cols, BLOCK);
                generate_maze(&mut maze, &[source], None, &generate_options(generator));
                let (open, _, _, reached) = shape_of(&maze);
                let case = format!("{generator} {rows}x{cols} from {row},{col}");
                assert_eq!(maze[source], OPEN, "{case}");
                assert_eq!(reached, open, "{case}");
            }
        }
    }
}

#[test]
fn a_stronger_lean_makes_gradient_corridors_run_further() {
    let source = NodeFactory::new(41, 41).at(0, 0).unwrap();
    let corridor = |mix| {
        let mut maze = Maze::new(UnitShape::Square, 41, 41, BLOCK);
        let options = GenerateOptions {
            mix,
            ..generate_options(GeneratorKind::Gradient)
        };
        generate_maze(&mut maze, &[source], None, &options);
        crate::engine::maze_stats(&maze).corridor_length()
    };
    assert!(corridor(100) > corridor(0));
}

#[test]
fn a_higher_mix_gives_longer_corridors() {
    let source = NodeFactory::new(41, 41).at(20, 20).unwrap();
    let corridor = |mix| {
        let mut maze = Maze::new(UnitShape::Square, 41, 41, BLOCK);
        let options = GenerateOptions {
            mix,
            ..generate_options(GeneratorKind::GrowingTree)
        };
        generate_maze(&mut maze, &[source], None, &options);
        crate::engine::maze_stats(&maze).corridor_length()
    };
    assert!(corridor(100) > corridor(50));
    assert!(corridor(50) > corridor(0));
}

#[test]
fn automaton_mazes_are_connected_and_keep_every_source() {
    let factory = NodeFactory::new(33, 47);
    let sources = [factory.at(0, 0).unwrap(), factory.at(32, 46).unwrap()];
    for generator in [GeneratorKind::Cellular, GeneratorKind::Mazectric] {
        for shape in [UnitShape::Square, UnitShape::Octagon] {
            for seed in 0..10 {
                let mut maze = Maze::new(shape, 33, 47, BLOCK);
                let options = GenerateOptions {
                    seed,
                    ..generate_options(generator)
                };
                generate_maze(&mut maze, &sources, None, &options);
                assert!(sources.iter().all(|&source| maze[source] == OPEN));
                let (open, _, _, reached) = shape_of(&maze);
                assert_eq!(reached, open, "{generator} {shape} {seed}");
                assert!((300..1300).contains(&open), "{generator} {shape} {seed}: {open}");
            }
        }
        assert!(generator.refusal(&Maze::new(UnitShape::Hexagon, 9, 9, BLOCK), 1).is_some());
    }
}

#[test]
fn sparse_shortens_dead_ends_without_cutting_or_removing_ends() {
    let factory = NodeFactory::new(31, 31);
    let (source, destination) = (factory.at(15, 15).unwrap(), factory.at(1, 1).unwrap());
    for shape in UnitShape::ALL {
        let build = |sparse| {
            let mut maze = Maze::new(shape, 31, 31, BLOCK);
            let options = GenerateOptions {
                sparse,
                ..generate_options(GeneratorKind::Dfs)
            };
            generate_maze(&mut maze, &[source], Some(destination), &options);
            maze
        };
        let (full, thinned, bare) = (build(0), build(30), build(100));
        let open = shape_of(&full).0;
        assert_eq!(shape_of(&thinned).0, open - open * 30 / 100, "{shape}");
        for maze in [&thinned, &bare] {
            let (left, _, _, reached) = shape_of(maze);
            assert_eq!(reached, left, "{shape}");
            assert_eq!(maze[source], OPEN);
            assert_eq!(maze[destination], full[destination]);
        }
        // With everything trimmed, only the way between the two ends is left.
        if full[destination] == OPEN {
            assert_eq!(shape_of(&bare).0, solver::bfs(&full, source, destination, &mut None).len(), "{shape}");
        }
    }
}

#[test]
fn aldous_broder_and_wilson_give_every_maze_equally_often() {
    // Three by two rooms can be linked into a tree in 15 ways.
    let source = NodeFactory::new(5, 3).at(0, 0).unwrap();
    for generator in [GeneratorKind::AldousBroder, GeneratorKind::Wilson] {
        let mut counts = std::collections::HashMap::new();
        for seed in 0..3000 {
            let mut maze = Maze::new(UnitShape::Square, 5, 3, BLOCK);
            let options = GenerateOptions {
                seed,
                ..generate_options(generator)
            };
            generate_maze(&mut maze, &[source], None, &options);
            *counts.entry(maze.data.clone()).or_insert(0) += 1;
        }
        assert_eq!(counts.len(), 15, "{generator}");
        // 200 of each is expected.
        assert!(counts.values().all(|&n| (150..250).contains(&n)), "{generator}: {counts:?}");
    }
}

#[test]
fn square_only_generators_refuse_what_they_cannot_do() {
    let square = Maze::new(UnitShape::Square, 5, 5, BLOCK);
    let hexagon = Maze::new(UnitShape::Hexagon, 5, 5, BLOCK);
    let mut masked = square.clone();
    masked.data[0][0] = crate::maze::VOID;
    for &generator in GeneratorKind::value_variants().iter().filter(|kind| kind.works_on_rooms()) {
        assert_eq!(generator.refusal(&square, 1), None);
        assert_eq!(generator.refusal(&Maze::new(UnitShape::Octagon, 5, 5, BLOCK), 1), None);
        assert!(generator.refusal(&hexagon, 1).is_some());
        assert!(generator.refusal(&masked, 1).is_some());
        assert!(generator.refusal(&square, 2).is_some());
    }
    assert_eq!(GeneratorKind::Dfs.refusal(&hexagon, 3), None);
}

#[test]
fn terrain_follows_the_seed_and_leaves_the_walls_alone() {
    let source = NodeFactory::new(21, 21).at(10, 10).unwrap();
    let build = |terrain, streamed: bool| {
        let mut maze = Maze::new(UnitShape::Square, 21, 21, BLOCK);
        let options = GenerateOptions {
            terrain,
            ..generate_options(GeneratorKind::Dfs)
        };
        if streamed {
            generate_maze_stream(&mut maze, &[source], None, &options, &mut |_| {});
        } else {
            generate_maze(&mut maze, &[source], None, &options);
        }
        maze
    };
    let (plain, some) = (build(0, false), build(30, false));
    assert!(!plain.has_terrain() && some.has_terrain());
    let ground = |maze: &Maze| (0..21 * 21).map(|i| maze.terrain(i / 21, i % 21)).collect::<Vec<_>>();
    assert_eq!(build(30, true).data, plain.data);
    assert_eq!(some.data, plain.data);
    assert_eq!(ground(&build(30, true)), ground(&some));
    let count = |terrain| ground(&some).iter().filter(|&&t| t == terrain).count();
    let (mud, water) = (count(Terrain::Mud), count(Terrain::Water));
    let open = plain.data.iter().flatten().filter(|&&cell| cell == OPEN).count();
    assert!(mud > 0 && water > 0 && (mud + water) * 2 < open);
}

#[test]
fn a_seed_repeats_the_maze_in_both_modes_on_every_shape() {
    let factory = NodeFactory::new(15, 15);
    let sources = [factory.at(7, 7).unwrap(), factory.at(2, 3).unwrap()];
    let destination = Some(factory.at(12, 11).unwrap());
    for shape in UnitShape::ALL {
        for &generator in GeneratorKind::value_variants() {
            let options = GenerateOptions {
                jumble_factor: 5,
                max_extra_cycles: 3,
                braid: 25,
                sparse: 0,
                terrain: 0,
                mix: 50,
                ..generate_options(generator)
            };
            let sources = if generator.refusal(&Maze::new(shape, 15, 15, BLOCK), 1).is_some() {
                continue;
            } else if generator.refusal(&Maze::new(shape, 15, 15, BLOCK), 2).is_some() {
                &sources[..1]
            } else {
                &sources[..]
            };
            let build = |seed: u32, streamed: bool| {
                let mut maze = Maze::new(shape, 15, 15, BLOCK);
                let options = GenerateOptions { seed, ..options };
                if streamed {
                    generate_maze_stream(&mut maze, sources, destination, &options, &mut |_| {});
                } else {
                    generate_maze(&mut maze, sources, destination, &options);
                }
                maze.data
            };
            let first = build(9, false);
            assert_eq!(first, build(9, false), "{shape} {generator}: instant");
            assert_eq!(first, build(9, true), "{shape} {generator}: animated");
            assert!((10..30).any(|seed| build(seed, false) != first), "{shape} {generator}: seed unused");
        }
    }
}

/// Every step of a run taken one at a time, and its result.
#[test]
fn a_maze_without_a_goal_keeps_its_route_limit_to_the_farthest_cell() {
    let source = NodeFactory::new(15, 15).at(7, 7).unwrap();
    let mut looped = false;
    for generator in [GeneratorKind::Dfs, GeneratorKind::Cellular, GeneratorKind::DrunkardsWalk] {
        let blank = Maze::new(UnitShape::Square, 15, 15, BLOCK);
        let mut plain = blank.clone();
        assert_eq!(generate_maze(&mut plain, &[source], None, &generate_options(generator)).goal, None);
        let limited = GenerateOptions {
            routes: Routes::UpTo(1),
            ..generate_options(generator)
        };
        let mut maze = blank.clone();
        let goal = generate_maze(&mut maze, &[source], None, &limited).goal;
        let goal = goal.unwrap_or_else(|| panic!("{generator}"));
        assert!(goal != source && maze[goal] == OPEN, "{generator}");
        assert_eq!(solve_all_paths(&maze, source, goal, 10).paths.len(), 1, "{generator}");
        // The limit took routes away that the generator made.
        looped |= solve_all_paths(&plain, source, goal, 10).paths.len() > 1;
    }
    assert!(looped);
}

#[test]
fn a_route_limit_holds_with_extra_loops_and_braid_which_go_elsewhere() {
    let factory = NodeFactory::new(25, 25);
    let (source, goal) = (factory.at(0, 0).unwrap(), factory.at(24, 24).unwrap());
    for limit in [1, 3] {
        let plain = GenerateOptions {
            routes: Routes::UpTo(limit),
            ..generate_options(GeneratorKind::Dfs)
        };
        let looped = GenerateOptions {
            max_extra_cycles: 40,
            braid: 50,
            ..plain
        };
        let (mut before, mut after) =
            (Maze::new(UnitShape::Square, 25, 25, BLOCK), Maze::new(UnitShape::Square, 25, 25, BLOCK));
        generate_maze(&mut before, &[source], Some(goal), &plain);
        generate_maze(&mut after, &[source], Some(goal), &looped);
        let routes = crate::maze::cycles::count_routes(&after, source, goal, 20);
        assert!((1..=usize::from(limit)).contains(&routes), "limit {limit}: {routes} routes");
        let stats = |maze: &Maze| crate::engine::maze_stats(maze);
        assert!(stats(&after).dead_ends < stats(&before).dead_ends, "limit {limit}: braided");
        assert!(stats(&after).loops > stats(&before).loops, "limit {limit}: looped");
    }
}

#[test]
fn guided_generators_make_the_same_mazes_with_every_heuristic() {
    use crate::maze::heuristics::*;
    let heuristics = [
        Heuristic::Manhattan,
        Heuristic::Euclidean,
        Heuristic::Chebyshev,
        Heuristic::Octile,
        Heuristic::Hex,
        Heuristic::Dijkstra,
    ];
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Cairo] {
        for generator in [GeneratorKind::AStar, GeneratorKind::BeamSearch] {
            for heuristic in heuristics {
                let factory = NodeFactory::new(15, 15);
                let (source, goal) = (factory.at(1, 1).unwrap(), factory.at(13, 13).unwrap());
                let mut maze = Maze::new(shape, 15, 15, BLOCK);
                let options = GenerateOptions {
                    heuristic,
                    jumble_factor: 3,
                    seed: 5,
                    ..generate_options(generator)
                };
                generate_maze(&mut maze, &[source], Some(goal), &options);
                for &cell in maze.data.iter().flatten() {
                    hash = (hash ^ cell as u8 as u64).wrapping_mul(0x100_0000_01b3);
                }
            }
        }
    }
    assert_eq!(hash, 9171637513556027237);
}

/// Open cells, how many of them the source reaches, and links between open cells.
fn reach(maze: &Maze, source: Node) -> (usize, usize, usize) {
    let factory = NodeFactory::new(maze.rows(), maze.cols());
    let open: Vec<Node> = (0..maze.rows() * maze.cols())
        .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
        .filter(|&node| maze[node] == OPEN)
        .collect();
    let links = open
        .iter()
        .map(|node| node.neighbours_open_iter(maze, &maze.unit_shape).count())
        .sum::<usize>()
        / 2;
    let mut seen = std::collections::HashSet::from([source]);
    let mut queue = vec![source];
    while let Some(node) = queue.pop() {
        queue.extend(
            node.neighbours_open_iter(maze, &maze.unit_shape)
                .filter(|&next| seen.insert(next)),
        );
    }
    (open.len(), seen.len(), links)
}

/// Generators whose mazes may hold loops.
const LOOPED: [GeneratorKind; 4] =
    [GeneratorKind::Bsp, GeneratorKind::Cellular, GeneratorKind::Mazectric, GeneratorKind::DrunkardsWalk];

#[test]
fn every_generator_opens_a_connected_maze_over_much_of_every_shape() {
    let factory = NodeFactory::new(20, 20);
    let (source, destination) = (factory.at(10, 10).unwrap(), factory.at(17, 17).unwrap());
    for shape in UnitShape::ALL {
        for &generator in GeneratorKind::value_variants() {
            let blank = Maze::new(shape, 20, 20, BLOCK);
            if generator.refusal(&blank, 1).is_some() {
                continue;
            }
            for seed in 1..=3 {
                let mut maze = blank.clone();
                let options = GenerateOptions {
                    seed,
                    ..generate_options(generator)
                };
                generate_maze(&mut maze, &[source], Some(destination), &options);
                let at = format!("{shape} {generator} seed {seed}");
                let cells = maze.data.iter().flatten().filter(|&&cell| cell != crate::maze::VOID).count();
                let (open, reached, links) = reach(&maze, source);
                assert!(open * 100 > cells * 12, "{at}: {open} of {cells} open");
                assert_eq!(reached, open, "{at}: open cells the source does not reach");
                if LOOPED.contains(&generator) {
                    continue;
                }
                assert_eq!(links + 1, open, "{at}: loops");
                // A perfect maze grown cell by cell stops only when no blocked cell could still
                // join it; those on rooms leave the cells between passages.
                if generator.refusal(&Maze::new(UnitShape::Hexagon, 20, 20, BLOCK), 1).is_some() {
                    continue;
                }
                let growable = (0..20 * 20)
                    .filter_map(|i| factory.at(i / 20, i % 20))
                    .filter(|&node| maze[node] == BLOCK)
                    .find(|node| node.neighbours_open_iter(&maze, &shape).count() == 1);
                assert_eq!(growable, None, "{at}: stopped with room to grow");
            }
        }
    }
}
