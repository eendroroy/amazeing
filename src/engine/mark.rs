use crate::maze::{Node, Rank};

/// What a cell should look like; each front end maps this to a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    /// A key lying in a walk.
    Key,
    /// The chaser of a walk.
    Enemy,
    /// A solver walking against the player.
    Rival,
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
    /// A cell reached by one or both of two compared solvers.
    Reached(Share),
}

/// Which of two compared solvers reached a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Share {
    First,
    Second,
    Both,
}

/// Cell changes to apply in order.
pub(crate) type Marks = Vec<(Node, Mark)>;
