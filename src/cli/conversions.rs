use crate::cli::{ArgHeuristic, ArgWeightDirection};
use crate::maze::NodeHeuFn;
use crate::maze::heuristics::{
    chebyshev_heuristic, dijkstra_heuristic, euclidean_heuristic, hex_heuristic, manhattan_heuristic, octile_heuristic,
};
use crate::maze::node::WeightDirection;

impl ArgHeuristic {
    pub fn heuristic(&self) -> NodeHeuFn {
        match self {
            ArgHeuristic::Manhattan => manhattan_heuristic,
            ArgHeuristic::Euclidean => euclidean_heuristic,
            ArgHeuristic::Chebyshev => chebyshev_heuristic,
            ArgHeuristic::Octile => octile_heuristic,
            ArgHeuristic::Hex => hex_heuristic,
            ArgHeuristic::Dijkstra => dijkstra_heuristic,
        }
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
