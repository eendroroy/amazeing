use crate::maze::estimates::{Landmarks, Lattice, ring_heuristic};
use crate::maze::node::Node;
use crate::maze::topology::Topology;
use crate::maze::{Maze, NodeHeuFn, UnitShape, Wrap};
use std::sync::{Arc, Mutex};

// ── precision scale ───────────────────────────────────────────────────────────

/// All non-zero heuristics are multiplied by this constant before being
/// returned as `u32`.  Without scaling, two nodes at distances 5.1 and 5.9
/// both round to 5 and are treated identically by the priority queue.
/// Scaling by 100 preserves two decimal places of sub-cell precision, so the
/// algorithm can distinguish "slightly closer" from "slightly farther" nodes
/// and produces more visually directed traversal.
///
/// **Note for generators**: the `jumble_factor` CLI argument maps to noise in
/// the range `0..=jumble_factor * SCALE`, so the user-visible 1–10 range
/// remains unchanged — the scaling happens internally in the generator.
pub(crate) const SCALE: u32 = 100;

// ── heuristic functions ───────────────────────────────────────────────────────

/// Sum of absolute row and column differences (× SCALE).
/// Admissible for four-directional square grids.
pub fn manhattan_heuristic(node: Node, goal: Node) -> u32 {
    let (dr, dc) = delta(node, goal);
    manhattan(dr, dc)
}

/// Euclidean straight-line distance (× SCALE).
/// Admissible where a step changes at most one coordinate by one; it may
/// overestimate for shapes with diagonal or mixed-direction neighbors.
pub fn euclidean_heuristic(node: Node, goal: Node) -> u32 {
    let (dr, dc) = delta(node, goal);
    euclidean(dr, dc)
}

/// Maximum of the two absolute differences (× SCALE).
/// Admissible for 8-directional grids with unit-cost diagonal movement.
pub fn chebyshev_heuristic(node: Node, goal: Node) -> u32 {
    let (dr, dc) = delta(node, goal);
    dr.max(dc) * SCALE
}

/// Standard octile distance: `max + (√2 − 1)·min` (× SCALE).
/// Admissible for 8-directional grids where diagonal movement costs √2.
pub fn octile_heuristic(node: Node, goal: Node) -> u32 {
    let (dr, dc) = delta(node, goal);
    let (major, minor) = if dr >= dc { (dr, dc) } else { (dc, dr) };
    ((major as f64 + (std::f64::consts::SQRT_2 - 1.0) * minor as f64) * SCALE as f64) as u32
}

/// Cube-coordinate distance for hexagonal (offset) grids.
///
/// The project uses an **odd-r** hex layout (odd rows shifted right).
/// Converting to cube coordinates and taking the Manhattan distance in
/// cube space gives the exact minimum number of hex steps, yielding a
/// perfectly admissible and visually accurate heuristic for hex mazes.
pub fn hex_heuristic(node: Node, goal: Node) -> u32 {
    let (q1, r1, s1) = offset_to_cube(node.row as i32, node.col as i32);
    let (q2, r2, s2) = offset_to_cube(goal.row as i32, goal.col as i32);
    // Cube distance = (|Δq| + |Δr| + |Δs|) / 2
    let dist = ((q1 - q2).unsigned_abs() + (r1 - r2).unsigned_abs() + (s1 - s2).unsigned_abs()) / 2;
    dist * SCALE
}

/// Always returns 0 — degrades A* to Dijkstra / uniform-cost search.
pub fn dijkstra_heuristic(_: Node, _: Node) -> u32 {
    0
}

// ── heuristics that know the maze ─────────────────────────────────────────────

/// Every heuristic the engine offers, including those that need the maze to estimate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Heuristic {
    Manhattan,
    Euclidean,
    Chebyshev,
    Octile,
    Hex,
    Dijkstra,
    /// Straight line between cell centres, over the longest step between two neighbours' centres.
    Geometric,
    /// The strongest safe estimate for the maze's shape.
    Auto,
    /// The cheapest costs from a few far-apart cells, walls and terrain included, or `Auto` where larger.
    Landmarks,
}

