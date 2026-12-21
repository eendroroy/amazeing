//! What can stop the engine making a grid or a game, as values; the window words them in the language shown
//! (`gui/errors.rs`).

use std::path::PathBuf;

/// Why a blank grid could not be made.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum GridError {
    /// The shape or size cannot wrap this way; the refusal says why.
    Wrap(String),
    /// The grid cannot stack this many floors; the refusal says why.
    Floors(String),
    /// The mask picture could not be read.
    MaskRead { path: PathBuf, error: String },
    /// The mask saved in a preset could not be read.
    PresetMask(String),
    /// The mask picture has no pixels.
    MaskEmpty,
    /// The mask's dark parts cover no cell.
    MaskNoCells,
    /// An outline of text with no text.
    OutlineNoText,
    /// An outline of more letters than it takes.
    OutlineTooLong(usize),
    /// The bundled font would not load.
    OutlineFont(String),
    /// An outline of text the font has no letters for.
    OutlineNoLetters,
    /// An outline asked of a wrapped grid.
    WrappedOutline,
    /// An outline asked of a grid of floors.
    FloorsOutline,
}

/// Why a game cannot start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PlayError {
    /// The start or the goal is a wall or outside the maze.
    EndsNotOpen,
    /// The start is the goal.
    SameEnds,
    /// No way leads from the start to the goal.
    Unreachable,
}
