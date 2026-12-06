use crate::engine::{GeneratorKind, HeatKind, Selection, SolverKind, farthest_from};
#[cfg(test)]
use crate::maze::Trace;
use crate::maze::automaton::{self, Rule};
use crate::maze::node::WeightDirection;
use crate::maze::paths::AllPaths;
use crate::maze::random::Random;
use crate::maze::solver::Hand;
use crate::maze::steps::{Emitter, Run, finished, heads};
#[cfg(test)]
use crate::maze::steps::{streamed, streamed_per_root};
use crate::maze::{
    DNodeWeightedBackward, DNodeWeightedForward, Maze, Node, NodeHeuFn, OPEN, Terrain, extra, fillers, generator,
    paths, solver, walkers,
};

/// How many routes a maze should leave between its start and its goal.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Routes {
    /// Whatever the generator and the loop settings give.
    #[default]
    AsMade,
    /// At least one and at most this many.
    UpTo(u8),
}

/// How to generate a maze.
#[derive(Debug, Clone, Copy)]
pub(crate) struct GenerateOptions {
    pub(crate) generator: GeneratorKind,
    pub(crate) heuristic: NodeHeuFn,
    pub(crate) jumble_factor: u32,
    pub(crate) weight_direction: WeightDirection,
    pub(crate) max_extra_cycles: usize,
    /// Percentage of dead ends to open up afterwards.
    pub(crate) braid: u8,
    /// Percentage of open cells to take back from the ends of dead ends afterwards.
    pub(crate) sparse: u8,
    /// Percentage of open cells given mud or water at the end.
    pub(crate) terrain: u8,
    /// How often growing-tree and growing-forest take the newest candidate, in percent.
    pub(crate) mix: u8,
    /// The same seed, settings and sources give the same maze.
    pub(crate) seed: u32,
    /// Applied once a goal is known.
    pub(crate) routes: Routes,
}

impl GenerateOptions {
    pub(crate) fn can_start(&self, selection: &Selection) -> bool {
        !selection.sources.is_empty() && (!self.generator.needs_destination() || selection.destination.is_some())
    }
}

fn braid_requested(maze: &mut Maze, random: &mut Random, sources: &[Node], destination: Option<Node>, percent: u8) {
    let mut protected = sources.to_vec();
    protected.extend(destination);
    crate::maze::cycles::braid(maze, random, percent, &protected);
}

fn thin_requested(maze: &mut Maze, random: &mut Random, sources: &[Node], destination: Option<Node>, percent: u8) {
    let mut protected = sources.to_vec();
    protected.extend(destination);
    crate::maze::cycles::thin(maze, random, percent, &protected);
}

/// Keeps the terrain's random numbers apart from the generator's.
const TERRAIN_SALT: u32 = 0x7e11_a100;

fn scatter_terrain(maze: &mut Maze, seed: u32, percent: u8) {
    if percent == 0 {
        return;
    }
    let mut random = Random::new(seed ^ TERRAIN_SALT);
    for row in 0..maze.rows() {
        for col in 0..maze.cols() {
            if maze.data[row][col] == OPEN && random.below(100) < usize::from(percent) {
                maze.set_terrain(row, col, if random.coin() { Terrain::Mud } else { Terrain::Water });
            }
        }
    }
}

/// The weight weighted-a-star uses unless another is chosen.
pub(crate) const DEFAULT_WEIGHT: f32 = 2.0;
/// The largest weight offered.
pub(crate) const MAX_WEIGHT: f32 = 10.0;

/// How to solve a maze.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SolveOptions {
    pub(crate) solver: SolverKind,
    pub(crate) heuristic: NodeHeuFn,
    /// How strongly weighted-a-star follows its heuristic; other solvers ignore it.
    pub(crate) weight: f32,
    pub(crate) all_paths: bool,
    pub(crate) max_paths: usize,
    pub(crate) heatmap: Option<HeatKind>,
}

/// Adds up to `limit` loops, saying so when the maze has room for fewer.
fn add_requested_cycles(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    destination: Option<Node>,
    limit: usize,
) -> Option<String> {
    if limit == 0 {
        return None;
    }
    let mut protected = sources.to_vec();
    protected.extend(destination);
    let added = crate::maze::cycles::add_sparse_cycles(maze, random, limit, &protected);
    (added < limit).then(|| format!("Added {added} of {limit} extra loops; the maze has no room for more."))
}

