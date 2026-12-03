use crate::cli::{AmazeingContext, ArgProcedure};
use crate::maze::node::WeightDirection;
use crate::maze::{
    DNodeWeightedBackward, DNodeWeightedForward, Maze, Node, NodeHeuFn, Trace, Tracer, generator, paths, solver,
};
use std::time::Instant;

fn add_requested_cycles(maze: &mut Maze, sources: &[Node], destination: Option<Node>, limit: usize) {
    if limit == 0 {
        return;
    }
    let mut protected = sources.to_vec();
    protected.extend(destination);
    let added = crate::maze::cycles::add_sparse_cycles(maze, limit, &protected);
    if added < limit {
        eprintln!("Added {added} of {limit} requested extra cycles; no more eligible cells remain.");
    } else {
        println!("Added {added} extra cycles.");
    }
}

pub(crate) fn solve_maze(
    maze: &Maze,
    source: Node,
    destination: Node,
    procedure: &ArgProcedure,
    heuristic: NodeHeuFn,
    tracer: &mut Option<Tracer>,
) -> Vec<Node> {
    let start = Instant::now();
    let solution = match procedure {
        ArgProcedure::Bfs => solver::bfs(maze, source, destination, tracer),
        ArgProcedure::Dfs => solver::dfs(maze, source, destination, tracer),
        ArgProcedure::DeadEndFilling => solver::dead_end_filling(maze, source, destination, tracer),
        ArgProcedure::WallFollower => solver::wall_follower(maze, source, destination, tracer),
        ArgProcedure::Prim | ArgProcedure::Kruskal | ArgProcedure::GrowingTree | ArgProcedure::HuntAndKill => {
            panic!("{procedure} is only available for maze generation, not solving.")
        }
        ArgProcedure::BeamSearch => solver::beam_search(maze, source, destination, heuristic, tracer),
        ArgProcedure::GreedyBestFirst => solver::greedy_best_first(maze, source, destination, heuristic, tracer),
        ArgProcedure::AStar => solver::a_star(maze, source, destination, heuristic, tracer),
    };
    println!("Solved maze in {:?}", start.elapsed());
    solution
}

/// Every simple route from `source` to `destination`, shortest first.
///
/// When the cap truncates enumeration, the BFS shortest route is still guaranteed to be present.
pub(crate) fn solve_all_paths(maze: &Maze, source: Node, destination: Node, max_paths: usize) -> Vec<Vec<Node>> {
    let start = Instant::now();
    let mut found = paths::all_simple_paths(maze, source, destination, max_paths);
    if found.truncated {
        eprintln!("Path limit of {max_paths} reached; more alternative paths may exist (raise --max-paths).");
        let shortest = solver::bfs(maze, source, destination, &mut None);
        if found.paths.first().is_none_or(|p| p.len() > shortest.len()) {
            found.paths.insert(0, shortest);
            found.paths.truncate(max_paths);
        }
    }
    println!("Found {} path(s) in {:?}", found.paths.len(), start.elapsed());
    found.paths
}

/// Runs [`solve_all_paths`] on a background thread so the UI stays responsive.
///
/// Dropping the receiver discards the result; the search itself is bounded by a work budget.
pub(crate) fn spawn_all_paths(
    maze: &Maze,
    source: Node,
    destination: Node,
    max_paths: usize,
) -> std::sync::mpsc::Receiver<Vec<Vec<Node>>> {
    let maze = maze.clone();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(solve_all_paths(&maze, source, destination, max_paths));
    });
    receiver
}

