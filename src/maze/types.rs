use crate::maze::node::Node;
use std::collections::VecDeque;

pub type MazeData = Vec<Vec<i8>>;

pub type NodeHeuFn = fn(Node, Node) -> u32;

pub type Rank = i32;
/// One step of an animated run: how the route of one walker changed since its last step.
///
/// A route runs from where the walker began (`root`) to the cell it has just reached (`head`).
/// Ranks count back from the head: the head is `Rank::MAX`, the cell before it one less, down to
/// [`SHOWN_DEPTH`](crate::maze::steps::SHOWN_DEPTH) cells back, where every older cell shares the
/// lowest rank.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Trace {
    /// Where the walker began.
    pub root: Node,
    /// The cell just reached.
    pub head: Node,
    /// Cells no longer on the route.
    pub removed: Vec<Node>,
    /// Cells newly on the route, or ranked differently than before, with their ranks.
    pub shown: Vec<(Node, Rank)>,
    /// Cells a generator closed again, so they are walls once more.
    pub blocked: Vec<Node>,
    /// Which part of the run this step shows.
    pub phase: Phase,
}

/// Which part of a run a step belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phase {
    /// The algorithm's own work.
    #[default]
    Search,
    /// Getting `landmarks` ready before the search: the head is the `picked`-th landmark of `of` (from 1), and `shown`
    /// is a band of cells it has measured, ranked by band from 0, nearest first, up to `bands - 1`.
    Landmarks { picked: u8, of: u8, bands: u8 },
}
pub type Tracer = Vec<Trace>;

pub(crate) type Push = fn(&mut VecDeque<Node>, Node);
pub(crate) type Pop = fn(&mut VecDeque<Node>) -> Option<Node>;
