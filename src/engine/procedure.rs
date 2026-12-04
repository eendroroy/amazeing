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
}

impl GeneratorKind {
    /// Whether generation cannot start until a destination is chosen.
    pub(crate) fn needs_destination(self) -> bool {
        self == GeneratorKind::AStar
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