pub(crate) fn solve_maze_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    procedure: &ArgProcedure,
    heuristic: NodeHeuFn,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    let start = Instant::now();
    let solution = match procedure {
        ArgProcedure::Bfs => solver::bfs_stream(maze, source, destination, emit),
        ArgProcedure::Dfs => solver::dfs_stream(maze, source, destination, emit),
        ArgProcedure::DeadEndFilling => solver::dead_end_filling_stream(maze, source, destination, emit),
        ArgProcedure::WallFollower => solver::wall_follower_stream(maze, source, destination, emit),
        ArgProcedure::Prim | ArgProcedure::Kruskal | ArgProcedure::GrowingTree | ArgProcedure::HuntAndKill => {
            panic!("{procedure} is only available for maze generation, not solving.")
        }
        ArgProcedure::BeamSearch => solver::beam_search_stream(maze, source, destination, heuristic, emit),
        ArgProcedure::GreedyBestFirst => solver::greedy_best_first_stream(maze, source, destination, heuristic, emit),
        ArgProcedure::AStar => solver::a_star_stream(maze, source, destination, heuristic, emit),
    };
    println!("Solved maze in {:?}", start.elapsed());
    solution
}

pub(crate) fn generate_maze(
    maze: &mut Maze,
    sources: &[Node],
    destination: Option<Node>,
    context: &AmazeingContext,
    tracer: &mut Option<Tracer>,
) {
    let start = Instant::now();
    match context.procedure {
        ArgProcedure::Bfs => generator::bfs(maze, sources, tracer),
        ArgProcedure::Dfs => generator::dfs(maze, sources, tracer),
        ArgProcedure::Prim => generator::prim(maze, sources, tracer),
        ArgProcedure::Kruskal => generator::kruskal(maze, sources, tracer),
        ArgProcedure::GrowingTree => generator::growing_tree(maze, sources, tracer),
        ArgProcedure::HuntAndKill => generator::hunt_and_kill(maze, sources, tracer),
        ArgProcedure::BeamSearch => {
            let target = destination.unwrap_or_else(|| *sources.first().expect("at least one source is required"));
            generator::beam_search(maze, sources, target, context.heuristic, context.jumble_factor, tracer)
        }
        ArgProcedure::GreedyBestFirst | ArgProcedure::DeadEndFilling | ArgProcedure::WallFollower => {
            panic!("{} is only available for maze solving, not generation.", context.procedure)
        }
        ArgProcedure::AStar => {
            let a_star_fn = match context.weight_direction {
                WeightDirection::Backward => generator::a_star::<DNodeWeightedBackward>,
                _ => generator::a_star::<DNodeWeightedForward>,
            };
            a_star_fn(maze, sources, destination.unwrap(), context.heuristic, context.jumble_factor, tracer)
        }
    }
    add_requested_cycles(maze, sources, destination, context.max_extra_cycles);
    println!("generated {} maze in {:?}", sources.len(), start.elapsed());
}

