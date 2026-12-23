//! Which cells of a grid match in a mirror or after a half turn, read from how they are drawn.

use crate::geometry::centres::centre;
use crate::geometry::{Point, cell_layout};
use crate::maze::{Maze, VOID};
use std::collections::HashMap;

/// A move of the page after which a pattern may look the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flip {
    /// Left and right change places.
    Mirror,
    /// Half way round a cell, or a side between two.
    HalfTurn,
}

/// How far a cell may lie from where its match should be, as a share of the least distance between neighbours. No two
/// cells are as close, and rounding is far smaller, so every machine finds the same matches.
const TOLERANCE: f32 = 0.04;
/// How far from the middle cell its match is looked for, in least distances between neighbours. Patterns repeat sooner.
const REACH: f32 = 14.0;
/// How far around the middle cell a flip is tried before it is tried on the whole grid, in the same measure.
const SAMPLE: f32 = 10.0;
/// Flips tried on the whole grid: those that leave the most of it, by their place.
const TRIED: usize = 12;

/// The match of every cell, for the flip that finds one for the most.
#[derive(Debug, Clone)]
pub(crate) struct Twins {
    /// By cell, row by row; none for a cell outside the grid or without a match.
    pub(crate) twin: Vec<Option<usize>>,
    /// The cells with a match that touch each such cell.
    pub(crate) links: Vec<Vec<usize>>,
    /// Where each cell lies from the mirror or the point turned about, across and down: 0 on it, otherwise its sign.
    pub(crate) side: Vec<(i8, i8)>,
    /// Where each cell's centre is drawn.
    pub(crate) centres: Vec<Point>,
}

/// A grid as drawn, with its cells found by place.
struct Drawing {
    corners: Vec<Vec<Point>>,
    centres: Vec<Point>,
    /// The cells of the grid.
    live: Vec<usize>,
    links: Vec<Vec<usize>>,
    /// The least distance between two neighbours.
    unit: f32,
    places: HashMap<(i32, i32), usize>,
}

fn flipped(flip: Flip, about: Point, (x, y): Point) -> Point {
    match flip {
        Flip::Mirror => (2.0 * about.0 - x, y),
        Flip::HalfTurn => (2.0 * about.0 - x, 2.0 * about.1 - y),
    }
}

fn near(a: Point, b: Point, within: f32) -> bool {
    (a.0 - b.0).abs() <= within && (a.1 - b.1).abs() <= within
}

impl Drawing {
    /// None for a grid without two neighbours.
    fn of(blank: &Maze) -> Option<Self> {
        let (rows, cols, shape) = (blank.rows(), blank.cols(), blank.unit_shape);
        let (_, corners) = cell_layout(shape, rows, cols, 1.0);
        let centres: Vec<Point> = corners.iter().map(|corners| centre(corners)).collect();
        let inside = |cell: usize| blank.data[cell / cols][cell % cols] != VOID;
        let live: Vec<usize> = (0..rows * cols).filter(|&cell| inside(cell)).collect();
        let mut links = vec![vec![]; rows * cols];
        let factory = blank.factory();
        for &cell in &live {
            if let Some(node) = factory.at(cell / cols, cell % cols) {
                links[cell] = node
                    .neighbours_iter(&shape)
                    .map(|next| next.row * cols + next.col)
                    .filter(|&next| inside(next))
                    .collect();
            }
        }
        let apart = |a: Point, b: Point| (a.0 - b.0).hypot(a.1 - b.1);
        let unit = live
            .iter()
            .flat_map(|&cell| links[cell].iter().map(move |&next| (cell, next)))
            .map(|(cell, next)| apart(centres[cell], centres[next]))
            .min_by(f32::total_cmp)?;
        let mut drawing = Self {
            corners,
            centres,
            live,
            links,
            unit,
            places: HashMap::new(),
        };
        drawing.places = drawing
            .live
            .iter()
            .map(|&cell| (drawing.square_of(drawing.centres[cell]), cell))
            .collect();
        Some(drawing)
    }

