use super::*;
use crate::maze::NodeHeuFn;
use crate::maze::Rank;
use crate::maze::heuristics::{dijkstra_heuristic, hex_heuristic, manhattan_heuristic};
use crate::maze::steps::replay;
use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};
use std::collections::{HashMap, HashSet, VecDeque};

fn open_grid(rows: usize, cols: usize) -> Maze {
    Maze::new(UnitShape::Square, rows, cols, OPEN)
}

fn reference_distance(maze: &Maze, source: Node, destination: Node) -> Option<usize> {
    let mut queue = VecDeque::from([(source, 0)]);
    let mut visited = HashSet::from([source]);
    while let Some((current, depth)) = queue.pop_front() {
        if current == destination {
            return Some(depth);
        }
        for next in current.neighbours_open_iter(maze, &maze.unit_shape) {
            if visited.insert(next) {
                queue.push_back((next, depth + 1));
            }
        }
    }
    None
}

#[test]
fn optimal_searches_match_bfs_on_cyclic_and_disconnected_grids() {
    for shape in UnitShape::ALL {
        for seed in 0..50u64 {
            let mut maze = Maze::new(shape, 8, 8, OPEN);
            let mut random = seed + 1;
            for row in maze.data.iter_mut().take(8) {
                for cell in row.iter_mut().take(8) {
                    random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
                    if random >> 61 < 2 {
                        *cell = BLOCK;
                    }
                }
            }
            let factory = NodeFactory::new(8, 8);
            let source = factory.at(0, 0).unwrap();
            let destination = factory.at(7, 7).unwrap();
            maze[source] = OPEN;
            maze[destination] = OPEN;
            let expected = reference_distance(&maze, source, destination).map_or(0, |distance| distance + 1);
            for (name, path) in [
                ("bfs", bfs(&maze, source, destination, &mut None)),
                ("astar", a_star(&maze, source, destination, dijkstra_heuristic, &mut None)),
                ("dead-end", dead_end_filling(&maze, source, destination, &mut None)),
                ("both-ends", bidirectional_bfs(&maze, source, destination, &mut None)),
                ("weight 1", weighted_a_star(&maze, source, destination, dijkstra_heuristic, 1.0, &mut None)),
            ] {
                assert_eq!(path.len(), expected, "{shape} seed {seed}: {name}");
                assert!(
                    path.windows(2)
                        .all(|pair| pair[0].neighbours_open_iter(&maze, &shape).any(|n| n == pair[1]))
                );
            }
            if shape == UnitShape::Square {
                let path = a_star(&maze, source, destination, manhattan_heuristic, &mut None);
                assert_eq!(path.len(), expected, "{shape} seed {seed}: manhattan A*");
            } else if matches!(shape, UnitShape::Hexagon) {
                let path = a_star(&maze, source, destination, hex_heuristic, &mut None);
                assert_eq!(path.len(), expected, "{shape} seed {seed}: hex A*");
            }
        }
    }
}

#[test]
fn optimal_searches_handle_same_source_and_disconnected_destination() {
    let maze = Maze::from(UnitShape::Square, vec![vec![OPEN, BLOCK, OPEN]]);
    let factory = NodeFactory::new(1, 3);
    let source = factory.at(0, 0).unwrap();
    let destination = factory.at(0, 2).unwrap();
    for target in [source, destination] {
        let expected = if target == source { vec![source] } else { Vec::new() };
        assert_eq!(bfs(&maze, source, target, &mut None), expected);
        assert_eq!(a_star(&maze, source, target, dijkstra_heuristic, &mut None), expected);
    }
}

