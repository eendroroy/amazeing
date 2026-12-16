//! How hard a maze is to walk from its start to its goal, as a score from 0 to 100 and a level.

use super::dispatch::{GenerateOptions, generate_maze};
use super::reach::{distances, farthest_from};
use super::stats::{maze_stats, ratio, route_stats};
use crate::maze::{Maze, Node, Random};
use clap::ValueEnum;
use std::fmt::{self, Display};

/// Seeds tried by [`seek`] before it settles for the closest.
pub(crate) const TRIES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub(crate) enum Level {
    Easy,
    Medium,
    Hard,
    Expert,
}

impl Level {
    /// The lowest score of each level, Medium to Expert: the quartiles of the scores of every
    /// generator on square, hexagon, triangle and circular grids of 10, 25 and 50 (see the
    /// measurement test), so each level holds about a quarter of them.
    const FLOORS: [u8; 3] = [47, 53, 60];

    fn of(score: u8) -> Self {
        match Self::FLOORS.iter().filter(|&&floor| score >= floor).count() {
            0 => Level::Easy,
            1 => Level::Medium,
            2 => Level::Hard,
            _ => Level::Expert,
        }
    }

    /// The scores of this level.
    fn band(self) -> (u8, u8) {
        let index = self as usize;
        let low = if index == 0 { 0 } else { Self::FLOORS[index - 1] };
        let high = Self::FLOORS.get(index).map_or(100, |next| next - 1);
        (low, high)
    }

    pub(crate) fn title(self) -> &'static str {
        match self {
            Level::Easy => "Easy",
            Level::Medium => "Medium",
            Level::Hard => "Hard",
            Level::Expert => "Expert",
        }
    }
}

impl Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.title().to_lowercase())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Difficulty {
    pub(crate) score: u8,
    pub(crate) level: Level,
}

impl Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.score, self.level)
    }
}

/// What the score is made of, each from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Parts {
    /// Ways off the shortest route, per cell of it: choices to get wrong.
    branching: f64,
    /// How far a wrong turn leads before it is plainly wrong: mean dead-end depth.
    depth: f64,
    /// Turns per cell of the route.
    turns: f64,
    /// The share of the open cells off the route.
    hidden: f64,
    /// How large the maze is.
    size: f64,
}

const WEIGHTS: Parts = Parts {
    branching: 0.30,
    depth: 0.25,
    turns: 0.10,
    hidden: 0.15,
    size: 0.20,
};

fn parts(maze: &Maze, start: Node, goal: Node) -> Option<Parts> {
    let cells = shortest_route(maze, start, goal)?;
    let route = route_stats(maze, &cells);
    let stats = maze_stats(maze);
    let clamp = |value: f64| value.clamp(0.0, 1.0);
    Some(Parts {
        branching: clamp(ratio(route.branches, route.cells) / 0.8),
        depth: clamp(dead_end_depth(maze, &cells) / 8.0),
        turns: clamp(ratio(route.turns, route.cells) / 0.8),
        hidden: clamp(1.0 - ratio(route.cells, stats.open)),
        size: clamp((stats.open.max(1) as f64).ln() / 2500f64.ln()),
    })
}

/// The rating of the walk from `start` to `goal`; none if the goal cannot be reached.
pub(crate) fn rate(maze: &Maze, start: Node, goal: Node) -> Option<Difficulty> {
    let (start, goal) = (maze.own(start), maze.own(goal));
    let parts = parts(maze, start, goal)?;
    let weighted = parts.branching * WEIGHTS.branching
        + parts.depth * WEIGHTS.depth
        + parts.turns * WEIGHTS.turns
        + parts.hidden * WEIGHTS.hidden
        + parts.size * WEIGHTS.size;
    let score = (100.0 * weighted).round().clamp(0.0, 100.0) as u8;
    Some(Difficulty { score, level: Level::of(score) })
}

/// A shortest route from `start` to `goal`, both included.
fn shortest_route(maze: &Maze, start: Node, goal: Node) -> Option<Vec<Node>> {
    let distance = distances(maze, goal);
    let index = |node: Node| node.row * maze.cols() + node.col;
    let mut here = distance[index(start)]?;
    let mut route = vec![start];
    let mut node = start;
    while here > 0 {
        node = node
            .neighbours_open_iter(maze, &maze.unit_shape)
            .find(|&next| distance[index(next)] == Some(here - 1))?;
        route.push(node);
        here -= 1;
    }
    Some(route)
}