/// Solves, showing each step to `steps`.
async fn solve_with(maze: &Maze, source: Node, destination: Node, options: SolveOptions, steps: &Emitter) -> Vec<Node> {
    let heuristic = options.heuristic;
    let (s, d) = (source, destination);
    match options.solver {
        SolverKind::Bfs => solver::bfs_impl(maze, s, d, steps).await,
        SolverKind::Dfs => solver::dfs_impl(maze, s, d, steps).await,
        SolverKind::DeadEndFilling => solver::dead_end_filling_impl(maze, s, d, steps).await,
        SolverKind::WallFollower => solver::wall_follower_impl(maze, s, d, Hand::Right, steps).await,
        SolverKind::BeamSearch => solver::beam_search_impl(maze, s, d, heuristic, steps).await,
        SolverKind::GreedyBestFirst => solver::greedy_best_first_impl(maze, s, d, heuristic, steps).await,
        SolverKind::AStar => solver::weighted_traverse_impl(maze, s, d, heuristic, 1.0, steps).await,
        SolverKind::BidirectionalBfs => solver::bidirectional_bfs_impl(maze, s, d, steps).await,
        SolverKind::BidirectionalAStar => solver::bidirectional_a_star_impl(maze, s, d, heuristic, steps).await,
        SolverKind::Tremaux => solver::tremaux_impl(maze, s, d, steps).await,
        SolverKind::FloodFill => solver::flood_fill_impl(maze, s, d, steps).await,
        SolverKind::IdaStar => solver::ida_star_impl(maze, s, d, heuristic, steps).await,
        SolverKind::LeftWallFollower => solver::wall_follower_impl(maze, s, d, Hand::Left, steps).await,
        SolverKind::RandomMouse => walkers::random_mouse_impl(maze, s, d, steps).await,
        SolverKind::Pledge => walkers::pledge_impl(maze, s, d, steps).await,
        SolverKind::Chain => walkers::chain_impl(maze, s, d, steps).await,
        SolverKind::CulDeSacFilling => fillers::cul_de_sac_impl(maze, s, d, steps).await,
        SolverKind::BlindAlleyFilling => fillers::blind_alley_impl(maze, s, d, steps).await,
        SolverKind::FloodAllShortest => fillers::flood_impl(maze, s, d, steps).await,
        SolverKind::FringeSearch => fillers::fringe_impl(maze, s, d, heuristic, steps).await,
        SolverKind::Dijkstra => {
            solver::weighted_traverse_impl(maze, s, d, crate::maze::heuristics::dijkstra_heuristic, 1.0, steps).await
        }
        SolverKind::Lee => extra::lee_impl(maze, s, d, steps).await,
        SolverKind::IterativeDeepening => extra::iterative_deepening_impl(maze, s, d, steps).await,
        SolverKind::JumpSearch => extra::jump_search_impl(maze, s, d, heuristic, steps).await,
        SolverKind::Swarm => extra::swarm_impl(maze, s, d, heuristic, steps).await,
        SolverKind::AntColony => extra::ant_colony_impl(maze, s, d, steps).await,
        SolverKind::WeightedAStar => solver::weighted_traverse_impl(maze, s, d, heuristic, options.weight, steps).await,
    }
}

pub(crate) fn solve_maze(maze: &Maze, source: Node, destination: Node, options: &SolveOptions) -> Vec<Node> {
    finished(async |steps| solve_with(maze, source, destination, *options, steps).await)
}

/// A solve of `maze` that goes one step further each time it is asked.
pub(super) fn solve_run(maze: Maze, source: Node, destination: Node, options: SolveOptions) -> Run<Vec<Node>> {
    Run::new(async move |steps| solve_with(&maze, source, destination, options, steps).await)
}

/// Solves in one go, handing each step to `emit`.
#[cfg(test)]
pub(super) fn solve_maze_stream(
    maze: &Maze,
    source: Node,
    destination: Node,
    options: &SolveOptions,
    emit: &mut dyn FnMut(Trace),
) -> Vec<Node> {
    streamed(emit, async |steps| solve_with(maze, source, destination, *options, steps).await)
}