#[test]
fn bidirectional_bfs_matches_bfs_between_every_pair_and_streams_alike() {
    for shape in UnitShape::ALL {
        let mut maze = Maze::new(shape, 6, 6, OPEN);
        for (row, col) in [(1, 1), (1, 2), (2, 4), (3, 1), (4, 3)] {
            maze.data[row][col] = BLOCK;
        }
        let factory = NodeFactory::new(6, 6);
        let open: Vec<Node> = (0..36)
            .filter_map(|i| factory.at(i / 6, i % 6))
            .filter(|&node| maze[node] == OPEN)
            .collect();
        for &source in &open {
            for &destination in &open {
                let path = bidirectional_bfs(&maze, source, destination, &mut None);
                let expected = reference_distance(&maze, source, destination).map_or(0, |d| d + 1);
                assert_eq!(path.len(), expected, "{shape} {source:?} {destination:?}");
                if expected > 0 {
                    assert_eq!((path[0], path[expected - 1]), (source, destination));
                }
                assert!(
                    path.windows(2)
                        .all(|pair| pair[0].neighbours_open_iter(&maze, &shape).any(|n| n == pair[1]))
                );
                let mut tracer = Some(Vec::new());
                bidirectional_bfs(&maze, source, destination, &mut tracer);
                let mut streamed = Vec::new();
                let route = bidirectional_bfs_stream(&maze, source, destination, &mut |s| streamed.push(s));
                assert_eq!((route, Some(streamed)), (path, tracer));
            }
        }
    }
}

#[test]
fn weighted_a_star_stays_within_its_weight_and_visits_less() {
    let maze = open_grid(20, 20);
    let factory = NodeFactory::new(20, 20);
    let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(19, 19).unwrap());
    let run = |weight| {
        let mut steps = 0;
        let path = weighted_a_star_stream(&maze, source, destination, manhattan_heuristic, weight, &mut |_| {
            steps += 1;
        });
        (path.len() - 1, steps)
    };
    let (exact, exact_steps) = run(1.0);
    let (fast, fast_steps) = run(3.0);
    assert_eq!(exact, 38);
    assert!(fast <= 3 * exact);
    // Ties go to the cell furthest along, so plain A* already walks straight across open ground.
    assert!(fast_steps <= exact_steps, "{fast_steps} {exact_steps}");

    // Mud around a longer clear way: the bound is on cost, not on cells.
    let mut rough = open_grid(5, 5);
    for col in 1..4 {
        rough.set_terrain(0, col, crate::maze::Terrain::Water);
    }
    let end = NodeFactory::new(5, 5).at(0, 4).unwrap();
    let cost = |path: Vec<Node>| path.iter().skip(1).map(|&node| rough.cost(node)).sum::<u32>();
    let from = NodeFactory::new(5, 5).at(0, 0).unwrap();
    let cheapest = cost(a_star(&rough, from, end, dijkstra_heuristic, &mut None));
    assert!(cost(weighted_a_star(&rough, from, end, manhattan_heuristic, 2.0, &mut None)) <= 2 * cheapest);
}

#[test]
fn weighted_a_star_keeps_its_bound_and_streams_alike_on_every_shape() {
    let factory = NodeFactory::new(9, 9);
    let source = factory.at(0, 0).unwrap();
    for shape in UnitShape::ALL {
        // Only pairs that never overestimate carry the bound.
        let mut heuristics: Vec<NodeHeuFn> = vec![dijkstra_heuristic];
        match shape.to_string().as_str() {
            "square" | "octagon" => heuristics.extend([manhattan_heuristic as NodeHeuFn, hex_heuristic]),
            "hexagon" | "brick" => heuristics.push(hex_heuristic),
            _ => {}
        }
        for seed in 0..60 {
            let maze = rough_grid(shape, seed);
            for destination in [factory.at(8, 8).unwrap(), source] {
                let cheapest = a_star(&maze, source, destination, dijkstra_heuristic, &mut None);
                for &heu in &heuristics {
                    for weight in [1.0, 2.0, 10.0] {
                        let case = format!("{shape} seed {seed} weight {weight}");
                        let mut tracer = Some(Vec::new());
                        let path = weighted_a_star(&maze, source, destination, heu, weight, &mut tracer);
                        let mut streamed = Vec::new();
                        let again = weighted_a_star_stream(&maze, source, destination, heu, weight, &mut |step| {
                            streamed.push(step)
                        });
                        assert_eq!((again, Some(streamed)), (path.clone(), tracer), "{case}");

                        assert_eq!(path.is_empty(), cheapest.is_empty(), "{case}");
                        if path.is_empty() {
                            continue;
                        }
                        assert_route(&maze, &path, source, destination);
                        let bound = weight * cost_of(&maze, &cheapest) as f32;
                        assert!(cost_of(&maze, &path) as f32 <= bound, "{case}");
                    }
                }
            }
        }
    }
}

