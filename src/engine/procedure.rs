use crate::engine::catalog::Limits;
use crate::maze::{Maze, UnitShape, VOID};
use clap::ValueEnum;
use std::fmt::{Display, Formatter, Result};

/// Procedures that can generate a maze. Each has a row in the catalog, in the same place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Default)]
pub(crate) enum GeneratorKind {
    #[clap(alias = "b")]
    Bfs,
    #[default]
    #[clap(alias = "d")]
    Dfs,
    #[clap(alias = "p")]
    Prim,
    #[clap(alias = "k")]
    Kruskal,
    #[clap(alias = "gt")]
    GrowingTree,
    #[clap(alias = "hk")]
    HuntAndKill,
    #[clap(alias = "bs")]
    BeamSearch,
    #[clap(alias = "a")]
    AStar,
    #[clap(alias = "rw")]
    RandomWalk,
    #[clap(alias = "lew")]
    LoopErasedWalk,
    #[clap(alias = "rd")]
    RecursiveDivision,
    #[clap(alias = "sw")]
    Sidewinder,
    #[clap(alias = "bt")]
    BinaryTree,
    #[clap(alias = "el")]
    Eller,
    #[clap(alias = "ab")]
    AldousBroder,
    #[clap(alias = "wi")]
    Wilson,
    #[clap(alias = "gf")]
    GrowingForest,
    #[clap(alias = "ca")]
    Cellular,
    #[clap(alias = "mz")]
    Mazectric,
    #[clap(alias = "sp")]
    Spiral,
    #[clap(alias = "uc")]
    Unicursal,
    #[clap(alias = "ho")]
    Houston,
    #[clap(alias = "gr")]
    Gradient,
    #[clap(alias = "ek")]
    EdgeKruskal,
    #[clap(alias = "fr")]
    Fractal,
    #[clap(alias = "bp")]
    Bsp,
    #[clap(alias = "an")]
    Ant,
    #[clap(alias = "dw")]
    DrunkardsWalk,
    #[clap(alias = "cl")]
    Classical,
    #[clap(alias = "ch")]
    Chartres,
    #[clap(alias = "ro")]
    Roman,
    #[clap(alias = "os")]
    OriginShift,
}

impl GeneratorKind {
    /// Whether generation cannot start until a destination is chosen.
    pub(crate) fn needs_destination(self) -> bool {
        self.row().needs_goal
    }

    /// Whether the generator links rooms on every other row and column.
    #[cfg(test)]
    pub(crate) fn works_on_rooms(self) -> bool {
        matches!(self.row().limits, Limits::Rooms | Limits::RoomsFourByFour)
    }

    /// Why this generator cannot work on `maze` from this many sources, if it cannot.
    pub(crate) fn refusal(self, maze: &Maze, sources: usize) -> Option<&'static str> {
        let limits = self.row().limits;
        if limits != Limits::Any && maze.wrap() != crate::maze::Wrap::None {
            Some("needs a flat grid, not a wrapped one")
        } else if maze.floors() > 1 && (limits != Limits::Any || self.needs_destination()) {
            Some("works on one floor only")
        } else if let Limits::Labyrinth(labyrinth) = limits {
            labyrinth.refusal(maze, sources)
        } else if limits == Limits::Any {
            None
        } else if maze.unit_shape != UnitShape::Square {
            Some("works on square grids only")
        } else if limits == Limits::SquareGrid {
            None
        } else if limits == Limits::RoomsFourByFour && (maze.rows() < 4 || maze.cols() < 4) {
            Some("needs at least 4 rows and 4 columns")
        } else if maze.data.iter().flatten().any(|&cell| cell == VOID) {
            Some("needs a whole grid, without a mask")
        } else if sources > 1 {
            Some("takes a single source")
        } else {
            None
        }
    }
}

