//! One row for each generator and solver: where the app lists it, what it says about it, what
//! it needs, and how to run it.
//!
//! A new algorithm is a variant of [`GeneratorKind`] or [`SolverKind`], which carries its name
//! and alias, and a row here in the same place. Docs and README are checked against the rows.

use crate::engine::dispatch::{GenerateOptions, SolveOptions};
use crate::engine::{GeneratorKind, SolverKind};
use crate::maze::automaton::{self, Rule};
use crate::maze::generator::Labyrinth;
use crate::maze::heuristics::{Estimate, dijkstra_heuristic};
use crate::maze::node::WeightDirection;
use crate::maze::random::Random;
use crate::maze::solver::Hand;
use crate::maze::steps::Emitter;
use crate::maze::{DNodeWeightedBackward, DNodeWeightedForward, Maze, Node, fillers, generator, solver, walkers};
use std::future::Future;
use std::pin::Pin;

/// An algorithm under way.
/// Dijkstra's search is a-star with no estimate.
static NO_ESTIMATE: Estimate = Estimate::plain(dijkstra_heuristic);

pub(super) type Running<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;

/// What a generator works with.
pub(super) struct Carving<'a> {
    pub(super) maze: &'a mut Maze,
    /// Shared with what follows the generator, such as loops and braiding.
    pub(super) random: &'a mut Random,
    pub(super) sources: &'a [Node],
    pub(super) destination: Option<Node>,
    pub(super) options: GenerateOptions,
    /// The options' heuristic, made ready for this grid.
    pub(super) heuristic: &'a Estimate,
    pub(super) steps: &'a Emitter,
}

/// What a solver works with.
pub(super) struct Search<'a> {
    pub(super) maze: &'a Maze,
    pub(super) source: Node,
    pub(super) destination: Node,
    pub(super) options: SolveOptions,
    /// The options' heuristic, made ready for this maze.
    pub(super) heuristic: &'a Estimate,
    pub(super) steps: &'a Emitter,
}

pub(super) type Generate = for<'a> fn(Carving<'a>) -> Running<'a, ()>;
pub(super) type Solve = for<'a> fn(Search<'a>) -> Running<'a, Vec<Node>>;

/// Where a generator is listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum GeneratorGroup {
    Carving,
    Guided,
    Walks,
    Rooms,
    Cellular,
    Labyrinths,
}

impl GeneratorGroup {
    pub(super) const ALL: [Self; 6] =
        [Self::Carving, Self::Guided, Self::Walks, Self::Rooms, Self::Cellular, Self::Labyrinths];

    pub(crate) fn heading(self) -> &'static str {
        match self {
            Self::Carving => "Carving",
            Self::Guided => "Guided",
            Self::Walks => "Walks",
            Self::Rooms => "Rooms: square",
            Self::Cellular => "Cellular: square",
            Self::Labyrinths => "Labyrinths",
        }
    }
}

/// Where a solver is listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SolverGroup {
    Shortest,
    AnyRoute,
    Walkers,
    Filling,
}

impl SolverGroup {
    pub(super) const ALL: [Self; 4] = [Self::Shortest, Self::AnyRoute, Self::Walkers, Self::Filling];

    pub(crate) fn heading(self) -> &'static str {
        match self {
            Self::Shortest => "Shortest or cheapest",
            Self::AnyRoute => "Any route",
            Self::Walkers => "Walkers",
            Self::Filling => "Filling",
        }
    }
}

/// The grids a generator works on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Limits {
    /// Every shape, mask and number of sources.
    Any,
    /// Square grids.
    SquareGrid,
    /// Rooms on every other row and column of a whole square grid, from one source.
    Rooms,
    /// As [`Limits::Rooms`], on at least 4 rows and 4 columns.
    RoomsFourByFour,
    /// Whole grids of the shapes and sizes the labyrinth names, from one source.
    Labyrinth(Labyrinth),
}

/// A generator's setting of how often it takes one choice over another, as a percentage.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mix {
    pub(crate) label: &'static str,
    pub(crate) hint: Option<&'static str>,
}

