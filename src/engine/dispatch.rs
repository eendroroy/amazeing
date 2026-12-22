use crate::engine::catalog::{Carving, Search};
use crate::engine::symmetry::{self, Fold, Symmetry, SymmetryRefusal};
use crate::engine::{GeneratorKind, HeatKind, Selection, SolverKind, farthest_from};
use crate::maze::cycles::RouteGuard;
use crate::maze::estimates::Landmarks;
use crate::maze::heuristics::Heuristic;
use crate::maze::node::WeightDirection;
use crate::maze::paths::AllPaths;
use crate::maze::random::Random;
use crate::maze::steps::{Algorithm, Emitter, Run};
use crate::maze::{Maze, Node, OPEN, Terrain, paths, solver};
use crate::maze::{Phase, Rank};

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
    pub(crate) heuristic: Heuristic,
    pub(crate) jumble_factor: u32,
    pub(crate) weight_direction: WeightDirection,
    pub(crate) max_extra_cycles: usize,
    /// Percentage of dead ends to open up afterwards.
    pub(crate) braid: u8,
    /// Percentage of open cells to take back from the ends of dead ends afterwards.
    pub(crate) sparse: u8,
    /// Percentage of straight passages a tunnel is laid under, on a flat square or hexagon grid.
    pub(crate) weave: u8,
    /// Stairs between each floor and the next, on a maze of floors; at least one is laid.
    pub(crate) stairs: u8,
    /// Percentage of open cells given mud or water at the end.
    pub(crate) terrain: u8,
    /// How often growing-tree and growing-forest take the newest candidate, in percent.
    pub(crate) mix: u8,
    /// The same seed, settings and sources give the same maze.
    pub(crate) seed: u32,
    /// Applied once a goal is known.
    pub(crate) routes: Routes,
    /// How the two halves match, on a flat square grid.
    pub(crate) symmetry: Symmetry,
}

impl GenerateOptions {
    /// The default generator, plain: no loops, braids, tunnels or terrain, one stair, seed 1.
    pub(super) const PLAIN: Self = Self {
        generator: GeneratorKind::Dfs,
        heuristic: Heuristic::Manhattan,
        jumble_factor: 0,
        weight_direction: WeightDirection::Forward,
        max_extra_cycles: 0,
        braid: 0,
        sparse: 0,
        weave: 0,
        stairs: 1,
        terrain: 0,
        mix: 50,
        seed: 1,
        routes: Routes::AsMade,
        symmetry: Symmetry::None,
    };
}

impl Default for GenerateOptions {
    fn default() -> Self {
        Self::PLAIN
    }
}

impl GenerateOptions {
    pub(crate) fn can_start(&self, selection: &Selection) -> bool {
        !selection.sources.is_empty() && (!self.generator.needs_destination() || selection.destination.is_some())
    }

    /// Why a maze on `maze` with these ends cannot be symmetric as asked, if it cannot.
    pub(crate) fn symmetry_refusal(
        &self,
        maze: &Maze,
        sources: &[Node],
        destination: Option<Node>,
    ) -> Option<SymmetryRefusal> {
        (self.symmetry != Symmetry::None)
            .then(|| Fold::of(maze, self, sources, destination).err())
            .flatten()
    }
}

/// Braids about `percent` of the dead ends, saying so when the routes kept fewer from it.
fn braid_requested(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    destination: Option<Node>,
    percent: u8,
    guard: Option<&mut RouteGuard>,
) -> Option<String> {
    let mut protected = sources.to_vec();
    protected.extend(destination);
    let guarded = guard.is_some();
    let (wanted, removed) = crate::maze::cycles::braid(maze, random, percent, &protected, guard);
    braid_note(removed, wanted, guarded)
}

/// What to say when the routes kept braiding from some dead ends.
pub(super) fn braid_note(removed: usize, wanted: usize, guarded: bool) -> Option<String> {
    (guarded && removed < wanted).then(|| {
        format!("Braided {removed} of the {wanted} dead ends asked for; the rest would add routes between the ends.")
    })
}

fn thin_requested(maze: &mut Maze, random: &mut Random, sources: &[Node], destination: Option<Node>, percent: u8) {
    let mut protected = sources.to_vec();
    protected.extend(destination);
    crate::maze::cycles::thin(maze, random, percent, &protected);
}

/// Keeps the terrain's random numbers apart from the generator's.
const TERRAIN_SALT: u32 = 0x7e11_a100;