/// The mean steps from a dead end off `route` back to the nearest cell with a choice; zero
/// without such dead ends. The route's own ends are where the walk starts and stops, not wrong turns.
fn dead_end_depth(maze: &Maze, route: &[Node]) -> f64 {
    let degree = |node: Node| node.neighbours_open_iter(maze, &maze.unit_shape).count();
    let (mut total, mut count) = (0, 0);
    for row in 0..maze.rows() {
        for col in 0..maze.cols() {
            let Some(end) = maze.factory().at(row, col) else {
                continue;
            };
            if maze[end] != crate::maze::OPEN || degree(end) != 1 || route.contains(&end) {
                continue;
            }
            let (mut previous, mut node, mut steps) = (end, end, 0);
            loop {
                let next = node.neighbours_open_iter(maze, &maze.unit_shape).find(|&next| next != previous);
                let Some(next) = next else { break };
                steps += 1;
                (previous, node) = (node, next);
                if degree(node) != 2 {
                    break;
                }
            }
            total += steps;
            count += 1;
        }
    }
    ratio(total, count)
}

/// The goal a rating uses: the one given, or else the cell farthest from the start.
pub(crate) fn goal_for(maze: &Maze, start: Node, goal: Option<Node>) -> Option<Node> {
    goal.or_else(|| farthest_from(maze, start))
}

/// A seed for a maze of `level`, and the maze's rating.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Sought {
    pub(crate) seed: u32,
    pub(crate) difficulty: Difficulty,
    /// Whether the maze is of the level asked for; if not, it is the closest of the tries.
    pub(crate) hit: bool,
}