    fn tolerance(&self) -> f32 {
        self.unit * TOLERANCE
    }

    /// The square of the page a point falls in; each is too small for two cells.
    fn square_of(&self, (x, y): Point) -> (i32, i32) {
        let side = self.unit / 4.0;
        ((x / side).floor() as i32, (y / side).floor() as i32)
    }

    /// The cell drawn with its centre here.
    fn at(&self, point: Point) -> Option<usize> {
        let slack = self.tolerance();
        let (low, high) =
            (self.square_of((point.0 - slack, point.1 - slack)), self.square_of((point.0 + slack, point.1 + slack)));
        (low.0..=high.0)
            .flat_map(|x| (low.1..=high.1).map(move |y| (x, y)))
            .filter_map(|square| self.places.get(&square).copied())
            .find(|&cell| near(self.centres[cell], point, slack))
    }

    /// The cell that lies where the flip takes `cell`.
    fn image(&self, flip: Flip, about: Point, cell: usize) -> Option<usize> {
        self.at(flipped(flip, about, self.centres[cell]))
    }

    /// As [`Drawing::image`], if the flip lays the outline of one on the other's too.
    fn twin(&self, flip: Flip, about: Point, cell: usize) -> Option<usize> {
        let twin = self.image(flip, about, cell)?;
        let (from, to) = (&self.corners[cell], &self.corners[twin]);
        let slack = 2.0 * self.tolerance();
        let lands = |&corner: &Point| {
            let corner = flipped(flip, about, corner);
            to.iter().any(|&other| near(other, corner, slack))
        };
        (from.len() == to.len() && from.iter().all(lands)).then_some(twin)
    }

    /// The least and greatest place of a centre, across and down.
    fn bounds(&self) -> (Point, Point) {
        let start = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        self.live
            .iter()
            .map(|&cell| self.centres[cell])
            .fold(start, |(low, high), (x, y)| ((low.0.min(x), low.1.min(y)), (high.0.max(x), high.1.max(y))))
    }

    /// Whether a half turn about this point leaves a cell where it is, or swaps two that touch.
    fn has_middle(&self, about: Point, sample: &[usize]) -> bool {
        self.at(about).is_some()
            || sample
                .iter()
                .filter(|&&cell| near(self.centres[cell], about, 3.0 * self.unit))
                .any(|&cell| {
                    self.image(Flip::HalfTurn, about, cell)
                        .is_some_and(|twin| self.links[cell].contains(&twin))
                })
    }

