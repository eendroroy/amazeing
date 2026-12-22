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
pub(super) fn neighbours(ring: usize, place: usize, rings: usize) -> impl Iterator<Item = (usize, usize)> {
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

/// The place in `ring` that covers `angle`, in radians clockwise from twelve o'clock. Any angle
/// works: it is taken around the circle.
pub fn place_at_angle(ring: usize, angle: f32) -> usize {
    let count = ring_cells(ring);
    let turn = (angle / TAU).rem_euclid(1.0);
    ((turn * count as f32) as usize).min(count - 1)
}

/// The angles, in radians clockwise from twelve o'clock, where `(ring, place)` starts and ends.
pub fn angle_of(ring: usize, place: usize) -> (f32, f32) {
    let width = TAU / ring_cells(ring) as f32;
    (place as f32 * width, (place + 1) as f32 * width)
}

/// The places in `ring` that start at twelve, three, six and nine o'clock, or `None` when those
/// angles fall inside cells: the centre and ring 1, whose 6 cells put three and nine o'clock
/// mid-cell. Every ring from 2 out has 12·2ⁿ cells, so has them.
pub fn quadrant_borders(ring: usize) -> Option<[usize; 4]> {
    let count = ring_cells(ring);
    count.is_multiple_of(4).then(|| [0, 1, 2, 3].map(|quarter| quarter * count / 4))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{NodeFactory, UnitShape};

    #[test]
    fn angles_and_places_agree() {
        for ring in 0..60 {
            for place in 0..ring_cells(ring) {
                let (start, end) = angle_of(ring, place);
                assert_eq!(place_at_angle(ring, (start + end) / 2.0), place, "{ring} {place}");
            }
            assert_eq!(place_at_angle(ring, -0.001), ring_cells(ring) - 1, "{ring}");
            assert_eq!(place_at_angle(ring, TAU), 0, "{ring}");
        }
    }

    #[test]
    fn quadrant_angles_fall_on_cell_borders_from_ring_two() {
        assert_eq!((quadrant_borders(0), quadrant_borders(1)), (None, None));
        assert_eq!(quadrant_borders(2), Some([0, 3, 6, 9]));
        for ring in 2..600 {
            let borders = quadrant_borders(ring).unwrap();
            for (quarter, place) in borders.into_iter().enumerate() {
                let (start, _) = angle_of(ring, place);
                assert!((start - quarter as f32 * TAU / 4.0).abs() < 1e-4, "{ring} {quarter}");
            }
        }
    }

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
