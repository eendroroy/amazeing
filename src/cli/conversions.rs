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
    #[cfg(test)]
    pub fn safe_on(&self, shape: &UnitShape) -> bool {
        self.kind().safe_on(shape)
    }

    /// Whether the heuristic never overestimates on `maze`; see [`Heuristic::safe_for`].
    pub fn safe_for(&self, maze: &crate::maze::Maze) -> bool {
        self.kind().safe_for(maze)
    }

    /// Whether the heuristic never overestimates on a grid of `shape` joined as `wrap` says.
    pub fn safe_with(&self, shape: &UnitShape, wrap: crate::maze::Wrap, woven: bool) -> bool {
        self.kind().safe_with(shape, wrap, woven)
    }

    /// Whether a generator may use it. Generated mazes must not depend on floating-point layout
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