/// Solves in one go, handing `reached` the cell each step reaches.
pub(super) fn solve_maze_heads(
    maze: &Maze,
    source: Node,
    destination: Node,
    options: &SolveOptions,
    reached: &mut dyn FnMut(Node),
) -> Vec<Node> {
    heads(reached, async |steps| solve_with(maze, source, destination, *options, steps).await)
}

/// Every simple route from `source` to `destination`, shortest first.
///
/// When enumeration stops early, the BFS shortest route is still guaranteed to be present.
fn solve_all_paths(maze: &Maze, source: Node, destination: Node, max_paths: usize) -> AllPaths {
    let mut found = paths::all_simple_paths(maze, source, destination, max_paths);
    if found.truncated {
        let shortest = solver::bfs(maze, source, destination, &mut None);
        if found.paths.first().is_none_or(|p| p.len() > shortest.len()) {
            found.paths.insert(0, shortest);
            found.paths.truncate(max_paths);
        }
    }
    found
}

/// Runs [`solve_all_paths`] on a background thread so the UI stays responsive.
///
/// Dropping the receiver discards the result; the search itself is bounded by a work budget.
pub(super) fn spawn_all_paths(
    maze: &Maze,
    source: Node,
    destination: Node,
    max_paths: usize,
) -> std::sync::mpsc::Receiver<AllPaths> {
    let maze = maze.clone();
    let (sender, receiver) = std::sync::mpsc::channel();
    let search = move || {
        let _ = sender.send(solve_all_paths(&maze, source, destination, max_paths));
    };
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(search);
    #[cfg(target_arch = "wasm32")]
    search();
    receiver
}

/// What a generation tells besides the maze itself.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Outcome {
    /// The goal the maze was made for: the one asked for, or one chosen for a limit on routes.
    pub(crate) goal: Option<Node>,
    /// What was asked for and could not be done in full, for the user to read.
    pub(crate) notes: Vec<String>,
}

/// A finished generation.
pub(crate) struct Made {
    pub(crate) maze: Maze,
    pub(crate) outcome: Outcome,
}