/// A grid with some cells blocked and some costly, differing by `seed`.
fn rough_grid(shape: UnitShape, seed: u32) -> Maze {
    let mut random = crate::maze::Random::new(seed);
    let mut maze = Maze::new(shape, 9, 9, OPEN);
    for row in 0..9 {
        for col in 0..9 {
            match random.below(10) {
                0..=2 => maze.data[row][col] = BLOCK,
                3 => maze.set_terrain(row, col, crate::maze::Terrain::Mud),
                4 => maze.set_terrain(row, col, crate::maze::Terrain::Water),
                _ => {}
            }
        }
    }
    maze.data[0][0] = OPEN;
    maze.data[8][8] = OPEN;
    maze
}

fn cost_of(maze: &Maze, path: &[Node]) -> u32 {
    path.iter().skip(1).map(|&node| maze.cost(node)).sum()
}

fn assert_route(maze: &Maze, path: &[Node], source: Node, destination: Node) {
    assert_eq!((path.first(), path.last()), (Some(&source), Some(&destination)));
    assert!(
        path.windows(2)
            .all(|pair| { pair[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == pair[1]) })
    );
}

#[test]
fn bidirectional_a_star_costs_the_same_as_dijkstra_with_and_without_terrain() {
    let factory = NodeFactory::new(9, 9);
    let source = factory.at(0, 0).unwrap();
    for shape in UnitShape::ALL {
        let mut heuristics: Vec<NodeHeuFn> = vec![dijkstra_heuristic];
        match shape {
            UnitShape::Square => heuristics.push(manhattan_heuristic),
            UnitShape::Hexagon => heuristics.push(hex_heuristic),
            _ => {}
        }
        for seed in 0..60 {
            let maze = rough_grid(shape, seed);
            for destination in [factory.at(8, 8).unwrap(), factory.at(0, 0).unwrap()] {
                let cheapest = a_star(&maze, source, destination, dijkstra_heuristic, &mut None);
                for &heu in &heuristics {
                    let path = bidirectional_a_star(&maze, source, destination, heu, &mut None);
                    assert_eq!(path.is_empty(), cheapest.is_empty(), "{shape} {seed}");
                    if path.is_empty() {
                        continue;
                    }
                    assert_route(&maze, &path, source, destination);
                    assert_eq!(cost_of(&maze, &path), cost_of(&maze, &cheapest), "{shape} {seed}");
                    let mut streamed = 0;
                    let again = bidirectional_a_star_stream(&maze, source, destination, heu, &mut |_| streamed += 1);
                    assert_eq!(again, path);
                    assert!(streamed > 0);
                }
            }
        }
    }
}

#[test]
fn tremaux_finds_a_route_wherever_there_is_one() {
    let factory = NodeFactory::new(9, 9);
    let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(8, 8).unwrap());
    for shape in UnitShape::ALL {
        for seed in 0..60 {
            let maze = rough_grid(shape, seed);
            let reachable = reference_distance(&maze, source, destination).is_some();
            let mut tracer = Some(Vec::new());
            let path = tremaux(&maze, source, destination, &mut tracer);
            assert_eq!(!path.is_empty(), reachable, "{shape} {seed}");
            if reachable {
                assert_route(&maze, &path, source, destination);
            }
            let mut streamed = Vec::new();
            tremaux_stream(&maze, source, destination, &mut |step| streamed.push(step));
            assert_eq!(Some(streamed), tracer);
        }
    }
}

