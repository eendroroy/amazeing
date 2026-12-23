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
    /// A cell reached by one or both of two compared solvers.
    Reached(Share),
    /// A landmark picked while getting the `landmarks` estimate ready.
    Landmark,
    /// A cell a landmark has measured, from 0 (nearest) to 255 (farthest).
    Measured(u8),
    SnakeHead,
    /// Where the mouse of the Mouse tab is.
    Mouse,
    /// A cell of the snake's body, from 0 (the head's colour) to 255 (the body's).
    SnakeBody(u8),
    /// Food for the snake; false when no route reaches it.
    Food(bool),
    /// A cell of the snake's way through its food, by the leg's place: 0 is the leg walked now.
    Leg(u8),
    /// A side of a room the mouse has not seen, wall or not.
    Unseen,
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
