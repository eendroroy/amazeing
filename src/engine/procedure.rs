use crate::maze::{Maze, UnitShape, VOID};
use clap::ValueEnum;
use std::fmt::{Display, Formatter, Result};

/// Procedures that can generate a maze.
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
}

impl GeneratorKind {
    /// Whether generation cannot start until a destination is chosen.
    pub(crate) fn needs_destination(self) -> bool {
        self == GeneratorKind::AStar
    }

    /// Whether the generator links rooms on every other row and column.
    pub(crate) fn works_on_rooms(self) -> bool {
        use GeneratorKind::*;
        matches!(
            self,
            RecursiveDivision
                | Sidewinder
                | BinaryTree
                | Eller
                | AldousBroder
                | Wilson
                | Spiral
                | Unicursal
                | Houston
                | Gradient
                | EdgeKruskal
                | Fractal
                | Bsp
        )
    }

    /// Why this generator cannot work on `maze` from this many sources, if it cannot.
    /// Octagon grids have the same neighbours as square ones.
    pub(crate) fn refusal(self, maze: &Maze, sources: usize) -> Option<&'static str> {
        let cellular = matches!(self, GeneratorKind::Cellular | GeneratorKind::Mazectric);
        if !cellular && !self.works_on_rooms() {
            None
        } else if !matches!(maze.unit_shape, UnitShape::Square | UnitShape::Octagon) {
            Some("works on square and octagon grids only")
        } else if cellular {
            None
        } else if self == GeneratorKind::Unicursal && (maze.rows() < 4 || maze.cols() < 4) {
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

/// Procedures that can solve a maze.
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