/// Generates, showing each step to `steps`, and tells the goal the maze was made for and what
/// could not be done. A generator that needs a destination requires `destination`.
///
/// Without a destination, a limit on routes is kept between the first source and the open cell
/// farthest from it once the maze is carved.
async fn generate_with(
    maze: &mut Maze,
    sources: &[Node],
    destination: Option<Node>,
    options: GenerateOptions,
    steps: &Emitter,
) -> Outcome {
    let (heuristic, jumble) = (options.heuristic, options.jumble_factor);
    let random = &mut Random::new(options.seed);
    match options.generator {
        GeneratorKind::Bfs => generator::bfs_impl(maze, random, sources, steps).await,
        GeneratorKind::Dfs => generator::dfs_impl(maze, random, sources, steps).await,
        GeneratorKind::Prim => generator::prim_impl(maze, random, sources, steps).await,
        GeneratorKind::Kruskal => generator::kruskal_impl(maze, random, sources, steps).await,
        GeneratorKind::GrowingTree => generator::growing_tree_impl(maze, random, sources, options.mix, steps).await,
        GeneratorKind::HuntAndKill => generator::hunt_and_kill_impl(maze, random, sources, steps).await,
        GeneratorKind::RandomWalk => generator::random_walk_impl(maze, random, sources, steps).await,
        GeneratorKind::LoopErasedWalk => generator::loop_erased_walk_impl(maze, random, sources, steps).await,
        GeneratorKind::RecursiveDivision => generator::recursive_division_impl(maze, random, sources, steps).await,
        GeneratorKind::Sidewinder => generator::sidewinder_impl(maze, random, sources, steps).await,
        GeneratorKind::BinaryTree => generator::binary_tree_impl(maze, random, sources, steps).await,
        GeneratorKind::Eller => generator::eller_impl(maze, random, sources, steps).await,
        GeneratorKind::AldousBroder => generator::aldous_broder_impl(maze, random, sources, steps).await,
        GeneratorKind::Wilson => generator::wilson_impl(maze, random, sources, steps).await,
        GeneratorKind::GrowingForest => generator::growing_forest_impl(maze, random, sources, options.mix, steps).await,
        GeneratorKind::Cellular => automaton::cellular_impl(maze, random, sources, Rule::Maze, steps).await,
        GeneratorKind::Mazectric => automaton::cellular_impl(maze, random, sources, Rule::Mazectric, steps).await,
        GeneratorKind::Spiral => generator::spiral_impl(maze, random, sources, steps).await,
        GeneratorKind::Unicursal => generator::unicursal_impl(maze, random, sources, steps).await,
        GeneratorKind::Houston => generator::houston_impl(maze, random, sources, steps).await,
        GeneratorKind::Gradient => generator::gradient_impl(maze, random, sources, options.mix, steps).await,
        GeneratorKind::EdgeKruskal => generator::edge_kruskal_impl(maze, random, sources, steps).await,
        GeneratorKind::Fractal => generator::fractal_impl(maze, random, sources, steps).await,
        GeneratorKind::Bsp => generator::bsp_impl(maze, random, sources, steps).await,
        GeneratorKind::Ant => generator::ant_impl(maze, random, sources, steps).await,
        GeneratorKind::DrunkardsWalk => generator::drunkards_walk_impl(maze, random, sources, steps).await,
        GeneratorKind::BeamSearch => {
            let target = destination.unwrap_or_else(|| *sources.first().expect("at least one source is required"));
            generator::beam_search_impl(maze, random, sources, target, heuristic, jumble, steps).await
        }
        GeneratorKind::AStar => {
            let target = destination.expect("a-star needs a destination");
            match options.weight_direction {
                WeightDirection::Backward => {
                    generator::a_star_impl::<DNodeWeightedBackward>(
                        maze, random, sources, target, heuristic, jumble, steps,
                    )
                    .await
                }
                _ => {
                    generator::a_star_impl::<DNodeWeightedForward>(
                        maze, random, sources, target, heuristic, jumble, steps,
                    )
                    .await
                }
            }
        }
    }
    let destination = destination.or_else(|| match options.routes {
        Routes::AsMade => None,
        Routes::UpTo(_) => sources.first().and_then(|&source| farthest_from(maze, source)),
    });
    let notes = add_requested_cycles(maze, random, sources, destination, options.max_extra_cycles);
    braid_requested(maze, random, sources, destination, options.braid);
    thin_requested(maze, random, sources, destination, options.sparse);
    if let (Some(&source), Some(goal)) = (sources.first(), destination) {
        match options.routes {
            Routes::AsMade => {}
            Routes::UpTo(limit) => crate::maze::cycles::up_to_routes(maze, random, source, goal, limit.into()),
        }
    }
    scatter_terrain(maze, options.seed, options.terrain);
    Outcome {
        goal: destination,
        notes: notes.into_iter().collect(),
    }
}

/// Generates in one go.
pub(crate) fn generate_maze(
    maze: &mut Maze,
    sources: &[Node],
    destination: Option<Node>,
    options: &GenerateOptions,
) -> Outcome {
    finished(async |steps| generate_with(maze, sources, destination, *options, steps).await)
}

/// A generation that goes one step further each time it is asked, then hands back the maze.
pub(super) fn generation_run(
    mut maze: Maze,
    sources: Vec<Node>,
    destination: Option<Node>,
    options: GenerateOptions,
) -> Run<Made> {
    Run::per_root(async move |steps| {
        let outcome = generate_with(&mut maze, &sources, destination, options, steps).await;
        Made { maze, outcome }
    })
}