#[derive(Clone, Copy)]
pub(crate) struct GeneratorRow {
    pub(crate) kind: GeneratorKind,
    pub(crate) group: GeneratorGroup,
    /// Its place in the group's list.
    pub(super) place: u8,
    /// What its mazes are like, as the docs' table says.
    pub(crate) about: &'static str,
    pub(super) limits: Limits,
    /// Cannot start until a goal is chosen.
    pub(crate) needs_goal: bool,
    /// Uses the heuristic and the jumble setting.
    pub(crate) heuristic: bool,
    /// Uses the weighting direction.
    pub(crate) direction: bool,
    pub(crate) mix: Option<Mix>,
    /// Its mazes may hold loops or open areas, so not every solver gets through them.
    pub(super) loops: bool,
    pub(super) run: Generate,
}

const fn generator_row(
    kind: GeneratorKind,
    group: GeneratorGroup,
    place: u8,
    about: &'static str,
    run: Generate,
) -> GeneratorRow {
    GeneratorRow {
        kind,
        group,
        place,
        about,
        limits: Limits::Any,
        needs_goal: false,
        heuristic: false,
        direction: false,
        mix: None,
        loops: false,
        run,
    }
}

impl GeneratorRow {
    const fn limits(self, limits: Limits) -> Self {
        Self { limits, ..self }
    }

    const fn heuristic(self) -> Self {
        Self { heuristic: true, ..self }
    }

    const fn loops(self) -> Self {
        Self { loops: true, ..self }
    }

