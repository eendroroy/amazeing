use crate::maze::{Node, Rank};

/// What a cell should look like; each front end maps this to a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Open,
    Block,
    Source,
    Destination,
    Visiting(Rank),
    Traversed,
    Path,
    BestPath,
    /// A heatmap level, from 0 to 255.
    Heat(u8),
}

/// Cell changes to apply in order.
pub(crate) type Marks = Vec<(Node, Mark)>;