/// Generates in one go, handing each step to `emit`.
#[cfg(test)]
pub(super) fn generate_maze_stream(
    maze: &mut Maze,
    sources: &[Node],
    destination: Option<Node>,
    options: &GenerateOptions,
    emit: &mut dyn FnMut(Trace),
) -> Outcome {
    streamed_per_root(emit, async |steps| generate_with(maze, sources, destination, *options, steps).await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::heuristics::manhattan_heuristic;
    use crate::maze::steps::Step;
    use crate::maze::{BLOCK, NodeFactory, UnitShape};
    use clap::ValueEnum;

    fn solve_options(solver: SolverKind) -> SolveOptions {
        SolveOptions {
            solver,
            heuristic: manhattan_heuristic,
            weight: DEFAULT_WEIGHT,
            all_paths: false,
            max_paths: 0,
            heatmap: None,
        }
    }

    fn generate_options(generator: GeneratorKind) -> GenerateOptions {
        GenerateOptions {
            generator,
            heuristic: manhattan_heuristic,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 0,
            braid: 0,
            sparse: 0,
            terrain: 0,
            mix: 50,
            seed: 1,
            routes: Default::default(),
        }
    }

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
            let fills = matches!(
                solver,
                SolverKind::DeadEndFilling | SolverKind::CulDeSacFilling | SolverKind::BlindAlleyFilling
            );
            assert!(emitted > 0 || fills, "{solver}");
        }
    }

    /// A maze for each shape, with loops, some cells open in clusters and ends far apart.
    fn looped(shape: UnitShape, seed: u32, size: usize) -> (Maze, Node, Node) {
        let factory = NodeFactory::new(size, size);
        let source = factory.at(size / 2, size / 2).unwrap();
        let mut maze = Maze::new(shape, size, size, BLOCK);
        let options = GenerateOptions {
            seed,
            braid: 60,
            max_extra_cycles: 4,
            ..generate_options(GeneratorKind::Dfs)
        };
        generate_maze(&mut maze, &[source], None, &options);
        let destination = (0..size * size)
            .rev()
            .filter_map(|i| factory.at(i / size, i % size))
            .find(|&node| maze[node] == OPEN)
            .unwrap();
        (maze, source, destination)
    }

    fn assert_route(maze: &Maze, path: &[Node], source: Node, destination: Node, case: &str) {
        assert_eq!((path.first(), path.last()), (Some(&source), Some(&destination)), "{case}");
        for step in path.windows(2) {
            assert!(step[0].neighbours_open_iter(maze, &maze.unit_shape).any(|n| n == step[1]), "{case}");
        }
        let distinct: std::collections::HashSet<_> = path.iter().collect();
        assert_eq!(distinct.len(), path.len(), "{case}: a cell is repeated");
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
    fn fringe_search_is_as_cheap_as_dijkstra_over_terrain() {
        use crate::maze::Terrain;
        use crate::maze::heuristics::{dijkstra_heuristic, hex_heuristic};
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
                let mut heuristics: Vec<NodeHeuFn> = vec![dijkstra_heuristic];
                match shape {
                    UnitShape::Square | UnitShape::Octagon => heuristics.push(manhattan_heuristic),
                    UnitShape::Hexagon => heuristics.push(hex_heuristic),
                    _ => {}
                }
                let best = cost(&maze, &solver::a_star(&maze, source, destination, dijkstra_heuristic, &mut None));
                for heu in heuristics {
                    let path = fillers::fringe_search(&maze, source, destination, heu, &mut None);
                    assert_route(&maze, &path, source, destination, &format!("{shape} {seed}"));
                    assert_eq!(cost(&maze, &path), best, "{shape} {seed}");
                    let path = crate::maze::extra::jump_search(&maze, source, destination, heu, &mut None);
                    assert_route(&maze, &path, source, destination, &format!("jump {shape} {seed}"));
                    assert_eq!(cost(&maze, &path), best, "jump {shape} {seed}");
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
    fn the_penrose_grid_draws_and_braids() {
        let blank = crate::engine::blank_maze(UnitShape::Penrose, 21, 21, 1.0);
        let cells = blank.data.iter().flatten().filter(|&&c| c == BLOCK).count();
        let drawn = |maze: &Maze| {
            let svg = crate::svg::to_svg(maze, &Default::default(), 1.0, false, &[], &vec![]);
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
                heuristic: crate::maze::heuristics::dijkstra_heuristic,
                jumble_factor: 0,
                weight_direction: WeightDirection::Forward,
                max_extra_cycles: 0,
                braid: 0,
                sparse: 0,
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
                    heuristic: crate::maze::heuristics::dijkstra_heuristic,
                    weight: DEFAULT_WEIGHT,
                    all_paths: false,
                    max_paths: 10,
                    heatmap: None,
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
}
