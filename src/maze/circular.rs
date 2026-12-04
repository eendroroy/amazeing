//! The circular grid: a centre cell inside rings of wedge-shaped cells.
//!
//! A row is a ring, counted from the centre, and a column is a place in it, clockwise from twelve
//! o'clock. A ring has twice the cells of the ring inside it once those would be [`SPLIT_WIDTH`]
//! times as wide as deep, so rows differ in length: the columns past the end of a ring are void.

use std::f32::consts::TAU;

/// Cells in the ring around the centre.
const FIRST_RING: usize = 6;
/// Arc width, in ring depths, at which a ring splits its cells in two.
const SPLIT_WIDTH: f32 = 2.0;

/// Cells in `ring`.
pub fn ring_cells(ring: usize) -> usize {
    if ring == 0 {
        return 1;
    }
    let mut count = FIRST_RING;
    while TAU * ring as f32 / count as f32 >= SPLIT_WIDTH {
        count *= 2;
    }
    count
}

/// The cells touching `(ring, place)` in a grid of `rings` rings, clockwise: the next in the ring,
/// the one inward, the one before, then those outward. A place past the end of its ring has none.
pub(crate) fn neighbours(ring: usize, place: usize, rings: usize) -> impl Iterator<Item = (usize, usize)> {
    let count = ring_cells(ring);
    let exists = place < count;
    let around = (exists && ring > 0).then(|| {
        let inward = (ring - 1, place / (count / ring_cells(ring - 1)));
        [(ring, (place + 1) % count), inward, (ring, (place + count - 1) % count)]
    });
    let outward = (exists && ring + 1 < rings).then(|| {
        let split = ring_cells(ring + 1) / count;
        (place * split..(place + 1) * split).map(move |next| (ring + 1, next))
    });
    around.into_iter().flatten().chain(outward.into_iter().flatten())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{NodeFactory, UnitShape};

    #[test]
    fn rings_split_as_they_widen() {
        let counts: Vec<usize> = (0..10).map(ring_cells).collect();
        assert_eq!(counts, [1, 6, 12, 12, 24, 24, 24, 24, 48, 48]);
        // A ring has as many cells as the one inside it, or twice as many.
        for ring in 2..600 {
            assert!([1, 2].contains(&(ring_cells(ring) / ring_cells(ring - 1))), "{ring}");
        }
    }

    #[test]
    fn neighbours_are_mutual_and_distinct() {
        for rings in 2..30 {
            let factory = NodeFactory::new(rings, ring_cells(rings - 1));
            for ring in 0..rings {
                for place in 0..ring_cells(ring) {
                    let node = factory.at(ring, place).unwrap();
                    let mut next = node.neighbours(&UnitShape::Circular);
                    for &other in &next {
                        assert!(other != node && other.col < ring_cells(other.row), "{ring} {place}");
                        assert!(other.neighbours(&UnitShape::Circular).contains(&node), "{ring} {place}");
                    }
                    let all = next.len();
                    next.sort_unstable();
                    next.dedup();
                    assert_eq!(next.len(), all, "{ring} {place}");
                }
            }
        }
    }
}