#[test]
fn flood_fill_walks_to_the_destination_wherever_there_is_a_route() {
    let factory = NodeFactory::new(9, 9);
    let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(8, 8).unwrap());
    for shape in UnitShape::ALL {
        for seed in 0..60 {
            let maze = rough_grid(shape, seed);
            let reachable = reference_distance(&maze, source, destination).is_some();
            let mut tracer = Some(Vec::new());
            let path = flood_fill(&maze, source, destination, &mut tracer);
            assert_eq!(!path.is_empty(), reachable, "{shape} {seed}");
            if reachable {
                assert_route(&maze, &path, source, destination);
            }
            let mut streamed = Vec::new();
            flood_fill_stream(&maze, source, destination, &mut |step| streamed.push(step));
            assert_eq!(Some(streamed), tracer);
        }
    }
}

#[test]
fn ida_star_is_cheapest_on_trees_and_gives_up_rather_than_running_on() {
    let factory = NodeFactory::new(15, 15);
    let source = factory.at(7, 7).unwrap();
    for shape in UnitShape::ALL {
        let mut maze = Maze::new(shape, 15, 15, BLOCK);
        crate::maze::generator::dfs(&mut maze, &mut crate::maze::Random::new(3), &[source], &mut None);
        for destination in (0..225).filter_map(|i| factory.at(i / 15, i % 15)).step_by(7) {
            if maze[destination] != OPEN {
                continue;
            }
            let path = ida_star(&maze, source, destination, dijkstra_heuristic, &mut None);
            let expected = reference_distance(&maze, source, destination).map_or(0, |d| d + 1);
            assert_eq!(path.len(), expected, "{shape} {destination:?}");
            let mut steps = 0;
            let streamed = ida_star_stream(&maze, source, destination, dijkstra_heuristic, &mut |_| steps += 1);
            assert_eq!(streamed, path);
            assert!(steps > 0);
        }
    }

    // An open grid has far too many routes to try with no heuristic to cut them off.
    let open = open_grid(30, 30);
    let factory = NodeFactory::new(30, 30);
    let (from, to) = (factory.at(0, 0).unwrap(), factory.at(29, 29).unwrap());
    let mut steps = 0;
    let path = ida_star_stream(&open, from, to, dijkstra_heuristic, &mut |_| steps += 1);
    assert!(path.is_empty());
    assert_eq!(steps, IDA_STEP_LIMIT);
}

#[test]
fn the_left_hand_follower_takes_the_other_way_round() {
    // A ring around one blocked cell, crossed from one side to the other.
    let mut maze = open_grid(3, 3);
    maze.data[1][1] = BLOCK;
    let factory = NodeFactory::new(3, 3);
    let (source, destination) = (factory.at(1, 0).unwrap(), factory.at(1, 2).unwrap());
    let right = wall_follower(&maze, source, destination, &mut None);
    let left = left_wall_follower(&maze, source, destination, &mut None);
    assert_route(&maze, &right, source, destination);
    assert_route(&maze, &left, source, destination);
    assert_ne!(left, right);
    let mut steps = 0;
    let streamed = left_wall_follower_stream(&maze, source, destination, &mut |_| steps += 1);
    assert_eq!(streamed, left);
    assert!(steps > 0);
}

#[test]
fn solver_finds_path_for_all_algorithms() {
    let maze = open_grid(4, 4);
    let f = NodeFactory::new(4, 4);
    let source = f.at(0, 0).unwrap();
    let destination = f.at(3, 3).unwrap();

    let bfs_path = bfs(&maze, source, destination, &mut None);
    assert_eq!(bfs_path.first(), Some(&source));
    assert_eq!(bfs_path.last(), Some(&destination));

    let dfs_path = dfs(&maze, source, destination, &mut None);
    assert_eq!(dfs_path.first(), Some(&source));
    assert_eq!(dfs_path.last(), Some(&destination));

    let beam_path = beam_search(&maze, source, destination, manhattan_heuristic, &mut None);
    assert_eq!(beam_path.first(), Some(&source));
    assert_eq!(beam_path.last(), Some(&destination));

    let primed_path = greedy_best_first(&maze, source, destination, manhattan_heuristic, &mut None);
    assert_eq!(primed_path.first(), Some(&source));
    assert_eq!(primed_path.last(), Some(&destination));

    let astar_path = a_star(&maze, source, destination, manhattan_heuristic, &mut None);
    assert_eq!(astar_path.first(), Some(&source));
    assert_eq!(astar_path.last(), Some(&destination));
}