pub(super) fn scatter_terrain(maze: &mut Maze, seed: u32, percent: u8) {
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
    pub(crate) heuristic: Heuristic,
    /// How strongly weighted-a-star follows its heuristic; other solvers ignore it.
    pub(crate) weight: f32,
    pub(crate) all_paths: bool,
    pub(crate) max_paths: usize,
    pub(crate) heatmap: Option<HeatKind>,
    /// Whether a watched solve first shows how `landmarks` got ready.
    pub(crate) show_landmarks: bool,
}

impl SolveOptions {
    /// The default solver, one route, no heatmap.
    pub(crate) const PLAIN: Self = Self {
        solver: SolverKind::Dfs,
        heuristic: Heuristic::Manhattan,
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
        show_landmarks: false,
    };
}

impl Default for SolveOptions {
    fn default() -> Self {
        Self::PLAIN
    }
}

/// Adds up to `limit` loops, saying so when the maze has room for fewer.
fn add_requested_cycles(
    maze: &mut Maze,
    random: &mut Random,
    sources: &[Node],
    destination: Option<Node>,
    limit: usize,
    guard: Option<&mut RouteGuard>,
) -> Option<String> {
    if limit == 0 {
        return None;
    }
    let mut protected = sources.to_vec();
    protected.extend(destination);
    let guarded = guard.is_some();
    let added = crate::maze::cycles::add_sparse_cycles(maze, random, limit, &protected, guard);
    loops_note(added, limit, guarded)
}

/// What to say when fewer loops were added than asked for.
pub(super) fn loops_note(added: usize, limit: usize, guarded: bool) -> Option<String> {
    let why = if guarded {
        "more would add routes between the ends"
    } else {
        "the maze has no room for more"
    };
    (added < limit).then(|| format!("Added {added} of {limit} extra loops; {why}."))
}

/// What to say when the routes are too many to add loops beside them.
pub(super) const TOO_MANY_ROUTES: &str = "Too many routes to keep loops off them; no loops or braiding added.";

/// The most bands one landmark's measuring is shown in, so a big maze's preparation stays short.
const LANDMARK_BANDS: usize = 30;

/// Shows how the estimate's landmarks were made: each picked in turn, then measuring the maze outwards in bands.
async fn show_landmarks(maze: &Maze, landmarks: &Landmarks, steps: &Emitter) {
    let (cols, factory) = (maze.cols(), maze.factory());
    let node = |cell: usize| factory.at(cell / cols, cell % cols).map(|node| maze.own(node));
    let of = landmarks.count() as u8;
    for k in 0..landmarks.count() {
        let Some(head) = node(landmarks.cell_of(k)) else { continue };
        let waves = landmarks.waves(k, LANDMARK_BANDS);
        let phase = Phase::Landmarks {
            picked: k as u8 + 1,
            of,
            bands: waves.len() as u8,
        };
        steps.emit_aside(head, vec![], phase).await;
        for (band, wave) in waves.iter().enumerate() {
            let shown = wave
                .iter()
                .filter_map(|&cell| node(cell))
                .map(|node| (node, band as Rank))
                .collect();
            steps.emit_aside(head, shown, phase).await;
        }
    }
}

/// Solves, showing each step to `steps`, after how the estimate was made when `preamble` asks for it.
async fn solve_with(
    maze: &Maze,
    source: Node,
    destination: Node,
    options: SolveOptions,
    steps: &Emitter,
    preamble: bool,
) -> Vec<Node> {
    // Ends made by another factory would not step across the maze's joined edges.
    let (source, destination) = (maze.own(source), maze.own(destination));
    let heuristic = &options.heuristic.estimate(maze);
    if preamble
        && options.show_landmarks
        && steps.wants_more()
        && options.solver.row().heuristic
        && let Some(landmarks) = heuristic.landmarks()
    {
        show_landmarks(maze, landmarks, steps).await;
    }
    let search = Search {
        maze,
        source,
        destination,
        options,
        heuristic,
        steps,
    };
    (options.solver.row().run)(search).await
}

/// A solve of `maze`, ready to run plain, traced or streamed.
pub(super) fn solving<'a>(
    maze: &'a Maze,
    source: Node,
    destination: Node,
    options: &SolveOptions,
) -> Algorithm<impl AsyncFnOnce(&Emitter) -> Vec<Node> + 'a> {
    let options = *options;
    Algorithm::one(async move |steps: &Emitter| solve_with(maze, source, destination, options, steps, false).await)
}

/// Solves in one go.
pub(crate) fn solve_maze(maze: &Maze, source: Node, destination: Node, options: &SolveOptions) -> Vec<Node> {
    solving(maze, source, destination, options).run()
}