/// Procedures that can solve a maze. Each has a row in the catalog, in the same place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Default)]
pub(crate) enum SolverKind {
    #[clap(alias = "b")]
    Bfs,
    #[default]
    #[clap(alias = "d")]
    Dfs,
    #[clap(alias = "gbf")]
    GreedyBestFirst,
    #[clap(alias = "bs")]
    BeamSearch,
    #[clap(alias = "a")]
    AStar,
    #[clap(alias = "def")]
    DeadEndFilling,
    #[clap(alias = "wf")]
    WallFollower,
    #[clap(alias = "bbfs")]
    BidirectionalBfs,
    #[clap(alias = "wa")]
    WeightedAStar,
    #[clap(alias = "ba")]
    BidirectionalAStar,
    #[clap(alias = "tm")]
    Tremaux,
    #[clap(alias = "ff")]
    FloodFill,
    #[clap(alias = "ida")]
    IdaStar,
    #[clap(alias = "lwf")]
    LeftWallFollower,
    #[clap(alias = "rm")]
    RandomMouse,
    #[clap(alias = "pl")]
    Pledge,
    #[clap(alias = "ch")]
    Chain,
    #[clap(alias = "csf")]
    CulDeSacFilling,
    #[clap(alias = "baf")]
    BlindAlleyFilling,
    #[clap(alias = "fas")]
    FloodAllShortest,
    #[clap(alias = "fr")]
    FringeSearch,
    #[clap(alias = "dj")]
    Dijkstra,
    #[clap(alias = "le")]
    Lee,
    #[clap(alias = "id")]
    IterativeDeepening,
    #[clap(alias = "js")]
    JumpSearch,
    #[clap(alias = "sw")]
    Swarm,
    #[clap(alias = "ac")]
    AntColony,
}

fn write_name(value: &impl ValueEnum, f: &mut Formatter<'_>) -> Result {
    let value = value.to_possible_value().expect("no procedure is hidden");
    f.write_str(value.get_name())
}

/// Words kept upper case in a title.
const ACRONYMS: [&str; 4] = ["bfs", "dfs", "ida", "bsp"];

/// A name as people read it, from its id: each word capitalised, `-` turned into spaces, and
/// acronyms upper case. `a-star` → `A Star`, `bidirectional-bfs` → `Bidirectional BFS`.
pub(crate) fn title_case(id: &str) -> String {
    id.split('-')
        .map(|word| {
            if ACRONYMS.contains(&word) {
                return word.to_uppercase();
            }
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect())
                .unwrap_or_default()
        })
        .collect::<Vec<String>>()
        .join(" ")
}

impl GeneratorKind {
    /// The name shown in the app; `Display` gives the id the CLI reads.
    pub(crate) fn title(&self) -> String {
        title_case(&self.to_string())
    }
}

impl SolverKind {
    /// The name shown in the app; `Display` gives the id the CLI reads.
    pub(crate) fn title(&self) -> String {
        title_case(&self.to_string())
    }
}

impl Display for GeneratorKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write_name(self, f)
    }
}

impl Display for SolverKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write_name(self, f)
    }
}

#[cfg(test)]
mod title_tests {
    use super::*;
    use crate::cli::ArgHeuristic;

    #[test]
    fn every_procedure_and_heuristic_has_a_title_in_words() {
        let check = |titles: Vec<String>| {
            for title in &titles {
                assert!(!title.is_empty() && !title.contains('-'), "{title}");
                assert!(title.split(' ').all(|word| word.starts_with(|c: char| c.is_uppercase())), "{title}");
            }
            let mut unique = titles.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), titles.len(), "{titles:?}");
        };
        check(GeneratorKind::value_variants().iter().map(GeneratorKind::title).collect());
        check(SolverKind::value_variants().iter().map(SolverKind::title).collect());
        check(ArgHeuristic::value_variants().iter().map(ArgHeuristic::title).collect());
        assert_eq!(SolverKind::AStar.title(), "A Star");
        assert_eq!(SolverKind::IdaStar.title(), "IDA Star");
        assert_eq!(SolverKind::Bfs.title(), "BFS");
        assert_eq!(SolverKind::BidirectionalBfs.title(), "Bidirectional BFS");
        assert_eq!(SolverKind::GreedyBestFirst.title(), "Greedy Best First");
        assert_eq!(SolverKind::WeightedAStar.title(), "Weighted A Star");
        assert_eq!(ArgHeuristic::Hex.title(), "Hex");
        assert_eq!(GeneratorKind::Bsp.title(), "BSP");
    }
}