#[test]
fn stream_variants_emit_trace_steps() {
    let maze = open_grid(3, 3);
    let f = NodeFactory::new(3, 3);
    let source = f.at(0, 0).unwrap();
    let destination = f.at(2, 2).unwrap();

    let mut bfs_steps = 0usize;
    let mut emit_bfs = |_| bfs_steps += 1;
    let path = bfs_stream(&maze, source, destination, &mut emit_bfs);
    assert!(bfs_steps > 0);
    assert!(!path.is_empty());

    let mut dfs_steps = 0usize;
    let mut emit_dfs = |_| dfs_steps += 1;
    let path = dfs_stream(&maze, source, destination, &mut emit_dfs);
    assert!(dfs_steps > 0);
    assert!(!path.is_empty());

    let mut gbf_steps = 0usize;
    let mut emit_gbf = |_| gbf_steps += 1;
    let path = greedy_best_first_stream(&maze, source, destination, manhattan_heuristic, &mut emit_gbf);
    assert!(gbf_steps > 0);
    assert!(!path.is_empty());

    let mut beam_steps = 0usize;
    let mut emit_beam = |_| beam_steps += 1;
    let path = beam_search_stream(&maze, source, destination, manhattan_heuristic, &mut emit_beam);
    assert!(beam_steps > 0);
    assert!(!path.is_empty());

    let mut astar_steps = 0usize;
    let mut emit_astar = |_| astar_steps += 1;
    let path = a_star_stream(&maze, source, destination, manhattan_heuristic, &mut emit_astar);
    assert!(astar_steps > 0);
    assert!(!path.is_empty());
}

fn is_valid_path(maze: &Maze, path: &[Node], source: Node, destination: Node) -> bool {
    path.first() == Some(&source)
        && path.last() == Some(&destination)
        && path
            .windows(2)
            .all(|pair| pair[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == pair[1]))
        && path.iter().collect::<HashSet<_>>().len() == path.len()
}

#[test]
fn wall_follower_emits_ranked_paths_and_erases_backtracked_nodes() {
    let maze = Maze::from(
        UnitShape::Square,
        vec![vec![BLOCK, BLOCK, BLOCK], vec![OPEN, OPEN, OPEN], vec![BLOCK, BLOCK, BLOCK]],
    );
    let factory = NodeFactory::new(3, 3);
    let source = factory.at(1, 1).unwrap();
    let dead_end = factory.at(1, 0).unwrap();
    let destination = factory.at(1, 2).unwrap();
    let mut trace = Some(Vec::new());
    let path = wall_follower(&maze, source, destination, &mut trace);
    let mut stream = Vec::new();
    let streamed_path = wall_follower_stream(&maze, source, destination, &mut |step| stream.push(step));

    assert_eq!(path, vec![source, destination]);
    assert_eq!(streamed_path, path);
    assert_eq!(wall_follower(&maze, source, destination, &mut None), path);
    assert_eq!(
        replay(&stream),
        vec![
            HashMap::from([(source, Rank::MAX)]),
            HashMap::from([(source, Rank::MAX - 1), (dead_end, Rank::MAX)]),
            HashMap::from([(source, Rank::MAX)]),
            HashMap::from([(source, Rank::MAX - 1), (destination, Rank::MAX)]),
        ]
    );
    assert_eq!(trace.unwrap(), stream);
}

#[test]
fn wall_follower_emits_source_peak_when_stationary_or_blocked() {
    let maze = Maze::from(UnitShape::Square, vec![vec![OPEN, BLOCK, OPEN]]);
    let factory = NodeFactory::new(1, 3);
    let source = factory.at(0, 0).unwrap();
    let destination = factory.at(0, 2).unwrap();

    for (target, expected_path) in [(source, vec![source]), (destination, Vec::new())] {
        let mut steps = Vec::new();
        let path = wall_follower_stream(&maze, source, target, &mut |step| steps.push(step));
        assert_eq!(path, expected_path);
        assert_eq!(replay(&steps), vec![HashMap::from([(source, Rank::MAX)])]);
    }
}