    const fn mix(self, label: &'static str, hint: Option<&'static str>) -> Self {
        Self {
            mix: Some(Mix { label, hint }),
            ..self
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SolverRow {
    pub(crate) kind: SolverKind,
    pub(crate) group: SolverGroup,
    /// Its place in the group's list.
    pub(super) place: u8,
    /// What it finds, as the docs' table says.
    pub(crate) about: &'static str,
    /// Uses the chosen heuristic.
    pub(crate) heuristic: bool,
    /// Uses the weight setting.
    pub(crate) weight: bool,
    /// How it moves through the maze. Read by the engine tests, which skip or weaken checks by it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) walk: Walk,
    /// Its route is always one of the shortest in steps, on ground of one cost and with a safe heuristic.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) shortest: bool,
    pub(super) run: Solve,
}

/// How a solver moves, which says where it may fail to arrive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Walk {
    /// Searches the maze, and arrives whenever there is a way.
    Search,
    /// Wanders, and may give up or circle where there is a way.
    Wander,
    /// Keeps a hand on the wall, so loops and open areas can keep it from the goal.
    FollowWall,
    /// Fills dead ends, so an open grid gives it nothing to show.
    Fill,
}

const fn solver_row(kind: SolverKind, group: SolverGroup, place: u8, about: &'static str, run: Solve) -> SolverRow {
    SolverRow {
        kind,
        group,
        place,
        about,
        heuristic: false,
        weight: false,
        walk: Walk::Search,
        shortest: false,
        run,
    }
}

impl SolverRow {
    const fn heuristic(self) -> Self {
        Self { heuristic: true, ..self }
    }

    const fn walk(self, walk: Walk) -> Self {
        Self { walk, ..self }
    }

    const fn shortest(self) -> Self {
        Self { shortest: true, ..self }
    }
}

/// Every generator, in the order of [`GeneratorKind`].
pub(crate) const GENERATORS: &[GeneratorRow] = {
    use GeneratorGroup::*;
    use GeneratorKind as K;
    &[
        generator_row(K::Bfs, Carving, 1, "Random growth from a bag of cells", |c| {
            Box::pin(generator::bfs_impl(c.maze, c.random, c.sources, c.steps))
        }),
        generator_row(K::Dfs, Carving, 0, "Long corridors", |c| {
            Box::pin(generator::dfs_impl(c.maze, c.random, c.sources, c.steps))
        }),
        generator_row(K::Prim, Carving, 2, "Short, bushy branches", |c| {
            Box::pin(generator::prim_impl(c.maze, c.random, c.sources, c.steps))
        }),
        generator_row(K::Kruskal, Carving, 3, "Joins scattered pieces", |c| {
            Box::pin(generator::kruskal_impl(c.maze, c.random, c.sources, c.steps))
        }),
        generator_row(K::GrowingTree, Carving, 4, "Between `dfs` and `prim`", |c| {
            Box::pin(generator::growing_tree_impl(c.maze, c.random, c.sources, c.options.mix, c.steps))
        })
        .mix("Newest", None),
        generator_row(K::HuntAndKill, Carving, 6, "Random walks, restarted by scanning", |c| {
            Box::pin(generator::hunt_and_kill_impl(c.maze, c.random, c.sources, c.steps))
        }),
        generator_row(K::BeamSearch, Guided, 0, "Growth pulled towards a destination", |c| {
            let target = c
                .destination
                .unwrap_or_else(|| *c.sources.first().expect("at least one source is required"));
            let (heuristic, jumble) = (c.heuristic, c.options.jumble_factor);
            Box::pin(generator::beam_search_impl(c.maze, c.random, c.sources, target, heuristic, jumble, c.steps))
        })
        .heuristic(),
        GeneratorRow {
            needs_goal: true,
            direction: true,
            ..generator_row(K::AStar, Guided, 1, "Growth guided by cost and heuristic", |c| {
                let target = c.destination.expect("a-star needs a destination");
                let (heuristic, jumble) = (c.heuristic, c.options.jumble_factor);
                match c.options.weight_direction {
                    WeightDirection::Backward => Box::pin(generator::a_star_impl::<DNodeWeightedBackward>(
                        c.maze, c.random, c.sources, target, heuristic, jumble, c.steps,
                    )),
                    _ => Box::pin(generator::a_star_impl::<DNodeWeightedForward>(
                        c.maze, c.random, c.sources, target, heuristic, jumble, c.steps,
                    )),
                }
            })
            .heuristic()
        },
        generator_row(K::RandomWalk, Walks, 0, "A wanderer that restarts from its own trail", |c| {
            Box::pin(generator::random_walk_impl(c.maze, c.random, c.sources, c.steps))
        }),
        generator_row(K::LoopErasedWalk, Walks, 1, "Walks that drop their own loops", |c| {
            Box::pin(generator::loop_erased_walk_impl(c.maze, c.random, c.sources, c.steps))
        }),
        generator_row(K::RecursiveDivision, Rooms, 0, "Straight walls and rooms", |c| {
            Box::pin(generator::recursive_division_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::Sidewinder, Rooms, 1, "Runs joined upwards", |c| {
            Box::pin(generator::sidewinder_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::BinaryTree, Rooms, 2, "Each room leads up or left", |c| {
            Box::pin(generator::binary_tree_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::Eller, Rooms, 3, "Row by row, with sets", |c| {
            Box::pin(generator::eller_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::AldousBroder, Rooms, 4, "Unbiased, by a random walk", |c| {
            Box::pin(generator::aldous_broder_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::Wilson, Rooms, 5, "Unbiased, by loop-erased walks", |c| {
            Box::pin(generator::wilson_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::GrowingForest, Carving, 5, "Many trees that merge", |c| {
            Box::pin(generator::growing_forest_impl(c.maze, c.random, c.sources, c.options.mix, c.steps))
        })
        .mix("Newest", None),
        generator_row(K::Cellular, Cellular, 0, "Automaton, with loops", |c| {
            Box::pin(automaton::cellular_impl(c.maze, c.random, c.sources, Rule::Maze, c.steps))
        })
        .limits(Limits::SquareGrid)
        .loops(),
        generator_row(K::Mazectric, Cellular, 1, "Automaton, longer corridors", |c| {
            Box::pin(automaton::cellular_impl(c.maze, c.random, c.sources, Rule::Mazectric, c.steps))
        })
        .limits(Limits::SquareGrid)
        .loops(),
        generator_row(K::Spiral, Rooms, 11, "One winding corridor", |c| {
            Box::pin(generator::spiral_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::Unicursal, Rooms, 12, "One path with no junctions", |c| {
            Box::pin(generator::unicursal_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::RoomsFourByFour),
        generator_row(K::Houston, Rooms, 6, "Unbiased, quicker than `aldous-broder`", |c| {
            Box::pin(generator::houston_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::Gradient, Rooms, 7, "Corridors leaning to one corner", |c| {
            Box::pin(generator::gradient_impl(c.maze, c.random, c.sources, c.options.mix, c.steps))
        })
        .limits(Limits::Rooms)
        .mix("Lean", Some("How often a step goes south or east when it can")),
        generator_row(K::EdgeKruskal, Rooms, 8, "Kruskal's method on the rooms", |c| {
            Box::pin(generator::edge_kruskal_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::Fractal, Rooms, 9, "Mazes made of smaller mazes", |c| {
            Box::pin(generator::fractal_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
        generator_row(K::Bsp, Rooms, 10, "Open chambers joined by passages", |c| {
            Box::pin(generator::bsp_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms)
        .loops(),
        generator_row(K::Ant, Carving, 7, "Several corridors growing at once", |c| {
            Box::pin(generator::ant_impl(c.maze, c.random, c.sources, c.steps))
        }),
        generator_row(K::DrunkardsWalk, Walks, 2, "A cave dug by a wanderer", |c| {
            Box::pin(generator::drunkards_walk_impl(c.maze, c.random, c.sources, c.steps))
        })
        .loops(),
        generator_row(K::Classical, Labyrinths, 0, "The Cretan labyrinth, one path to the centre", |c| {
            Box::pin(generator::classical_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Labyrinth(Labyrinth::Classical)),
        generator_row(K::Chartres, Labyrinths, 1, "Four quarters, in the manner of Chartres", |c| {
            Box::pin(generator::chartres_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Labyrinth(Labyrinth::Chartres)),
        generator_row(K::Roman, Labyrinths, 2, "A mosaic labyrinth, a quarter at a time", |c| {
            Box::pin(generator::roman_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::RoomsFourByFour),
        generator_row(K::OriginShift, Rooms, 13, "A `binary-tree` maze, shifted until it is mixed", |c| {
            Box::pin(generator::origin_shift_impl(c.maze, c.random, c.sources, c.steps))
        })
        .limits(Limits::Rooms),
    ]
};

/// Every solver, in the order of [`SolverKind`].
pub(crate) const SOLVERS: &[SolverRow] = {
    use SolverGroup::*;
    use SolverKind as K;
    const SAFE: &str = "Cheapest, with a safe heuristic";
    const SHORTEST: &str = "Shortest in steps";
    &[
        solver_row(K::Bfs, Shortest, 0, SHORTEST, |s| {
            Box::pin(solver::bfs_impl(s.maze, s.source, s.destination, s.steps))
        })
        .shortest(),
        solver_row(K::Dfs, AnyRoute, 0, "A path", |s| {
            Box::pin(solver::dfs_impl(s.maze, s.source, s.destination, s.steps))
        }),
        solver_row(K::GreedyBestFirst, AnyRoute, 1, "A path", |s| {
            Box::pin(solver::greedy_best_first_impl(s.maze, s.source, s.destination, s.heuristic, s.steps))
        })
        .heuristic(),
        solver_row(K::BeamSearch, AnyRoute, 2, "A path; may miss one", |s| {
            Box::pin(solver::beam_search_impl(s.maze, s.source, s.destination, s.heuristic, s.steps))
        })
        .heuristic(),
        solver_row(K::AStar, Shortest, 5, SAFE, |s| {
            let heuristic = s.heuristic;
            Box::pin(solver::weighted_traverse_impl(s.maze, s.source, s.destination, heuristic, 1.0, s.steps))
        })
        .heuristic()
        .shortest(),
        solver_row(K::DeadEndFilling, Filling, 0, SHORTEST, |s| {
            Box::pin(solver::dead_end_filling_impl(s.maze, s.source, s.destination, s.steps))
        })
        .walk(Walk::Fill),
        solver_row(K::WallFollower, Walkers, 0, "A path; may miss one when there are loops", |s| {
            Box::pin(solver::wall_follower_impl(s.maze, s.source, s.destination, Hand::Right, s.steps))
        })
        .walk(Walk::FollowWall),
        solver_row(K::BidirectionalBfs, Shortest, 1, SHORTEST, |s| {
            Box::pin(solver::bidirectional_bfs_impl(s.maze, s.source, s.destination, s.steps))
        })
        .shortest(),
        SolverRow {
            weight: true,
            ..solver_row(
                K::WeightedAStar,
                AnyRoute,
                3,
                "Within the weight of the cheapest, with a safe heuristic",
                |s| {
                    let (heuristic, weight) = (s.heuristic, s.options.weight);
                    Box::pin(solver::weighted_traverse_impl(
                        s.maze,
                        s.source,
                        s.destination,
                        heuristic,
                        weight,
                        s.steps,
                    ))
                },
            )
            .heuristic()
        },
        solver_row(K::BidirectionalAStar, Shortest, 6, SAFE, |s| {
            Box::pin(solver::bidirectional_a_star_impl(s.maze, s.source, s.destination, s.heuristic, s.steps))
        })
        .heuristic(),
        solver_row(K::Tremaux, Walkers, 2, "A path", |s| {
            Box::pin(solver::tremaux_impl(s.maze, s.source, s.destination, s.steps))
        }),
        solver_row(K::FloodFill, Walkers, 3, "A path", |s| {
            Box::pin(solver::flood_fill_impl(s.maze, s.source, s.destination, s.steps))
        }),
        solver_row(K::IdaStar, Shortest, 8, "Cheapest, with a safe heuristic, or gives up", |s| {
            Box::pin(solver::ida_star_impl(s.maze, s.source, s.destination, s.heuristic, s.steps))
        })
        .heuristic(),
        solver_row(K::LeftWallFollower, Walkers, 1, "A path; may miss one when there are loops", |s| {
            Box::pin(solver::wall_follower_impl(s.maze, s.source, s.destination, Hand::Left, s.steps))
        })
        .walk(Walk::FollowWall),
        solver_row(K::RandomMouse, Walkers, 6, "A path, or gives up", |s| {
            Box::pin(walkers::random_mouse_impl(s.maze, s.source, s.destination, s.steps))
        })
        .walk(Walk::Wander),
        solver_row(K::Pledge, Walkers, 4, "A path; may miss one", |s| {
            Box::pin(walkers::pledge_impl(s.maze, s.source, s.destination, s.steps))
        })
        .walk(Walk::Wander),
        solver_row(K::Chain, Walkers, 5, "A path", |s| {
            Box::pin(walkers::chain_impl(s.maze, s.source, s.destination, s.steps))
        }),
        solver_row(K::CulDeSacFilling, Filling, 1, SHORTEST, |s| {
            Box::pin(fillers::cul_de_sac_impl(s.maze, s.source, s.destination, s.steps))
        })
        .walk(Walk::Fill)
        .shortest(),
        solver_row(K::BlindAlleyFilling, Filling, 2, SHORTEST, |s| {
            Box::pin(fillers::blind_alley_impl(s.maze, s.source, s.destination, s.steps))
        })
        .walk(Walk::Fill)
        .shortest(),
        solver_row(K::FloodAllShortest, Shortest, 10, "Shortest in steps, marking all of them", |s| {
            Box::pin(fillers::flood_impl(s.maze, s.source, s.destination, s.steps))
        })
        .shortest(),
        solver_row(K::FringeSearch, Shortest, 9, SAFE, |s| {
            Box::pin(fillers::fringe_impl(s.maze, s.source, s.destination, s.heuristic, s.steps))
        })
        .heuristic(),
        // The heuristic chosen is ignored: dijkstra is a-star without one.
        solver_row(K::Dijkstra, Shortest, 4, "Cheapest", |s| {
            Box::pin(solver::weighted_traverse_impl(s.maze, s.source, s.destination, &NO_ESTIMATE, 1.0, s.steps))
        })
        .shortest(),
        solver_row(K::Lee, Shortest, 2, SHORTEST, |s| {
            Box::pin(solver::lee_impl(s.maze, s.source, s.destination, s.steps))
        })
        .shortest(),
        solver_row(K::IterativeDeepening, Shortest, 3, "Shortest in steps, or gives up", |s| {
            Box::pin(solver::iterative_deepening_impl(s.maze, s.source, s.destination, s.steps))
        }),
        solver_row(K::JumpSearch, Shortest, 7, SAFE, |s| {
            Box::pin(solver::jump_search_impl(s.maze, s.source, s.destination, s.heuristic, s.steps))
        })
        .heuristic(),
        solver_row(K::Swarm, AnyRoute, 4, "A path", |s| {
            Box::pin(solver::swarm_impl(s.maze, s.source, s.destination, s.heuristic, s.steps))
        })
        .heuristic(),
        solver_row(K::AntColony, AnyRoute, 5, "A path, or gives up", |s| {
            Box::pin(solver::ant_colony_impl(s.maze, s.source, s.destination, s.steps))
        }),
    ]
};

// Each row sits in the place of its kind, so that a kind finds its row by number.
const _: () = {
    let mut i = 0;
    while i < GENERATORS.len() {
        assert!(GENERATORS[i].kind as usize == i, "generator rows follow GeneratorKind");
        i += 1;
    }
    let mut i = 0;
    while i < SOLVERS.len() {
        assert!(SOLVERS[i].kind as usize == i, "solver rows follow SolverKind");
        i += 1;
    }
};

impl GeneratorKind {
    pub(crate) fn row(self) -> &'static GeneratorRow {
        &GENERATORS[self as usize]
    }
}

impl SolverKind {
    pub(crate) fn row(self) -> &'static SolverRow {
        &SOLVERS[self as usize]
    }
}

/// The kinds of each group, in their listed order.
fn grouped<G: Copy + PartialEq, K: Copy>(
    groups: &[G],
    rows: &(impl Iterator<Item = (G, u8, K)> + Clone),
) -> Vec<(G, Vec<K>)> {
    groups
        .iter()
        .map(|&group| {
            let mut members: Vec<(u8, K)> = rows
                .clone()
                .filter(|&(of, _, _)| of == group)
                .map(|(_, place, kind)| (place, kind))
                .collect();
            members.sort_by_key(|&(place, _)| place);
            (group, members.into_iter().map(|(_, kind)| kind).collect())
        })
        .collect()
}

/// The generators of each group, in their listed order.
pub(crate) fn generator_groups() -> Vec<(GeneratorGroup, Vec<GeneratorKind>)> {
    grouped(&GeneratorGroup::ALL, &GENERATORS.iter().map(|row| (row.group, row.place, row.kind)))
}

/// The solvers of each group, in their listed order.
pub(crate) fn solver_groups() -> Vec<(SolverGroup, Vec<SolverKind>)> {
    grouped(&SolverGroup::ALL, &SOLVERS.iter().map(|row| (row.group, row.place, row.kind)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::ValueEnum;
    use std::collections::HashSet;

    const ALGORITHMS: &str = include_str!("../../docs/algorithms.md");
    const README: &str = include_str!("../../README.md");

    /// The line of the docs' table that names `name` and links into the docs, to a solver's
    /// section or not.
    fn table_line(name: &str, solver: bool) -> &'static str {
        let start = format!("| [`{name}`](#");
        let named = |line: &&str| line.starts_with(&start) && line[start.len()..].starts_with("solver-") == solver;
        let mut lines = ALGORITHMS.lines().filter(named);
        let line = lines.next().unwrap_or_else(|| panic!("no table row names {name}"));
        assert!(lines.next().is_none(), "two table rows name {name}");
        line
    }

    /// The cells of a table line, without the outer bars.
    fn cells(line: &str) -> Vec<&str> {
        line.trim_matches('|').split(" | ").map(str::trim).collect()
    }

    fn alias(kind: &impl ValueEnum) -> String {
        let value = kind.to_possible_value().unwrap();
        let aliases: Vec<&str> = value.get_name_and_aliases().skip(1).collect();
        format!("`{}`", aliases.join("`, `"))
    }

    /// The names the README lists in the paragraph under a heading such as `### Generators (28)`,
    /// with the count the heading gives.
    fn readme_list(heading: &str) -> (usize, Vec<&'static str>) {
        let label = format!("{heading} (");
        let start = README.find(&label).unwrap_or_else(|| panic!("README lists no {heading}"));
        let rest = &README[start..];
        let count = rest[label.len()..].split(')').next().unwrap().parse().unwrap();
        // The list is the first paragraph after the heading's line.
        let rest = rest[rest.find('\n').unwrap_or(rest.len())..].trim_start();
        let end = rest.find("\n\n").unwrap_or(rest.len());
        let names = rest[..end].split('`').skip(1).step_by(2).collect();
        (count, names)
    }

    #[test]
    fn every_kind_has_one_row_and_one_place() {
        assert_eq!(GENERATORS.len(), GeneratorKind::value_variants().len());
        assert_eq!(SOLVERS.len(), SolverKind::value_variants().len());
        let generators: usize = generator_groups().iter().map(|(_, kinds)| kinds.len()).sum();
        let solvers: usize = solver_groups().iter().map(|(_, kinds)| kinds.len()).sum();
        assert_eq!(generators, GENERATORS.len());
        assert_eq!(solvers, SOLVERS.len());
        let places: HashSet<_> = GENERATORS.iter().map(|row| (row.group, row.place)).collect();
        assert_eq!(places.len(), GENERATORS.len(), "two generators share a place");
        let places: HashSet<_> = SOLVERS.iter().map(|row| (row.group, row.place)).collect();
        assert_eq!(places.len(), SOLVERS.len(), "two solvers share a place");
    }

    #[test]
    fn the_docs_and_readme_describe_every_generator_as_its_row_does() {
        for row in GENERATORS {
            let name = row.kind.to_string();
            let cells = cells(table_line(&name, false));
            assert_eq!((cells[1], cells[2]), (alias(&row.kind).as_str(), row.about), "{name}");
            let limits = cells.get(3).copied().unwrap_or_default();
            assert_eq!(limits.contains("Needs a destination"), row.needs_goal, "{name}");
            assert_eq!(limits.contains("grids"), row.limits != Limits::Any, "{name}");
            let circular = matches!(row.limits, Limits::Labyrinth(_));
            assert_eq!(limits.contains("ircular grids"), circular, "{name}");
            let rooms = matches!(row.limits, Limits::Rooms | Limits::RoomsFourByFour | Limits::Labyrinth(_));
            assert_eq!(limits.contains("one source"), rooms, "{name}");
            assert_eq!(limits.contains("at least 4 by 4"), row.limits == Limits::RoomsFourByFour, "{name}");
        }
        let (count, names) = readme_list("Generators");
        let expected: Vec<String> = GENERATORS.iter().map(|row| row.kind.to_string()).collect();
        assert_eq!(count, GENERATORS.len());
        assert_eq!(sorted(&names), sorted(&expected));
    }

    #[test]
    fn the_docs_and_readme_describe_every_solver_as_its_row_does() {
        for row in SOLVERS {
            let name = row.kind.to_string();
            let cells = cells(table_line(&name, true));
            assert_eq!((cells[1], cells[2]), (alias(&row.kind).as_str(), row.about), "{name}");
            assert_eq!(cells[4] == "Yes", row.heuristic, "{name}: Uses a heuristic");
        }
        let (count, names) = readme_list("Solvers");
        let expected: Vec<String> = SOLVERS.iter().map(|row| row.kind.to_string()).collect();
        assert_eq!(count, SOLVERS.len());
        assert_eq!(sorted(&names), sorted(&expected));
    }

    #[test]
    fn the_docs_list_the_shapes_each_heuristic_is_safe_on() {
        use crate::cli::ArgHeuristic;
        use crate::maze::UnitShape;
        for heu in ArgHeuristic::value_variants() {
            let name = heu.to_string();
            let start = format!("| `{name}`");
            let line = ALGORITHMS
                .lines()
                .find(|line| line.starts_with(&start))
                .unwrap_or_else(|| panic!("{name}"));
            let safe: Vec<String> = UnitShape::ALL
                .iter()
                .filter(|shape| heu.safe_on(shape))
                .map(|shape| format!("`{shape}`"))
                .collect();
            let expected = if safe.len() == UnitShape::ALL.len() {
                "Every shape".to_owned()
            } else {
                safe.join(", ")
            };
            assert_eq!(cells(line)[3], expected, "{name}");
        }
    }

    fn sorted(names: &[impl AsRef<str>]) -> Vec<String> {
        let mut names: Vec<String> = names.iter().map(|name| name.as_ref().to_owned()).collect();
        names.sort();
        names
    }
}
