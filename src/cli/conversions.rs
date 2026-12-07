use crate::cli::{ArgHeuristic, ArgWeightDirection};
use crate::maze::NodeHeuFn;
use crate::maze::UnitShape;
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

    /// Whether the heuristic never overestimates the steps left on `shape`. Walls only lengthen routes, so this holds
    /// in every maze of the shape; terrain costs at least one step, so it holds there too.
    pub fn safe_on(&self, shape: &UnitShape) -> bool {
        use UnitShape::*;
        let square = matches!(shape, Square | Octagon);
        let hex = square || matches!(shape, Hexagon | Brick | Rhombus | Cairo | ElongatedTriangular | TetrakisSquare);
        match self {
            ArgHeuristic::Dijkstra => true,
            ArgHeuristic::Manhattan => square,
            ArgHeuristic::Euclidean | ArgHeuristic::Octile => square,
            ArgHeuristic::Hex => hex,
            ArgHeuristic::Chebyshev => {
                hex || matches!(
                    shape,
                    Triangle
                        | Kisrhombille
                        | Trihexagonal
                        | SnubSquare
                        | FloretPentagonal
                        | Deltoidal
                        | PrismaticPentagonal
                )
            }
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