pub(crate) fn generate_maze_stream(
    maze: &mut Maze,
    sources: &[Node],
    destination: Option<Node>,
    context: &AmazeingContext,
    emit: &mut dyn FnMut(Trace),
) {
    let start = Instant::now();
    match context.procedure {
        ArgProcedure::Bfs => generator::bfs_stream(maze, sources, emit),
        ArgProcedure::Dfs => generator::dfs_stream(maze, sources, emit),
        ArgProcedure::Prim => generator::prim_stream(maze, sources, emit),
        ArgProcedure::Kruskal => generator::kruskal_stream(maze, sources, emit),
        ArgProcedure::GrowingTree => generator::growing_tree_stream(maze, sources, emit),
        ArgProcedure::HuntAndKill => generator::hunt_and_kill_stream(maze, sources, emit),
        ArgProcedure::BeamSearch => {
            let target = destination.unwrap_or_else(|| *sources.first().expect("at least one source is required"));
            generator::beam_search_stream(maze, sources, target, context.heuristic, context.jumble_factor, emit)
        }
        ArgProcedure::GreedyBestFirst | ArgProcedure::DeadEndFilling | ArgProcedure::WallFollower => {
            panic!("{} is only available for maze solving, not generation.", context.procedure)
        }
        ArgProcedure::AStar => {
            let a_star_fn = match context.weight_direction {
                WeightDirection::Backward => generator::a_star_stream::<DNodeWeightedBackward>,
                _ => generator::a_star_stream::<DNodeWeightedForward>,
            };
            a_star_fn(maze, sources, destination.unwrap(), context.heuristic, context.jumble_factor, emit)
        }
    }
    add_requested_cycles(maze, sources, destination, context.max_extra_cycles);
    println!("generated {} maze in {:?}", sources.len(), start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{ArgHeuristic, ArgWeightDirection, EffectOptions};
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};

    #[test]
    fn solve_dispatch_works_for_all_procedures() {
        let maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
        let f = NodeFactory::new(3, 3);
        let s = f.at(0, 0).unwrap();
        let d = f.at(2, 2).unwrap();

        for p in [
            ArgProcedure::Bfs,
            ArgProcedure::Dfs,
            ArgProcedure::BeamSearch,
            ArgProcedure::GreedyBestFirst,
            ArgProcedure::AStar,
            ArgProcedure::DeadEndFilling,
        ] {
            let path = solve_maze(&maze, s, d, &p, manhattan_heuristic, &mut None);
            assert_eq!(path.first(), Some(&s));
            assert_eq!(path.last(), Some(&d));

            let mut emitted = 0usize;
            let mut emit = |_| emitted += 1;
            let stream_path = solve_maze_stream(&maze, s, d, &p, manhattan_heuristic, &mut emit);
            assert!(!stream_path.is_empty());
            assert!(emitted > 0 || p == ArgProcedure::DeadEndFilling);
        }
    }

    #[test]
    fn generate_dispatch_works_for_all_procedures() {
        let f = NodeFactory::new(5, 5);
        let source = f.at(2, 2).unwrap();
        let destination = f.at(4, 4).unwrap();

        let make_ctx = |proc, heu| {
            AmazeingContext::create_context(
                (None, None),
                (proc, heu),
                (0, ArgWeightDirection::Forward.direction()),
                (5, 5),
                (1.0, 60.0, false),
                EffectOptions::none(),
            )
        };

        let mut maze = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        generate_maze(
            &mut maze,
            &[source],
            None,
            &make_ctx(ArgProcedure::Bfs, ArgHeuristic::Dijkstra.heuristic()),
            &mut None,
        );
        assert_eq!(maze[source], OPEN);

        let mut maze_dfs = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        generate_maze_stream(
            &mut maze_dfs,
            &[source],
            None,
            &make_ctx(ArgProcedure::Dfs, ArgHeuristic::Dijkstra.heuristic()),
            &mut |_| {},
        );
        assert_eq!(maze_dfs[source], OPEN);

        let mut maze_prim = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        generate_maze_stream(
            &mut maze_prim,
            &[source],
            None,
            &make_ctx(ArgProcedure::Prim, ArgHeuristic::Dijkstra.heuristic()),
            &mut |_| {},
        );
        assert_eq!(maze_prim[source], OPEN);

        let mut maze_beam = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        generate_maze_stream(
            &mut maze_beam,
            &[source],
            Some(destination),
            &make_ctx(ArgProcedure::BeamSearch, manhattan_heuristic),
            &mut |_| {},
        );
        assert_eq!(maze_beam[source], OPEN);

        let mut maze_astar = Maze::new(UnitShape::Square, 5, 5, BLOCK);
        let astar_ctx = AmazeingContext::create_context(
            (None, None),
            (ArgProcedure::AStar, manhattan_heuristic),
            (0, ArgWeightDirection::Backward.direction()),
            (5, 5),
            (1.0, 60.0, false),
            EffectOptions::none(),
        );
        generate_maze(&mut maze_astar, &[source], Some(destination), &astar_ctx, &mut None);
        assert_eq!(maze_astar[source], OPEN);
    }

    #[test]
    fn both_generation_modes_apply_and_persist_sparse_cycles() {
        let factory = NodeFactory::new(3, 3);
        let source = factory.at(2, 1).unwrap();
        let mut context = AmazeingContext::create_context(
            (None, None),
            (ArgProcedure::Bfs, ArgHeuristic::Dijkstra.heuristic()),
            (0, ArgWeightDirection::Forward.direction()),
            (3, 3),
            (1.0, 60.0, false),
            EffectOptions::none(),
        );
        context.max_extra_cycles = 1;
        for streaming in [false, true] {
            let mut maze = Maze::from(
                UnitShape::Square,
                vec![vec![OPEN, BLOCK, OPEN], vec![OPEN, BLOCK, OPEN], vec![OPEN, OPEN, OPEN]],
            );
            if streaming {
                generate_maze_stream(&mut maze, &[source], None, &context, &mut |_| {});
            } else {
                generate_maze(&mut maze, &[source], None, &context, &mut None);
            }
            assert_eq!(maze.data.iter().flatten().filter(|&&cell| cell == OPEN).count(), 8);
            assert_eq!(maze[source], OPEN);

            let path = std::env::temp_dir().join(format!("amazeing-cycles-{}-{streaming}.maze", std::process::id()));
            crate::render::helper::dump_maze_to_file(&path, &maze).unwrap();
            let loaded = crate::render::helper::load_maze_from_file(&path).unwrap();
            assert_eq!(loaded.unit_shape, maze.unit_shape);
            assert_eq!(loaded.data, maze.data);
            std::fs::remove_file(path).unwrap();
        }
    }

    #[test]
    fn every_supported_generator_emits_and_completes_in_both_modes() {
        let factory = NodeFactory::new(5, 5);
        let source = factory.at(2, 2).unwrap();
        let destination = factory.at(3, 3).unwrap();
        for procedure in [
            ArgProcedure::Bfs,
            ArgProcedure::Dfs,
            ArgProcedure::Prim,
            ArgProcedure::Kruskal,
            ArgProcedure::GrowingTree,
            ArgProcedure::HuntAndKill,
            ArgProcedure::BeamSearch,
            ArgProcedure::AStar,
        ] {
            let context = AmazeingContext::create_context(
                (None, None),
                (procedure.clone(), manhattan_heuristic),
                (0, ArgWeightDirection::Forward.direction()),
                (5, 5),
                (1.0, 60.0, false),
                EffectOptions::none(),
            );
            let mut plain = Maze::new(UnitShape::Square, 5, 5, BLOCK);
            generate_maze(&mut plain, &[source], Some(destination), &context, &mut None);
            assert_eq!(plain[source], OPEN, "{procedure}");
            let mut streamed = Maze::new(UnitShape::Square, 5, 5, BLOCK);
            let mut events = 0;
            generate_maze_stream(&mut streamed, &[source], Some(destination), &context, &mut |_| {
                events += 1;
            });
            assert_eq!(streamed[source], OPEN, "{procedure}");
            assert!(events > 0, "{procedure}");
        }
    }

    #[test]
    fn wall_follower_dispatch_solves_a_tree_maze() {
        let mut maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
        let f = NodeFactory::new(3, 3);
        [(1, 0), (1, 1)].iter().for_each(|&(r, c)| maze[f.at(r, c).unwrap()] = BLOCK);
        let (s, d) = (f.at(0, 0).unwrap(), f.at(2, 2).unwrap());
        let path = solve_maze(&maze, s, d, &ArgProcedure::WallFollower, manhattan_heuristic, &mut None);
        assert_eq!((path.first(), path.last()), (Some(&s), Some(&d)));
        let mut emitted = 0usize;
        let streamed =
            solve_maze_stream(&maze, s, d, &ArgProcedure::WallFollower, manhattan_heuristic, &mut |_| emitted += 1);
        assert_eq!(streamed.len(), path.len());
        assert!(emitted > 0);
    }
}