impl Heuristic {
    /// Whether the heuristic never overestimates the steps left on `shape`. Walls only lengthen routes, so this holds
    /// in every maze of the shape; terrain costs at least one step, so it holds there too.
    pub fn safe_on(self, shape: &UnitShape) -> bool {
        use UnitShape::*;
        let square = matches!(shape, Square);
        let hex = square || matches!(shape, Hexagon | Brick | Rhombus | Cairo | ElongatedTriangular | TetrakisSquare);
        match self {
            Heuristic::Dijkstra | Heuristic::Geometric | Heuristic::Auto | Heuristic::Landmarks => true,
            Heuristic::Manhattan | Heuristic::Euclidean | Heuristic::Octile => square,
            Heuristic::Hex => hex,
            Heuristic::Chebyshev => {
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

    /// Whether the heuristic never overestimates on `maze`: as [`Heuristic::safe_on`] its shape, except that the
    /// other distances on the plane are not safe where they miss a shorter way: across joined edges all but
    /// `manhattan` and `euclidean`, which go the shorter way round; through tunnels and stairs all of them.
    pub fn safe_for(self, maze: &Maze) -> bool {
        self.safe_with(&maze.unit_shape, maze.wrap(), maze.has_shortcuts())
    }

    /// As [`Heuristic::safe_for`], for a grid of `shape` whose edges join as `wrap` says, and that
    /// has tunnels if `woven`.
    pub fn safe_with(self, shape: &UnitShape, wrap: Wrap, woven: bool) -> bool {
        let holds_here = match self {
            Heuristic::Dijkstra | Heuristic::Geometric | Heuristic::Auto | Heuristic::Landmarks => true,
            Heuristic::Manhattan | Heuristic::Euclidean => !woven,
            Heuristic::Chebyshev | Heuristic::Octile | Heuristic::Hex => !woven && wrap == Wrap::None,
        };
        holds_here && self.safe_on(shape)
    }

    /// The estimate for `maze`. [`Heuristic::Geometric`] and [`Heuristic::Auto`] look only at its shape and size, so
    /// the same estimate serves every maze of that grid. [`Heuristic::Landmarks`] looks at its walls and terrain too:
    /// make it again after any change to the maze.
    pub fn estimate(self, maze: &Maze) -> Estimate {
        let square = Heuristic::Manhattan.safe_on(&maze.unit_shape);
        match self {
            _ if maze.wrap() == Wrap::None => self.on_plane(maze),
            Heuristic::Manhattan => Estimate::joined(maze, manhattan),
            Heuristic::Euclidean => Estimate::joined(maze, euclidean),
            // Exact on the open grid.
            Heuristic::Auto if square && !maze.has_shortcuts() => Estimate::joined(maze, manhattan),
            Heuristic::Landmarks => Estimate::landmarks_or(maze, Heuristic::Auto.estimate(maze)),
            _ => self.on_plane(maze),
        }
    }

    /// As [`Heuristic::estimate`], but no distance goes across joined edges. Generators use it, so that a seed
    /// keeps its maze.
    pub(crate) fn on_plane(self, maze: &Maze) -> Estimate {
        let plain = |heu: NodeHeuFn| Estimate(Kind::Plain(heu));
        // Distances on the plane say nothing across joined edges.
        let wrapped = maze.wrap() != Wrap::None || maze.has_shortcuts();
        match self {
            Heuristic::Geometric | Heuristic::Auto if wrapped => plain(dijkstra_heuristic),
            Heuristic::Manhattan => plain(manhattan_heuristic),
            Heuristic::Euclidean => plain(euclidean_heuristic),
            Heuristic::Chebyshev => plain(chebyshev_heuristic),
            Heuristic::Octile => plain(octile_heuristic),
            Heuristic::Hex => plain(hex_heuristic),
            Heuristic::Dijkstra => plain(dijkstra_heuristic),
            Heuristic::Geometric => Estimate::geometric(maze, dijkstra_heuristic),
            Heuristic::Landmarks => Estimate::landmarks_or(maze, Heuristic::Auto.on_plane(maze)),
            Heuristic::Auto => {
                let shape = &maze.unit_shape;
                if Heuristic::Manhattan.safe_on(shape) {
                    plain(manhattan_heuristic)
                } else if matches!(shape, UnitShape::Hexagon | UnitShape::Brick) {
                    // Exact on the open grid already.
                    plain(hex_heuristic)
                } else if *shape == UnitShape::Circular {
                    plain(ring_heuristic)
                } else if let Some(lattice) = Lattice::of(*shape, maze.rows(), maze.cols()) {
                    // Exact on the open grid.
                    Estimate(Kind::Lattice(lattice))
                } else if Heuristic::Hex.safe_on(shape) {
                    Estimate::geometric(maze, hex_heuristic)
                } else if Heuristic::Chebyshev.safe_on(shape) {
                    Estimate::geometric(maze, chebyshev_heuristic)
                } else {
                    Estimate::geometric(maze, dijkstra_heuristic)
                }
            }
        }
    }
}

/// A heuristic made ready for one grid: call [`Estimate::of`] for the estimated cost from one cell to another, in
/// the same units as step costs (× [`SCALE`]).
#[derive(Debug, Clone)]
pub struct Estimate(Kind);

#[derive(Debug, Clone)]
enum Kind {
    Plain(NodeHeuFn),
    /// `measure` of the rows and columns apart, the shorter way round where the edges join.
    Joined {
        measure: fn(u32, u32) -> u32,
        /// Rows and columns once round; `u32::MAX` where the edges do not join.
        round: (u32, u32),
    },
    /// The larger of the geometric estimate and `floor`, both safe, so the larger is safe too.
    Geometric {
        floor: NodeHeuFn,
        centres: Arc<Centres>,
    },
    /// Steps on a larger open grid of a repeating shape.
    Lattice(Arc<Lattice>),
    /// The larger of the landmarks' bound and `floor`, both safe.
    Landmarks {
        landmarks: Arc<Landmarks>,
        floor: Box<Estimate>,
    },
}

#[derive(Debug)]
struct Centres {
    cols: usize,
    points: Vec<(f64, f64)>,
    /// `SCALE` over the longest step between neighbouring centres.
    per_unit: f64,
}

impl Estimate {
    /// An estimate that needs nothing from the maze.
    pub const fn plain(heu: NodeHeuFn) -> Self {
        Estimate(Kind::Plain(heu))
    }

    /// The estimated cost from `node` to `goal`.
    #[inline]
    pub fn of(&self, node: Node, goal: Node) -> u32 {
        match &self.0 {
            Kind::Plain(heu) => heu(node, goal),
            Kind::Joined { measure, round } => {
                let (dr, dc) = delta(node, goal);
                measure(dr.min(round.0 - dr), dc.min(round.1 - dc))
            }
            Kind::Geometric { floor, centres } => floor(node, goal).max(centres.estimate(node, goal)),
            Kind::Lattice(lattice) => lattice.estimate(node, goal),
            Kind::Landmarks { landmarks, floor } => landmarks.estimate(node, goal).max(floor.of(node, goal)),
        }
    }

    /// How long making the estimate's tables took, for `landmarks`; they are kept and reused, so a solve may not
    /// have waited for them.
    pub(crate) fn prepared(&self) -> Option<std::time::Duration> {
        match &self.0 {
            Kind::Landmarks { landmarks, .. } => Some(landmarks.made_in()),
            _ => None,
        }
    }

    /// The landmarks the estimate measures from, for `landmarks`.
    pub(crate) fn landmarks(&self) -> Option<&Landmarks> {
        match &self.0 {
            Kind::Landmarks { landmarks, .. } => Some(landmarks),
            _ => None,
        }
    }

    fn joined(maze: &Maze, measure: fn(u32, u32) -> u32) -> Self {
        let round = |joins: bool, len: usize| if joins { len as u32 } else { u32::MAX };
        let wrap = maze.wrap();
        let round = (round(wrap.rows(), maze.rows()), round(wrap.columns(), maze.cols()));
        Estimate(Kind::Joined { measure, round })
    }

    /// The landmarks' bound or `floor`, whichever is larger; `floor` alone for a maze without landmarks.
    fn landmarks_or(maze: &Maze, floor: Estimate) -> Self {
        match Landmarks::of(maze) {
            Some(landmarks) => Estimate(Kind::Landmarks {
                landmarks,
                floor: Box::new(floor),
            }),
            None => floor,
        }
    }

    fn geometric(maze: &Maze, floor: NodeHeuFn) -> Self {
        let centres = Centres::of(maze);
        Estimate(Kind::Geometric { floor, centres })
    }
}

/// Cell centres made recently, newest last, with the shape and size of the grid they belong to. They depend on the
/// grid alone, and laying out Voronoi or aperiodic tilings takes far longer than a solve.
type GridKey = (UnitShape, usize, usize);
static KEPT_CENTRES: Mutex<Vec<(GridKey, Arc<Centres>)>> = Mutex::new(Vec::new());
const KEPT_CENTRE_SETS: usize = 4;

impl Centres {
    /// The centres of `maze`'s grid, kept for reuse.
    fn of(maze: &Maze) -> Arc<Centres> {
        let key = (maze.unit_shape, maze.rows(), maze.cols());
        let mut kept = KEPT_CENTRES.lock().unwrap_or_else(|poison| poison.into_inner());
        if let Some(at) = kept.iter().position(|(k, _)| *k == key) {
            let found = kept.remove(at);
            let centres = found.1.clone();
            kept.push(found);
            return centres;
        }
        let centres = Arc::new(Centres::make(maze));
        if kept.len() == KEPT_CENTRE_SETS {
            kept.remove(0);
        }
        kept.push((key, centres.clone()));
        centres
    }

    fn make(maze: &Maze) -> Centres {
        let grid = maze.grid();
        let (_, outlines) = grid.layout(1.0);
        let points: Vec<(f64, f64)> = outlines
            .iter()
            .map(|outline| {
                let n = outline.len().max(1) as f64;
                outline
                    .iter()
                    .fold((0.0, 0.0), |(x, y), p| (x + p.0 as f64 / n, y + p.1 as f64 / n))
            })
            .collect();
        let mut longest: f64 = 0.0;
        for (cell, outline) in outlines.iter().enumerate() {
            if outline.is_empty() {
                continue;
            }
            for next in grid.neighbours(cell) {
                if !outlines[next].is_empty() {
                    longest = longest.max(distance(points[cell], points[next]));
                }
            }
        }
        // No steps at all: nothing to estimate.
        let per_unit = if longest > 0.0 { SCALE as f64 / longest } else { 0.0 };
        Centres {
            cols: maze.cols(),
            points,
            per_unit,
        }
    }
}

impl From<NodeHeuFn> for Estimate {
    fn from(heu: NodeHeuFn) -> Self {
        Estimate(Kind::Plain(heu))
    }
}

impl Centres {
    #[inline]
    fn estimate(&self, node: Node, goal: Node) -> u32 {
        let at = |n: Node| self.points[n.row * self.cols + n.col];
        // Truncated, so rounding never lifts it above a whole number of steps.
        (distance(at(node), at(goal)) * self.per_unit) as u32
    }
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

// ── internal helpers ──────────────────────────────────────────────────────────

/// Returns `(|Δrow|, |Δcol|)` as unsigned integers.
#[inline]
fn delta(a: Node, b: Node) -> (u32, u32) {
    let dr = (a.row as i32 - b.row as i32).unsigned_abs();
    let dc = (a.col as i32 - b.col as i32).unsigned_abs();
    (dr, dc)
}

fn manhattan(dr: u32, dc: u32) -> u32 {
    (dr + dc) * SCALE
}

fn euclidean(dr: u32, dc: u32) -> u32 {
    ((dr as f64).hypot(dc as f64) * SCALE as f64) as u32
}

/// Convert odd-r offset hex coordinates to cube coordinates.
///
/// In odd-r layout, odd rows are shifted one half-cell to the right.
/// Cube coordinates satisfy `q + r + s = 0` and give an exact distance metric.
#[inline]
fn offset_to_cube(row: i32, col: i32) -> (i32, i32, i32) {
    let q = col - (row - (row & 1)) / 2;
    let r = row;
    let s = -q - r;
    (q, r, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::NodeFactory;

    fn nodes() -> (Node, Node) {
        let f = NodeFactory::new(10, 10);
        (f.at(1, 2).unwrap(), f.at(4, 6).unwrap())
    }

    #[test]
    fn heuristics_return_expected_values() {
        let (a, b) = nodes();
        // dr = |1-4| = 3,  dc = |2-6| = 4  →  hypotenuse = 5.0

        // Manhattan: (3+4) * 100 = 700
        assert_eq!(manhattan_heuristic(a, b), 700);

        // Euclidean: sqrt(9+16) * 100 = 5.0 * 100 = 500
        assert_eq!(euclidean_heuristic(a, b), 500);

        // Chebyshev: max(3,4) * 100 = 400
        assert_eq!(chebyshev_heuristic(a, b), 400);

        // Octile: (4 + (√2-1)*3) * 100 = (4 + 1.2426…) * 100 = 524
        assert_eq!(octile_heuristic(a, b), 524);

        // Dijkstra: always 0
        assert_eq!(dijkstra_heuristic(a, b), 0);
    }

    #[test]
    fn hex_heuristic_exact_for_adjacent_cells() {
        let f = NodeFactory::new(10, 10);
        let center = f.at(4, 4).unwrap();

        // Every direct (step=1) hex neighbor must be exactly SCALE away.
        for neighbor in [
            f.at(4, 5), // right
            f.at(5, 4), // down
            f.at(5, 3), // left-down (even row)
            f.at(4, 3), // left
            f.at(3, 3), // left-up  (even row)
            f.at(3, 4), // up
        ]
        .into_iter()
        .flatten()
        {
            assert_eq!(hex_heuristic(center, neighbor), SCALE, "center→{neighbor:?} should be exactly SCALE={SCALE}");
        }
    }

    #[test]
    fn all_heuristics_are_non_negative_and_zero_for_same_node() {
        let f = NodeFactory::new(5, 5);
        let n = f.at(2, 3).unwrap();
        assert_eq!(manhattan_heuristic(n, n), 0);
        assert_eq!(euclidean_heuristic(n, n), 0);
        assert_eq!(chebyshev_heuristic(n, n), 0);
        assert_eq!(octile_heuristic(n, n), 0);
        assert_eq!(hex_heuristic(n, n), 0);
        assert_eq!(dijkstra_heuristic(n, n), 0);
    }

    #[test]
    fn heuristic_ordering_matches_expected_dominance() {
        // For straight-line movement: chebyshev ≤ euclidean ≤ octile ≤ manhattan
        let (a, b) = nodes();
        let cheb = chebyshev_heuristic(a, b);
        let eucl = euclidean_heuristic(a, b);
        let oct = octile_heuristic(a, b);
        let manh = manhattan_heuristic(a, b);
        assert!(cheb <= eucl, "chebyshev ({cheb}) should be ≤ euclidean ({eucl})");
        assert!(eucl <= oct, "euclidean ({eucl}) should be ≤ octile ({oct})");
        assert!(oct <= manh, "octile ({oct}) should be ≤ manhattan ({manh})");
    }
}
