//! Grids whose edges join: a cylinder (left to right) or a torus (and top to bottom).

use crate::maze::UnitShape;
use clap::ValueEnum;
use std::fmt::{self, Display};
use std::str::FromStr;

/// Which edges of a grid join the opposite edge.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, ValueEnum)]
pub enum Wrap {
    /// A flat grid.
    #[default]
    None,
    /// The left and right edges join: a cylinder.
    Horizontal,
    /// Left to right and top to bottom: a torus.
    Both,
}

/// The fewest cells along a wrapped side.
pub const LEAST_WRAPPED: usize = 4;

impl Wrap {
    pub fn columns(self) -> bool {
        self != Wrap::None
    }

    pub fn rows(self) -> bool {
        self == Wrap::Both
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Wrap::None => "none",
            Wrap::Horizontal => "horizontal",
            Wrap::Both => "both",
        }
    }

    /// Whether `shape` can wrap at all.
    pub fn allows(shape: UnitShape) -> bool {
        matches!(shape, UnitShape::Square | UnitShape::Hexagon | UnitShape::Triangle)
    }

    /// Rows after which `shape`'s pattern repeats: a wrapped column must hold a whole number of them.
    pub fn row_period(shape: UnitShape) -> usize {
        match shape {
            UnitShape::Hexagon => 2,
            UnitShape::Triangle => 4,
            _ => 1,
        }
    }

    /// Why `shape` laid out as `rows` by `cols` cannot wrap this way, if it cannot.
    pub fn refusal(self, shape: UnitShape, rows: usize, cols: usize) -> Option<String> {
        if self == Wrap::None {
            return None;
        }
        if !Self::allows(shape) {
            return Some(format!("only square, hexagon and triangle grids wrap, not {shape}"));
        }
        if cols < LEAST_WRAPPED {
            return Some(format!("a wrapped grid needs at least {LEAST_WRAPPED} columns"));
        }
        let period = Self::row_period(shape);
        // At least two repeats, so the layout shows how far one reaches.
        let least = LEAST_WRAPPED.max(2 * period);
        if self.rows() && (rows < least || !rows.is_multiple_of(period)) {
            return Some(match period {
                1 => format!("a grid wrapped top to bottom needs at least {least} rows"),
                _ => {
                    format!("a {shape} grid wrapped top to bottom needs a multiple of {period} rows, at least {least}")
                }
            });
        }
        None
    }
}

impl Display for Wrap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Wrap {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        <Self as ValueEnum>::from_str(s, false).map_err(|_| format!("'{s}' is not a wrap: none, horizontal or both"))
    }
}

/// `value` moved by `step` along an axis of `len` cells; joined at the ends when `wraps`.
pub(crate) fn along(value: usize, step: isize, len: usize, wraps: bool) -> Option<usize> {
    if wraps && len > 0 {
        Some((value as isize + step).rem_euclid(len as isize) as usize)
    } else {
        value.checked_add_signed(step).filter(|&moved| moved < len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_read_back_and_bad_ones_say_why() {
        for wrap in Wrap::value_variants() {
            assert_eq!(wrap.to_string().parse::<Wrap>(), Ok(*wrap));
        }
        assert!("torus".parse::<Wrap>().unwrap_err().contains("none, horizontal or both"));
    }

    #[test]
    fn only_some_shapes_and_sizes_wrap() {
        use UnitShape::*;
        assert_eq!(Wrap::None.refusal(Penrose, 1, 1), None);
        assert_eq!(Wrap::Both.refusal(Square, 5, 7), None);
        assert!(Wrap::Horizontal.refusal(Circular, 9, 9).is_some());
        assert!(Wrap::Horizontal.refusal(Square, 9, 3).is_some());
        assert_eq!(Wrap::Horizontal.refusal(Hexagon, 7, 9), None, "rows need not repeat on a cylinder");
        assert!(Wrap::Both.refusal(Hexagon, 7, 9).is_some());
        assert_eq!(Wrap::Both.refusal(Hexagon, 8, 9), None);
        assert!(Wrap::Both.refusal(Triangle, 10, 9).is_some());
        assert_eq!(Wrap::Both.refusal(Triangle, 12, 9), None);
        assert!(Wrap::Both.refusal(Triangle, 4, 9).is_some(), "one repeat does not show its own span");
        assert_eq!(Wrap::Both.refusal(Triangle, 8, 9), None);
    }

    #[test]
    fn steps_join_the_ends_only_when_wrapped() {
        assert_eq!(along(0, -1, 5, true), Some(4));
        assert_eq!(along(4, 1, 5, true), Some(0));
        assert_eq!(along(4, 3, 5, true), Some(2));
        assert_eq!(along(0, -1, 5, false), None);
        assert_eq!(along(4, 1, 5, false), None);
        assert_eq!(along(2, 1, 5, false), Some(3));
    }
}