/// Tries up to `tries` seeds, from `options.seed` on, for a maze of `level`; the generator's own
/// draws are untouched, so the seed found makes the same maze again.
pub(crate) fn seek(
    blank: &Maze,
    sources: &[Node],
    goal: Option<Node>,
    options: &GenerateOptions,
    level: Level,
    tries: usize,
) -> Option<Sought> {
    let (low, high) = level.band();
    let mut seeds = Random::new(options.seed);
    let mut best: Option<(u8, Sought)> = None;
    for attempt in 0..tries.max(1) {
        let seed = if attempt == 0 {
            options.seed
        } else {
            seeds.below(u32::MAX as usize) as u32
        };
        let mut maze = blank.clone();
        let tried = GenerateOptions { seed, ..*options };
        let outcome = generate_maze(&mut maze, sources, goal, &tried);
        let start = *sources.first()?;
        let Some(difficulty) = goal_for(&maze, start, outcome.goal.or(goal)).and_then(|end| rate(&maze, start, end))
        else {
            continue;
        };
        let miss = low.saturating_sub(difficulty.score).max(difficulty.score.saturating_sub(high));
        let sought = Sought {
            seed,
            difficulty,
            hit: miss == 0,
        };
        if miss == 0 {
            return Some(sought);
        }
        if best.is_none_or(|(least, _)| miss < least) {
            best = Some((miss, sought));
        }
    }
    best.map(|(_, sought)| sought)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GeneratorKind, blank_maze, start_cell};
    use crate::maze::node::WeightDirection;
    use crate::maze::{BLOCK, NodeFactory, OPEN, UnitShape};

    fn options(generator: GeneratorKind, seed: u32) -> GenerateOptions {
        GenerateOptions {
            generator,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 0,
            braid: 0,
            sparse: 0,
            weave: 0,
            stairs: 1,
            terrain: 0,
            mix: 50,
            seed,
            routes: Default::default(),
        }
    }

    fn made(shape: UnitShape, size: usize, generator: GeneratorKind, seed: u32) -> Option<(Maze, Difficulty)> {
        let mut maze = blank_maze(shape, size, size, 1.0);
        let start = start_cell(&maze)?;
        let options = options(generator, seed);
        if generator.needs_destination() || generator.refusal(&maze, 1).is_some() {
            return None;
        }
        let outcome = generate_maze(&mut maze, &[start], None, &options);
        let goal = goal_for(&maze, start, outcome.goal)?;
        let difficulty = rate(&maze, start, goal)?;
        Some((maze, difficulty))
    }

    #[test]
    fn levels_split_the_scores_without_gaps() {
        let mut next = 0;
        for level in Level::value_variants() {
            let (low, high) = level.band();
            assert_eq!(low, next, "{level}");
            assert_eq!(Level::of(low), *level);
            assert_eq!(Level::of(high), *level);
            next = high + 1;
        }
        assert_eq!(next, 101);
    }

    #[test]
    fn a_corridor_is_easy_and_a_dense_maze_harder() {
        // One corridor: no choices, no dead ends off the route.
        let mut corridor = Maze::new(UnitShape::Square, 1, 12, BLOCK);
        let f = NodeFactory::new(1, 12);
        for col in 0..12 {
            corridor[f.at(0, col).unwrap()] = OPEN;
        }
        let easy = rate(&corridor, f.at(0, 0).unwrap(), f.at(0, 11).unwrap()).unwrap();
        assert_eq!(easy.level, Level::Easy, "{easy}");

        let (_, dense) = made(UnitShape::Square, 40, GeneratorKind::Kruskal, 2).unwrap();
        assert!(dense.score > easy.score + 20, "{dense} vs {easy}");
        assert!(dense.level > Level::Easy, "{dense}");
    }

    #[test]
    fn a_labyrinth_walked_end_to_end_is_easy() {
        for (shape, generator) in
            [(UnitShape::Square, GeneratorKind::Roman), (UnitShape::Square, GeneratorKind::Spiral)]
        {
            let (maze, _) = made(shape, 31, generator, 1).unwrap();
            let open = |node: &Node| maze[*node] == OPEN;
            let any = (0..maze.rows())
                .flat_map(|row| (0..maze.cols()).filter_map(move |col| NodeFactory::new(31, 31).at(row, col)))
                .find(open)
                .unwrap();
            // The two ends of its one path.
            let start = farthest_from(&maze, any).unwrap();
            let goal = farthest_from(&maze, start).unwrap();
            let rating = rate(&maze, start, goal).unwrap();
            assert_eq!(rating.level, Level::Easy, "{generator}: {rating}");
        }
    }

    #[test]
    fn an_unreachable_goal_has_no_rating() {
        let mut maze = Maze::new(UnitShape::Square, 1, 3, OPEN);
        let f = NodeFactory::new(1, 3);
        maze[f.at(0, 1).unwrap()] = BLOCK;
        assert_eq!(rate(&maze, f.at(0, 0).unwrap(), f.at(0, 2).unwrap()), None);
    }

    #[test]
    fn seeking_a_level_finds_a_seed_that_makes_that_maze_again() {
        let blank = blank_maze(UnitShape::Square, 25, 25, 1.0);
        let start = start_cell(&blank).unwrap();
        for level in [Level::Medium, Level::Hard] {
            let options = options(GeneratorKind::Dfs, 9);
            let sought = seek(&blank, &[start], None, &options, level, TRIES).unwrap();
            let mut maze = blank.clone();
            let outcome = generate_maze(&mut maze, &[start], None, &GenerateOptions { seed: sought.seed, ..options });
            let again = rate(&maze, start, goal_for(&maze, start, outcome.goal).unwrap()).unwrap();
            assert_eq!(again, sought.difficulty, "{level}");
            if sought.hit {
                assert_eq!(again.level, level);
            }
        }
        // A level no try reaches gives the closest, marked as a miss.
        let options = options(GeneratorKind::Roman, 1);
        let sought = seek(&blank, &[start], None, &options, Level::Expert, 3).unwrap();
        assert!(!sought.hit);
    }

    /// Prints scores per generator and shape, for setting the weights and the level floors.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn measure_scores_over_generators_and_shapes() {
        let mut all = vec![];
        for generator in GeneratorKind::value_variants() {
            let mut line = vec![];
            for shape in [UnitShape::Square, UnitShape::Hexagon, UnitShape::Triangle, UnitShape::Circular] {
                for size in [10, 25, 50] {
                    if let Some((_, rating)) = made(shape, size, *generator, 3) {
                        line.push(rating.score);
                        all.push(rating.score);
                    }
                }
            }
            println!("{generator:>24} {line:?}");
        }
        all.sort_unstable();
        let at = |share: f64| all[((all.len() - 1) as f64 * share) as usize];
        println!("quartiles {} {} {} {} {}", at(0.0), at(0.25), at(0.5), at(0.75), at(1.0));
    }
}