#[test]
fn wall_follower_ranks_the_entire_forward_path() {
    let maze = open_grid(1, 5);
    let factory = NodeFactory::new(1, 5);
    let source = factory.at(0, 0).unwrap();
    let destination = factory.at(0, 4).unwrap();
    let mut steps = Vec::new();
    let path = wall_follower_stream(&maze, source, destination, &mut |step| steps.push(step));

    assert_eq!(path, (0..5).map(|col| factory.at(0, col).unwrap()).collect::<Vec<_>>());
    assert_eq!(steps.len(), path.len());
    for (index, step) in replay(&steps).iter().enumerate() {
        assert_eq!(step.len(), index + 1);
        for (position, node) in path[..=index].iter().enumerate() {
            assert_eq!(step[node], Rank::MAX - (index - position) as Rank);
        }
    }
}

#[test]
fn wall_follower_solves_every_tree_maze_and_stays_valid_with_loops() {
    for shape in UnitShape::ALL {
        let factory = NodeFactory::new(15, 15);
        let source = factory.at(7, 7).unwrap();
        for cycles in [0, 5] {
            let mut maze = Maze::new(shape, 15, 15, BLOCK);
            crate::maze::generator::dfs(&mut maze, &mut crate::maze::Random::new(1), &[source], &mut None);
            crate::maze::cycles::add_sparse_cycles(
                &mut maze,
                &mut crate::maze::Random::new(1),
                cycles,
                &[source],
                None,
            );
            for row in (0..15).step_by(3) {
                for col in (0..15).step_by(4) {
                    let Some(destination) = factory.at(row, col) else { continue };
                    if maze[destination] != OPEN || destination == source {
                        continue;
                    }
                    let path = wall_follower(&maze, source, destination, &mut None);
                    let stream = wall_follower_stream(&maze, source, destination, &mut |_| {});
                    assert_eq!(path.len(), stream.len(), "{shape}");
                    if cycles == 0 {
                        let shortest = bfs(&maze, source, destination, &mut None);
                        assert_eq!(path, shortest, "{shape} tree maze");
                    } else if !path.is_empty() {
                        assert!(is_valid_path(&maze, &path, source, destination), "{shape}");
                    }
                }
            }
        }
    }
}

#[test]
fn dead_end_filling_returns_shortest_route_through_loops_and_emits_fills() {
    let mut maze = Maze::new(UnitShape::Square, 3, 5, OPEN);
    let factory = NodeFactory::new(3, 5);
    maze[factory.at(1, 1).unwrap()] = BLOCK;
    maze[factory.at(1, 3).unwrap()] = BLOCK;
    let (source, destination) = (factory.at(0, 0).unwrap(), factory.at(0, 4).unwrap());
    let mut steps = 0;
    let path = dead_end_filling_stream(&maze, source, destination, &mut |_| steps += 1);
    assert_eq!(path.len(), 5);
    assert!(is_valid_path(&maze, &path, source, destination));
    assert_eq!(steps, 0, "a ring of corridors has no dead ends");

    let mut tree = Maze::new(UnitShape::Square, 9, 9, BLOCK);
    let tree_source = NodeFactory::new(9, 9).at(4, 4).unwrap();
    crate::maze::generator::dfs(&mut tree, &mut crate::maze::Random::new(1), &[tree_source], &mut None);
    let mut trace = Some(vec![]);
    let far = (0..9)
        .flat_map(|r| (0..9).map(move |c| (r, c)))
        .filter_map(|(r, c)| NodeFactory::new(9, 9).at(r, c))
        .find(|n| tree[*n] == OPEN && *n != tree_source)
        .unwrap();
    assert!(!dead_end_filling(&tree, tree_source, far, &mut trace).is_empty());
    assert!(!trace.unwrap().is_empty());
}