    /// Where to flip about for the most matches.
    fn best(&self, flip: Flip) -> Option<Point> {
        let (low, high) = self.bounds();
        let (wide, tall) = (high.0 - low.0, high.1 - low.1);
        let middle = ((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0);
        let from = |point: Point, cell: usize| {
            let (x, y) = self.centres[cell];
            (x - point.0).hypot(y - point.1)
        };
        let mut home = *self.live.first()?;
        for &cell in &self.live {
            if from(middle, cell) + self.tolerance() < from(middle, home) {
                home = cell;
            }
        }
        let at_home = self.centres[home];
        let sample: Vec<usize> = self
            .live
            .iter()
            .copied()
            .filter(|&cell| from(at_home, cell) <= SAMPLE * self.unit)
            .collect();
        // A flip takes the middle cell to some cell, so it is about the middle of the two.
        let mut about: Vec<(f32, usize, Point)> = self
            .live
            .iter()
            .filter(|&&cell| from(at_home, cell) <= REACH * self.unit)
            .filter(|&&cell| flip != Flip::Mirror || (self.centres[cell].1 - at_home.1).abs() <= self.tolerance())
            .map(|&cell| {
                let (x, y) = self.centres[cell];
                let about = ((x + at_home.0) / 2.0, (y + at_home.1) / 2.0);
                let left = |off: f32, length: f32| (length - 2.0 * off.abs()).max(0.0);
                let across = left(about.0 - middle.0, wide);
                let down = if flip == Flip::Mirror { tall } else { left(about.1 - middle.1, tall) };
                (-across * down, cell, about)
            })
            .filter(|&(_, _, about)| {
                let mut missed = 0;
                sample.iter().all(|&cell| {
                    missed += usize::from(self.twin(flip, about, cell).is_none());
                    4 * missed <= sample.len()
                }) && (flip == Flip::Mirror || self.has_middle(about, &sample))
            })
            .collect();
        about.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut best: Option<(usize, usize, Point)> = None;
        for (_, cell, about) in about.into_iter().take(TRIED) {
            // As good as the best so far is no better, unless its cell comes first.
            let most = best.map_or(usize::MAX, |(missed, first, _)| if cell < first { missed + 1 } else { missed });
            let missed = self
                .live
                .iter()
                .filter(|&&cell| self.image(flip, about, cell).is_none())
                .take(most)
                .count();
            if missed < most {
                best = Some((missed, cell, about));
            }
        }
        best.map(|(_, _, about)| about)
    }
}

impl Twins {
    /// The matches of the cells of `blank`, or none if the pattern does not look the same after such a flip.
    pub(crate) fn of(blank: &Maze, flip: Flip) -> Option<Self> {
        let mut drawing = Drawing::of(blank)?;
        let about = drawing.best(flip)?;
        let mut twin = vec![None; drawing.centres.len()];
        for &cell in &drawing.live {
            twin[cell] = drawing.twin(flip, about, cell);
        }
        // Matching cells touch matching cells.
        loop {
            let astray = |&cell: &usize| {
                twin[cell].is_some_and(|match_: usize| {
                    let strange = |&next: &usize| twin[next].is_some_and(|next| !drawing.links[match_].contains(&next));
                    twin[match_] != Some(cell) || drawing.links[cell].iter().any(strange)
                })
            };
            let astray: Vec<usize> = drawing.live.iter().copied().filter(astray).collect();
            if astray.is_empty() {
                break;
            }
            astray.into_iter().for_each(|cell| twin[cell] = None);
        }
        let slack = drawing.tolerance();
        let sign = |off: f32| if off.abs() <= slack { 0 } else { off.signum() as i8 };
        let side = drawing
            .centres
            .iter()
            .map(|&(x, y)| (sign(x - about.0), sign(y - about.1)))
            .collect();
        for (cell, links) in drawing.links.iter_mut().enumerate() {
            if twin[cell].is_none() {
                links.clear();
            }
            links.retain(|&next| twin[next].is_some());
        }
        Some(Self {
            twin,
            links: drawing.links,
            side,
            centres: drawing.centres,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::blank_maze;
    use crate::maze::UnitShape;

    #[test]
    fn matches_go_both_ways_and_touch_where_their_matches_do() {
        let mut found = 0;
        for shape in UnitShape::ALL {
            for flip in [Flip::Mirror, Flip::HalfTurn] {
                for (rows, cols) in [(12, 12), (13, 18), (20, 15)] {
                    let blank = blank_maze(shape, rows, cols, 1.0);
                    let Some(Twins { twin, links, side, .. }) = Twins::of(&blank, flip) else {
                        continue;
                    };
                    found += 1;
                    for (cell, other) in twin.iter().enumerate().filter_map(|(cell, twin)| Some((cell, (*twin)?))) {
                        let case = format!("{shape} {flip:?} {rows}x{cols}: {cell} and {other}");
                        assert_eq!(twin[other], Some(cell), "{case}");
                        let across = |links: &[usize]| {
                            let mut across: Vec<usize> = links.iter().filter_map(|&next| twin[next]).collect();
                            across.sort_unstable();
                            across
                        };
                        let mut touching = links[other].clone();
                        touching.sort_unstable();
                        assert_eq!(across(&links[cell]), touching, "{case}");
                        let down = if flip == Flip::Mirror { side[cell].1 } else { -side[cell].1 };
                        assert_eq!(side[other], (-side[cell].0, down), "{case}");
                    }
                }
            }
        }
        assert!(found > 90, "{found}");
    }
}
