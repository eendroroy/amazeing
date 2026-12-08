use crate::cli::{ArgHeuristic, ArgWeightDirection};
use crate::maze::UnitShape;
use crate::maze::heuristics::Heuristic;
use crate::maze::node::WeightDirection;

impl ArgHeuristic {
    pub fn kind(&self) -> Heuristic {
        match self {
            ArgHeuristic::Manhattan => Heuristic::Manhattan,
            ArgHeuristic::Euclidean => Heuristic::Euclidean,
            ArgHeuristic::Chebyshev => Heuristic::Chebyshev,
            ArgHeuristic::Octile => Heuristic::Octile,
            ArgHeuristic::Hex => Heuristic::Hex,
            ArgHeuristic::Dijkstra => Heuristic::Dijkstra,
            ArgHeuristic::Geometric => Heuristic::Geometric,
            ArgHeuristic::Auto => Heuristic::Auto,
            ArgHeuristic::Landmarks => Heuristic::Landmarks,
        }
    }

    /// Whether the heuristic never overestimates on `shape`; see [`Heuristic::safe_on`].
    pub fn safe_on(&self, shape: &UnitShape) -> bool {
        self.kind().safe_on(shape)
    }

    /// Whether a generator may use it. Generated mazes, and so share codes, must not depend on floating-point layout
    /// or on which heuristic `auto` picks.
    pub fn for_generators(&self) -> bool {
        !matches!(self, ArgHeuristic::Geometric | ArgHeuristic::Auto | ArgHeuristic::Landmarks)
    }
}

impl ArgWeightDirection {
    pub fn direction(&self) -> WeightDirection {
        match self {
            ArgWeightDirection::Forward => WeightDirection::Forward,
            ArgWeightDirection::Backward => WeightDirection::Backward,
        }
    }
}