/// A solve of `maze` that goes one step further each time it is asked, first showing how `landmarks` got ready.
pub(super) fn solve_run(maze: Maze, source: Node, destination: Node, options: SolveOptions) -> Run<Vec<Node>> {
    Run::new(async move |steps| solve_with(&maze, source, destination, options, steps, true).await)
}

/// Every simple route from `source` to `destination`, shortest first.
///
/// When enumeration stops early, the BFS shortest route is still guaranteed to be present.
fn solve_all_paths(maze: &Maze, source: Node, destination: Node, max_paths: usize) -> AllPaths {
    let mut found = paths::all_simple_paths(maze, source, destination, max_paths);
    if found.truncated {
        let shortest = solver::bfs(maze, source, destination).run();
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
    let sources: Vec<Node> = sources.iter().map(|&node| maze.own(node)).collect();
    let sources = &sources[..];
    let destination = destination.map(|node| maze.own(node));
    if options.symmetry != Symmetry::None
        && let Ok(fold) = Fold::of(maze, &options, sources, destination)
    {
        return symmetry::generate(maze, &fold, sources, destination, options, steps).await;
    }
    let random = &mut Random::new(options.seed);
    // On the plane, so that a wrapped grid's seeds keep their mazes.
    let heuristic = &options.heuristic.on_plane(maze);
    // Each floor grows from a source of its own: the one asked for, or the place under the first.
    let mut roots = sources.to_vec();
    if let Some(&first) = sources.first() {
        for floor in 0..maze.floors() {
            if !roots.iter().any(|&root| maze.floor_of(root) == floor)
                && let Some(root) = crate::maze::floors::same_place(maze, first, floor)
            {
                roots.push(root);
            }
        }
    }
    let carving = Carving {
        heuristic,
        maze: &mut *maze,
        random: &mut *random,
        sources: &roots,
        destination,
        options,
        steps,
    };
    (options.generator.row().run)(carving).await;
    // Tunnels before loops and braiding, which then see them; no draws without, so seeds hold.
    if options.weave > 0 {
        let ends: Vec<Node> = sources.iter().copied().chain(destination).collect();
        crate::maze::weave::weave(maze, random, options.weave, &ends);
    }
    if maze.floors() > 1 {
        let ends: Vec<Node> = sources.iter().copied().chain(destination).collect();
        crate::maze::floors::lay_stairs(maze, random, usize::from(options.stairs.max(1)), &ends);
    }
    let destination = destination.or_else(|| match options.routes {
        Routes::AsMade => None,
        Routes::UpTo(_) => sources.first().and_then(|&source| farthest_from(maze, source)),
    });
    let ends = sources.first().copied().zip(destination);
    let mut notes = vec![];
    if let (Routes::UpTo(limit), Some((source, goal))) = (options.routes, ends) {
        // The routes first; then loops and braiding only where they add no route.
        let limit = usize::from(limit);
        thin_requested(maze, random, sources, destination, options.sparse);
        crate::maze::cycles::up_to_routes(maze, random, source, goal, limit);
        let looped = options.max_extra_cycles > 0 || options.braid > 0;
        if looped {
            if let Some(mut guard) = RouteGuard::new(maze, source, goal, limit + 1) {
                let limit = options.max_extra_cycles;
                notes.extend(add_requested_cycles(maze, random, sources, destination, limit, Some(&mut guard)));
                notes.extend(braid_requested(maze, random, sources, destination, options.braid, Some(&mut guard)));
            } else {
                notes.push(TOO_MANY_ROUTES.to_owned());
            }
        }
    } else {
        notes.extend(add_requested_cycles(maze, random, sources, destination, options.max_extra_cycles, None));
        braid_requested(maze, random, sources, destination, options.braid, None);
        thin_requested(maze, random, sources, destination, options.sparse);
    }
    scatter_terrain(maze, options.seed, options.terrain);
    Outcome { goal: destination, notes }
}

/// Generates in one go.
pub(crate) fn generate_maze(
    maze: &mut Maze,
    sources: &[Node],
    destination: Option<Node>,
    options: &GenerateOptions,
) -> Outcome {
    generating(maze, sources, destination, options).run()
}

/// A generation of `maze`, ready to run plain, traced or streamed.
pub(super) fn generating<'a>(
    maze: &'a mut Maze,
    sources: &'a [Node],
    destination: Option<Node>,
    options: &GenerateOptions,
) -> Algorithm<impl AsyncFnOnce(&Emitter) -> Outcome + 'a> {
    let options = *options;
    Algorithm::per_root(async move |steps: &Emitter| generate_with(maze, sources, destination, options, steps).await)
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

#[cfg(test)]
#[path = "tests/mod.rs"]
mod tests;
