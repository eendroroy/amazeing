//! Symmetric mazes. One half is made as a maze of its own and copied across a line of wall, then one doorway opened in
//! the line joins the two. Two trees and one link are a tree again, so a maze without loops keeps none, whatever the
//! generator.
//!
//! Which cells match is read from how the grid is drawn, so it works for any shape whose pattern looks the same in a
//! mirror or after a half turn. Cells at the rim without a match are trimmed. The line is every cell that touches the
//! other half. A half turn maps only its middle to itself, so its doorway is always there; where the middle is a corner
//! between cells, as on a square grid with both sides even, no doorway without a loop fits.

use crate::engine::blank::{laid_blank, laid_out};
use crate::engine::catalog::Carving;
use crate::engine::dispatch::{
    GenerateOptions, Outcome, Routes, TOO_MANY_ROUTES, braid_note, loops_note, scatter_terrain,
};
use crate::engine::farthest_from;
use crate::engine::reach::distances;
use crate::geometry::twins::{Flip, Twins};
use crate::maze::cycles::{RouteGuard, add_sparse_cycles, braid, count_routes, join, one_tree, thin, up_to_routes};
use crate::maze::layout_cache::memo;
use crate::maze::random::Random;
use crate::maze::steps::Emitter;
use crate::maze::{BLOCK, Maze, Node, NodeFactory, OPEN, Trace, UnitShape, VOID, Wrap};
use clap::ValueEnum;
use std::collections::VecDeque;
use std::fmt::{Display, Formatter};
use std::rc::Rc;

/// How the two halves of a maze match.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub(crate) enum Symmetry {
    /// They need not.
    #[default]
    None,
    /// The right half is the left one in a mirror.
    Mirrored,
    /// Turned half way round, the maze is the same.
    HalfTurn,
}

impl Display for Symmetry {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::None => "none",
            Self::Mirrored => "mirrored",
            Self::HalfTurn => "half-turn",
        })
    }
}

/// Why a symmetric maze cannot be made; worded in `gui/errors.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SymmetryRefusal {
    /// Not a whole, flat grid of one floor, or it is to be woven.
    NotPlain,
    /// The pattern of the shape has no upright mirror line.
    NoMirror,
    /// No cell of the shape, nor a side between two, has the pattern look the same half way round it.
    NoCentre,
    /// No room for two halves and the line between them, or too much of the rim without a match.
    TooSmall,
    /// A half turn of a square grid with both sides even.
    EvenSides,
    /// An end on the middle line, where the doorway is not.
    EndOnLine,
    /// The generator cannot work on half of the grid.
    Half(&'static str),
}

impl Symmetry {
    pub(crate) const ALL: [Self; 3] = [Self::None, Self::Mirrored, Self::HalfTurn];

    /// Whether a grid of these settings can be symmetric at all, whatever its shape and size.
    pub(crate) fn allows(wrap: Wrap, floors: usize, weave: u8, cut: bool) -> bool {
        wrap == Wrap::None && floors <= 1 && weave == 0 && !cut
    }

    /// Why no grid of this shape can be symmetric this way, if none can.
    pub(crate) fn shape_refusal(self, shape: UnitShape) -> Option<SymmetryRefusal> {
        use UnitShape::*;
        match (self, shape) {
            (
                Self::Mirrored,
                Cairo | SnubSquare | Herringbone | SnubHexagonal | FloretPentagonal | Pythagorean | Voronoi(_),
            ) => Some(SymmetryRefusal::NoMirror),
            (Self::HalfTurn, Deltoidal | Kisrhombille | Voronoi(_) | Penrose | AmmannBeenker) => {
                Some(SymmetryRefusal::NoCentre)
            }
            _ => None,
        }
    }

    /// Why a grid asked for in this shape and size cannot be symmetric this way, if it cannot.
    pub(crate) fn size_refusal(self, shape: UnitShape, rows: usize, cols: usize) -> Option<SymmetryRefusal> {
        let (rows, cols) = laid_out(shape, rows, cols);
        (self != Self::None)
            .then(|| Halves::of(self, shape, rows, cols).err())
            .flatten()
    }

    /// Where a generation starts unless told otherwise: about the middle of the first half, so that the farthest cell
    /// is on the other. None without symmetry, or where there can be none.
    pub(crate) fn start_cell(self, maze: &Maze) -> Option<Node> {
        if self == Self::None {
            return None;
        }
        let halves = Halves::of(self, maze.unit_shape, maze.rows(), maze.cols()).ok()?;
        maze.factory().at(halves.start / maze.cols(), halves.start % maze.cols())
    }

    /// Takes the cells without a match out of a blank grid: at the rim, where the rows of most shapes end unevenly.
    pub(crate) fn trim(self, blank: &mut Maze) {
        let (rows, cols) = (blank.rows(), blank.cols());
        if self == Self::None || !Self::allows(blank.wrap(), blank.floors(), 0, false) {
            return;
        }
        if let Ok(halves) = Halves::of(self, blank.unit_shape, rows, cols) {
            for cell in (0..rows * cols).filter(|&cell| halves.side[cell] == Side::Out) {
                blank.data[cell / cols][cell % cols] = VOID;
            }
        }
    }
}

/// Whether the drawing of a grid has halves, whatever [`Symmetry::shape_refusal`] says of its shape.
pub(crate) fn has_halves(symmetry: Symmetry, shape: UnitShape, rows: usize, cols: usize) -> bool {
    let (rows, cols) = laid_out(shape, rows, cols);
    Halves::drawn(symmetry, shape, rows, cols).is_ok()
}

/// The first half of a grid before anything is made on it.
#[cfg(test)]
pub(super) fn half_of(shape: UnitShape, symmetry: Symmetry, rows: usize, cols: usize) -> Option<Maze> {
    let (rows, cols) = laid_out(shape, rows, cols);
    let halves = Halves::of(symmetry, shape, rows, cols).ok()?;
    Some(halves.blank.clone())
}

/// Which side of the line a cell is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    First,
    Line,
    Second,
    /// Outside the grid, or trimmed.
    Out,
}

/// A doorway through the line.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Doorway {
    /// The cell of the first half beside it.
    beside: usize,
    /// Its cells from there to the middle; their matches lead on from it.
    way: Vec<usize>,
}

/// How a grid falls into two halves and the line between them. Cells are numbered row by row.
#[derive(Debug)]
struct Halves {
    shape: UnitShape,
    rows: usize,
    cols: usize,
    /// The match of each cell; its own number for one outside.
    twin: Vec<usize>,
    side: Vec<Side>,
    /// Steps from a cell of the first half to a place a doorway can go through; 0 for other cells.
    near: Vec<usize>,
    /// The first half before anything is made on it. A cell has the same row and column as in the grid.
    blank: Maze,
    /// Whether the doorway is part of the first half while the maze is finished. It must be where one of its cells may
    /// touch several of the half; a square one touches one, and its half stays a whole grid, as rooms need.
    joined: bool,
    /// The doorway of a half turn, which is about its middle.
    door: Option<Doorway>,
    start: usize,
}

/// The cells of the largest group that `inside` holds of cells that touch, and that touch it from one of `from`.
fn largest(links: &[Vec<usize>], from: &[usize], inside: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut seen = vec![false; links.len()];
    let mut best = vec![];
    for &first in from.iter().filter(|&&cell| inside(cell)) {
        if std::mem::replace(&mut seen[first], true) {
            continue;
        }
        let (mut group, mut at) = (vec![first], 0);
        while let Some(&cell) = group.get(at) {
            at += 1;
            for &next in &links[cell] {
                if inside(next) && !std::mem::replace(&mut seen[next], true) {
                    group.push(next);
                }
            }
        }
        if group.len() > best.len() {
            best = group;
        }
    }
    best
}

impl Halves {
    /// The halves of a grid laid out with this many rows and columns, or why it has none. The last few are kept, since
    /// the window asks on every frame.
    fn of(symmetry: Symmetry, shape: UnitShape, rows: usize, cols: usize) -> Result<Rc<Self>, SymmetryRefusal> {
        if let Some(refusal) = symmetry.shape_refusal(shape) {
            return Err(refusal);
        }
        let halves = memo!(
            (symmetry, shape, rows, cols) => if shape == UnitShape::Square {
                Self::square(symmetry, rows, cols)
            } else {
                Self::drawn(symmetry, shape, rows, cols)
            }.map(Rc::new);
            (Symmetry, UnitShape, usize, usize) => Result<Rc<Halves>, SymmetryRefusal>
        );
        (*halves).clone()
    }

    /// The halves of a square grid, which are whole grids themselves.
    fn square(symmetry: Symmetry, rows: usize, cols: usize) -> Result<Self, SymmetryRefusal> {
        let odd = |side: usize| !side.is_multiple_of(2);
        let turned = symmetry == Symmetry::HalfTurn;
        if turned && !odd(rows) && !odd(cols) {
            return Err(SymmetryRefusal::EvenSides);
        }
        // The doorway of a half turn is in the middle of the line, so the line is of odd length. It runs from top to
        // bottom if it can.
        let upright = !turned || (odd(rows) && cols >= 3);
        let (across, along) = if upright { (cols, rows) } else { (rows, cols) };
        if across < 3 || along == 0 || (turned && !odd(along)) {
            return Err(SymmetryRefusal::TooSmall);
        }
        let depth = (across - 1) / 2;
        let cell = |deep: usize, along: usize| if upright { along * cols + deep } else { deep * cols + along };
        let deep = |at: usize| if upright { at % cols } else { at / cols };
        let twin = |at: usize| {
            let (row, col) = (at / cols, cols - 1 - at % cols);
            (if turned { rows - 1 - row } else { row }) * cols + col
        };
        let side = |at: usize| match deep(at) {
            deep if deep < depth => Side::First,
            deep if deep < across - depth => Side::Line,
            _ => Side::Second,
        };
        let last = depth - 1;
        let (high, wide) = if upright { (rows, depth) } else { (depth, cols) };
        Ok(Self {
            shape: UnitShape::Square,
            rows,
            cols,
            twin: (0..rows * cols).map(twin).collect(),
            side: (0..rows * cols).map(side).collect(),
            near: (0..rows * cols).map(|at| depth.saturating_sub(deep(at))).collect(),
            blank: Maze::new(UnitShape::Square, high, wide, BLOCK),
            joined: false,
            door: turned.then(|| Doorway {
                beside: cell(last, along / 2),
                way: vec![cell(depth, along / 2)],
            }),
            // An even number of cells from the line, so that generators on rooms have a room beside it.
            start: cell(last - ((last - depth / 2) & !1), along / 2),
        })
    }

    /// The halves of a grid of any other shape, by how its cells are drawn.
    fn drawn(symmetry: Symmetry, shape: UnitShape, rows: usize, cols: usize) -> Result<Self, SymmetryRefusal> {
        let turned = symmetry == Symmetry::HalfTurn;
        let grid = laid_blank(shape, rows, cols, 1.0);
        let flip = if turned { Flip::HalfTurn } else { Flip::Mirror };
        let twins = Twins::of(&grid, flip).ok_or(SymmetryRefusal::TooSmall)?;
        let live = grid.data.iter().flatten().filter(|&&cell| cell != VOID).count();
        let matched = twins.twin.iter().flatten().count();
        if 4 * matched < 3 * live {
            return Err(SymmetryRefusal::TooSmall);
        }
        // A half turn can be cut from top to bottom or from side to side; the cut that leaves more is taken.
        let cuts = if turned { &[true, false][..] } else { &[true][..] };
        let halves = cuts
            .iter()
            .filter_map(|&upright| Self::cut(&grid, &twins, turned, upright))
            .reduce(|best, other| if other.size() > best.size() { other } else { best })
            .ok_or(SymmetryRefusal::TooSmall)?;
        if 4 * halves.size() < live {
            Err(SymmetryRefusal::TooSmall)
        } else {
            Ok(halves)
        }
    }

    /// Cells of the first half.
    fn size(&self) -> usize {
        self.side.iter().filter(|&&side| side == Side::First).count()
    }

    /// Cuts `grid` in two along a line through the middle, `upright` or level.
    fn cut(grid: &Maze, twins: &Twins, turned: bool, upright: bool) -> Option<Self> {
        let (rows, cols, links) = (grid.rows(), grid.cols(), &twins.links);
        let cells = || (0..rows * cols).filter_map(|cell| twins.twin[cell].map(|twin| (cell, twin)));
        let mut side = vec![Side::Out; rows * cols];
        for (cell, _) in cells() {
            let (across, down) = twins.side[cell];
            side[cell] = match if upright { across } else { down } {
                -1 => Side::First,
                0 => Side::Line,
                _ => Side::Second,
            };
        }
        let wall_up = |side: &mut Vec<Side>, cell: usize| {
            for cell in [Some(cell), twins.twin[cell]].into_iter().flatten() {
                side[cell] = Side::Line;
            }
        };
        // No cell of one half may touch the other.
        let uncut = side.clone();
        for (cell, _) in cells().filter(|&(cell, _)| uncut[cell] == Side::First) {
            if links[cell].iter().any(|&next| uncut[next] == Side::Second) {
                wall_up(&mut side, cell);
            }
        }

        let door = if turned { Some(Self::middle_doorway(twins, &side)?) } else { None };
        // A doorway cell and its match must not both touch one half: that would be a second way round.
        for &cell in door.iter().flat_map(|door| &door.way) {
            let twin = twins.twin[cell]?;
            for &next in links[twin].iter().filter(|_| twin != cell) {
                if side[next] == Side::First {
                    wall_up(&mut side, next);
                }
            }
        }
        let beside: Vec<usize> = match &door {
            Some(door) => vec![door.beside],
            None => cells()
                .map(|(cell, _)| cell)
                .filter(|&cell| {
                    side[cell] == Side::First
                        && links[cell]
                            .iter()
                            .any(|&next| side[next] == Side::Line && leads_on(twins, next))
                })
                .collect(),
        };
        let half = largest(links, &beside, |cell| side[cell] == Side::First);
        let mut near = vec![0; rows * cols];
        for &cell in &half {
            near[cell] = usize::MAX;
        }
        // Pockets the line cuts off are walls too.
        for (cell, _) in cells() {
            if side[cell] == Side::First && near[cell] == 0 {
                wall_up(&mut side, cell);
            }
        }
        let mut queue: VecDeque<usize> = beside.into_iter().filter(|&cell| near[cell] > 0).collect();
        queue.iter().for_each(|&cell| near[cell] = 1);
        while let Some(cell) = queue.pop_front() {
            for &next in &links[cell] {
                if near[next] == usize::MAX {
                    near[next] = near[cell] + 1;
                    queue.push_back(next);
                }
            }
        }
        let mut blank = Maze::new_void(grid.unit_shape, rows, cols);
        half.iter().for_each(|&cell| blank.data[cell / cols][cell % cols] = BLOCK);
        let start = Self::middle_of(grid, &half, twins, &side)?;
        Some(Self {
            shape: grid.unit_shape,
            rows,
            cols,
            twin: twins.twin.iter().enumerate().map(|(cell, twin)| twin.unwrap_or(cell)).collect(),
            side,
            near,
            blank,
            joined: true,
            door,
            start,
        })
    }

    /// The shortest doorway about the middle of a half turn: from a cell that stays where it is, or one of two that
    /// touch and change places, along the line to the first half, without closing a loop with its match.
    fn middle_doorway(twins: &Twins, side: &[Side]) -> Option<Doorway> {
        let links = &twins.links;
        let twin = |cell: usize| twins.twin[cell].unwrap_or(cell);
        let clear = |way: &[usize]| {
            let mut cells: Vec<usize> = way.iter().flat_map(|&cell| [cell, twin(cell)]).collect();
            cells.sort_unstable();
            cells.dedup();
            let ends: usize = cells
                .iter()
                .map(|&cell| links[cell].iter().filter(|next| cells.contains(next)).count())
                .sum();
            ends / 2 + 1 == cells.len()
        };
        let mut ways: Vec<Vec<usize>> = (0..side.len())
            .filter(|&cell| side[cell] == Side::Line && leads_on(twins, cell))
            .map(|cell| vec![cell])
            .collect();
        for _ in 0..LONGEST_DOORWAY {
            for way in &ways {
                let (end, middle) = (*way.last()?, way[0]);
                let beside = links[end].iter().copied().find(|&next| {
                    // Not one the match of a doorway cell touches, as it is to be walled up.
                    side[next] == Side::First
                        && !way.iter().any(|&cell| twin(cell) != cell && links[twin(cell)].contains(&next))
                });
                if let Some(beside) = beside {
                    let way: Vec<usize> = way.iter().rev().copied().collect();
                    debug_assert_eq!(way.last(), Some(&middle));
                    return Some(Doorway { beside, way });
                }
            }
            let mut longer = vec![];
            for way in &ways {
                for &next in &links[*way.last()?] {
                    if side[next] == Side::Line && !way.contains(&next) {
                        longer.push(way.iter().copied().chain([next]).collect::<Vec<_>>());
                    }
                }
            }
            longer.retain(|way| clear(way));
            ways = longer;
        }
        None
    }

    /// The cell of `half` nearest its middle, one with all its neighbours if there is one: some generators need that.
    fn middle_of(grid: &Maze, half: &[usize], twins: &Twins, side: &[Side]) -> Option<usize> {
        let count = half.len().max(1) as f32;
        let sum = half.iter().fold((0.0, 0.0), |sum, &cell| {
            let (x, y) = twins.centres[cell];
            (sum.0 + x / count, sum.1 + y / count)
        });
        let factory = grid.factory();
        let inner = |cell: usize| {
            let node = factory.at(cell / grid.cols(), cell % grid.cols());
            let links = &twins.links[cell];
            links.iter().all(|&next| side[next] == Side::First)
                && node.is_some_and(|node| links.len() == grid.unit_shape.sides(node))
        };
        let mut cells = half.to_vec();
        cells.sort_unstable();
        let mut best: Option<(bool, f32, usize)> = None;
        for cell in cells {
            let (x, y) = twins.centres[cell];
            let (inner, away) = (inner(cell), (x - sum.0).hypot(y - sum.1));
            // Cells as near as each other are taken by number, whatever the rounding.
            let better = |&(was_inner, least, _): &(bool, f32, usize)| {
                (inner && !was_inner) || (inner == was_inner && away + 0.1 < least)
            };
            if best.as_ref().is_none_or(better) {
                best = Some((inner, away, cell));
            }
        }
        best.map(|(_, _, cell)| cell)
    }

    fn neighbours(&self, cell: usize) -> impl Iterator<Item = usize> {
        NodeFactory::new(self.rows, self.cols)
            .at(cell / self.cols, cell % self.cols)
            .into_iter()
            .flat_map(|node| node.neighbours_iter(&self.shape))
            .map(|next| next.row * self.cols + next.col)
    }

    /// The doorway through this cell of the line, if one can go there: it, or it and its match, join the halves.
    fn doorway_at(&self, cell: usize) -> Option<Doorway> {
        let twin = self.twin[cell];
        if self.side[cell] != Side::Line || (twin != cell && !self.neighbours(cell).any(|next| next == twin)) {
            return None;
        }
        [cell, twin].into_iter().find_map(|cell| {
            let beside = self.neighbours(cell).find(|&next| self.near[next] == 1)?;
            Some(Doorway { beside, way: vec![cell] })
        })
    }

    /// Whether two ends in the first half and the doorway all touch each other, which closes a loop.
    fn crowded(&self, door: &Doorway, one: usize, other: usize) -> bool {
        let touch = |a: usize, b: usize| self.neighbours(a).any(|next| next == b);
        touch(one, other) && door.way.iter().any(|&cell| touch(cell, one) && touch(cell, other))
    }

    /// The doorway nearest `cell` of the first half.
    fn doorway_by(&self, mut cell: usize) -> Option<Doorway> {
        while self.near[cell] > 1 {
            cell = self.neighbours(cell).find(|&next| self.near[next] + 1 == self.near[cell])?;
        }
        let way = self.neighbours(cell).find(|&next| self.doorway_at(next).is_some())?;
        Some(Doorway { beside: cell, way: vec![way] })
    }
}

/// Whether a cell of the line is its own match or touches it, so that a doorway there leads to the other half.
fn leads_on(twins: &Twins, cell: usize) -> bool {
    twins.twin[cell].is_some_and(|twin| twin == cell || twins.links[cell].contains(&twin))
}

/// The most cells a doorway has on each side of the middle.
const LONGEST_DOORWAY: usize = 4;

/// How a grid folds onto its first half.
#[derive(Debug, Clone)]
pub(super) struct Fold {
    halves: Rc<Halves>,
    /// Where the doorway is, when the turn or an end settles it.
    door: Option<Doorway>,
}

impl Fold {
    /// The fold for making a maze on `maze` from these ends, or why it cannot be made.
    pub(super) fn of(
        maze: &Maze,
        options: &GenerateOptions,
        sources: &[Node],
        destination: Option<Node>,
    ) -> Result<Self, SymmetryRefusal> {
        if !Symmetry::allows(maze.wrap(), maze.floors(), options.weave, false) {
            return Err(SymmetryRefusal::NotPlain);
        }
        let halves = Halves::of(options.symmetry, maze.unit_shape, maze.rows(), maze.cols())?;
        let cells = maze.data.iter().flatten().zip(&halves.side);
        if cells.into_iter().any(|(&cell, &side)| cell == VOID && side != Side::Out) {
            return Err(SymmetryRefusal::NotPlain);
        }
        let mut door = halves.door.clone();
        // An end on the line is open only as the doorway, and there is one.
        for &end in sources.iter().chain(&destination) {
            let end = end.row * halves.cols + end.col;
            match halves.side[end] {
                Side::First | Side::Second => continue,
                Side::Line => {}
                Side::Out => return Err(SymmetryRefusal::EndOnLine),
            }
            let door = match &door {
                Some(door) => door,
                None => door.insert(halves.doorway_at(end).ok_or(SymmetryRefusal::EndOnLine)?),
            };
            if !door.way.iter().any(|&cell| cell == end || halves.twin[cell] == end) {
                return Err(SymmetryRefusal::EndOnLine);
            }
        }
        if let Some(reason) = options.generator.refusal(&halves.blank, sources.len()) {
            return Err(SymmetryRefusal::Half(reason));
        }
        let fold = Self { halves, door };
        if let (Some(door), Some(&source), Some(goal)) = (&fold.door, sources.first(), destination) {
            let on_one_side = |node: Node| (fold.side(node) != Side::Line).then(|| fold.folded_cell(node));
            if let (Some(source), Some(goal)) = (on_one_side(source), on_one_side(goal))
                && fold.halves.crowded(door, source, goal)
            {
                return Err(SymmetryRefusal::EndOnLine);
            }
        }
        Ok(fold)
    }

    /// The number of a cell, in the grid or in the first half.
    fn cell(&self, node: Node) -> usize {
        node.row * self.halves.cols + node.col
    }

    fn node(&self, maze: &Maze, cell: usize) -> Node {
        let place = (cell / self.halves.cols, cell % self.halves.cols);
        maze.factory().at(place.0, place.1).expect("a cell of the grid or its half")
    }

    fn side(&self, node: Node) -> Side {
        self.halves.side[self.cell(node)]
    }

    /// Whether a cell is past the middle.
    fn is_past(&self, node: Node) -> bool {
        let cell = self.cell(node);
        match self.halves.side[cell] {
            Side::Line => self.halves.twin[cell] < cell,
            side => side == Side::Second,
        }
    }

    /// The cell of the first half a cell of the grid stands for; for one on the line, the cell beside it.
    fn folded(&self, half: &Maze, node: Node) -> Node {
        self.node(half, self.folded_cell(node))
    }

    fn folded_cell(&self, node: Node) -> usize {
        let cell = self.cell(node);
        match (self.halves.side[cell], &self.door) {
            (Side::Second, _) => self.halves.twin[cell],
            (Side::Line, Some(door)) => door.beside,
            _ => cell,
        }
    }

    /// The step of a run on the first half as both halves take it. The walker is followed in the first.
    fn both(&self, maze: &Maze, step: Trace) -> Trace {
        let one = |node: Node| self.node(maze, self.cell(node));
        let two = |node: Node| [one(node), self.node(maze, self.halves.twin[self.cell(node)])];
        Trace {
            root: one(step.root),
            head: one(step.head),
            removed: step.removed.into_iter().flat_map(two).collect(),
            shown: step
                .shown
                .into_iter()
                .flat_map(|(node, rank)| two(node).map(|node| (node, rank)))
                .collect(),
            blocked: step.blocked.into_iter().flat_map(two).collect(),
            phase: step.phase,
        }
    }

    /// The doorway: where it must be, or beside any of the cells the maze from `first` has nearest the line, if both
    /// ends in the half leave it room.
    fn doorway(&self, half: &Maze, random: &mut Random, first: Node, target: Option<Node>) -> Doorway {
        if let Some(door) = &self.door {
            return door.clone();
        }
        let near = |node: Node| self.halves.near[self.cell(node)];
        let reached: Vec<Node> = distances(half, first)
            .iter()
            .enumerate()
            .filter(|(_, distance)| distance.is_some())
            .filter_map(|(index, _)| half.factory().at(index / half.cols(), index % half.cols()))
            .collect();
        let nearest = reached.iter().map(|&node| near(node)).min();
        let leads = |node: Node| self.halves.doorway_by(self.cell(node));
        let mut beside: Vec<Node> = reached.into_iter().filter(|&node| Some(near(node)) == nearest).collect();
        if let Some(target) =
            target.filter(|&target| first.neighbours_iter(&half.unit_shape).any(|next| next == target))
        {
            let (one, other) = (self.cell(first), self.cell(target));
            beside.retain(|&node| leads(node).is_some_and(|door| !self.halves.crowded(&door, one, other)));
        }
        // One that touches a single open cell closes no loop, which would cost a branch.
        let single = |&node: &Node| {
            let open = |cell: usize| {
                half.factory()
                    .at(cell / self.halves.cols, cell % self.halves.cols)
                    .is_some_and(|node| half[node] == OPEN)
            };
            leads(node).is_some_and(|door| self.halves.neighbours(door.way[0]).filter(|&next| open(next)).count() == 1)
        };
        let clear: Vec<Node> = beside.iter().copied().filter(single).collect();
        if !clear.is_empty() {
            beside = clear;
        }
        let from = if beside.is_empty() { first } else { beside[random.below(beside.len())] };
        self.halves
            .doorway_by(self.cell(from))
            .expect("every cell of a half leads to the line")
    }

    /// Adds the doorway to the first half if it is part of it, and returns the cell the rest of the half is to reach.
    fn admit(&self, half: &mut Maze, door: &Doorway) -> Node {
        let mut end = self.node(half, door.beside);
        for &cell in door.way.iter().filter(|_| self.halves.joined) {
            end = self.node(half, cell);
            half[end] = BLOCK;
        }
        end
    }

    /// The stretches of a route from `source` to `goal`, as ends in the first half: one on a single side, or from each
    /// end to `door`. The routes of the maze are those of its stretches multiplied.
    fn stretches(&self, half: &Maze, source: Node, goal: Node, door: Node) -> Vec<(Node, Node)> {
        let (from, to) = (self.side(source), self.side(goal));
        let stretches = if from == to && from != Side::Line {
            vec![(self.folded(half, source), self.folded(half, goal))]
        } else {
            [(from, source), (to, goal)]
                .into_iter()
                .filter(|&(side, _)| side != Side::Line)
                .map(|(_, end)| (self.folded(half, end), door))
                .collect()
        };
        stretches.into_iter().filter(|(a, b)| a != b).collect()
    }

    /// Copies `half` onto both halves of `maze`, walls up the line and opens the doorway. Returns the cells of the
    /// doorway.
    fn unfold(&self, maze: &mut Maze, half: &Maze, door: &Doorway) -> Vec<Node> {
        let (halves, cols) = (&self.halves, self.halves.cols);
        for (cell, side) in halves.side.iter().enumerate() {
            match side {
                Side::Line => maze.data[cell / cols][cell % cols] = BLOCK,
                Side::Out => maze.data[cell / cols][cell % cols] = VOID,
                Side::First | Side::Second => {}
            }
        }
        for row in 0..half.rows() {
            for col in (0..half.cols()).filter(|&col| half.data[row][col] != VOID) {
                for cell in [row * cols + col, halves.twin[row * cols + col]] {
                    let (r, c) = (cell / cols, cell % cols);
                    maze.data[r][c] = half.data[row][col];
                    maze.set_terrain(r, c, half.terrain(row, col));
                }
            }
        }
        let mut doorway: Vec<usize> = door.way.clone();
        doorway.extend(door.way.iter().rev().map(|&cell| halves.twin[cell]));
        doorway.dedup();
        let doorway: Vec<Node> = doorway.into_iter().map(|cell| self.node(maze, cell)).collect();
        doorway.iter().for_each(|&node| maze[node] = OPEN);
        doorway
    }
}

/// Loops and braiding on the first half; the notes count both.
fn add_loops(
    half: &mut Maze,
    random: &mut Random,
    options: &GenerateOptions,
    protected: &[Node],
    mut guard: Option<&mut RouteGuard>,
) -> Vec<String> {
    let guarded = guard.is_some();
    let loops = options.max_extra_cycles;
    let added = 2 * add_sparse_cycles(half, random, loops.div_ceil(2), protected, guard.as_deref_mut());
    let (wanted, removed) = braid(half, random, options.braid, protected, guard);
    loops_note(added, loops, guarded)
        .into_iter()
        .chain(braid_note(2 * removed, 2 * wanted, guarded))
        .collect()
}

/// Makes a symmetric maze, showing each step in both halves. The first half goes through every step a maze does before
/// it is copied, so what `options` ask for holds on both.
pub(super) async fn generate(
    maze: &mut Maze,
    fold: &Fold,
    sources: &[Node],
    destination: Option<Node>,
    options: GenerateOptions,
    steps: &Emitter,
) -> Outcome {
    let random = &mut Random::new(options.seed);
    let mut half = fold.halves.blank.clone();
    let mut roots: Vec<Node> = vec![];
    for &source in sources {
        let root = fold.folded(&half, source);
        if !roots.contains(&root) {
            roots.push(root);
        }
    }
    let (Some(&source), Some(&first)) = (sources.first(), roots.first()) else {
        return Outcome::default();
    };
    let mut target = destination.map(|node| fold.folded(&half, node));
    let heuristic = &options.heuristic.on_plane(&half);
    let shown: &Maze = maze;
    steps
        .relay(
            |step| fold.both(shown, step),
            async |steps: &Emitter| {
                let carving = Carving {
                    heuristic,
                    maze: &mut half,
                    random: &mut *random,
                    sources: &roots,
                    destination: target,
                    options,
                    steps,
                };
                (options.generator.row().run)(carving).await;
            },
        )
        .await;

    let doorway = fold.doorway(&half, random, first, target);
    let door = fold.admit(&mut half, &doorway);
    // An end on the line is the doorway itself from here on, not the cell beside it.
    let first = if fold.side(source) == Side::Line { door } else { first };
    target = target.filter(|_| destination.is_some_and(|goal| fold.side(goal) != Side::Line));
    let mut goal = destination;
    let mut notes = vec![];
    if let Routes::UpTo(limit) = options.routes {
        let others: Vec<Node> = [door].into_iter().chain(target).collect();
        one_tree(&mut half, first, &others);
        if goal.is_none() {
            // The cell farthest from the doorway, on the side the start is not.
            let farthest = farthest_from(&half, door).unwrap_or(door);
            let cell = fold.cell(farthest);
            let cell = if fold.is_past(source) { cell } else { fold.halves.twin[cell] };
            goal = Some(fold.node(maze, cell));
            target = Some(farthest);
        }
        let protected: Vec<Node> = [first, door].into_iter().chain(target).collect();
        let stretches = goal.map_or(vec![], |goal| fold.stretches(&half, source, goal, door));
        thin(&mut half, random, options.sparse, &protected);
        let limit = usize::from(limit);
        add_routes(&mut half, random, &stretches, limit);
        if options.max_extra_cycles > 0 || options.braid > 0 {
            if let Some(mut guard) = RouteGuard::over(&half, &stretches, limit + 1) {
                notes = add_loops(&mut half, random, &options, &protected, Some(&mut guard));
            } else {
                notes.push(TOO_MANY_ROUTES.to_owned());
            }
        }
    } else {
        // Loops a generator makes stay, as they do without symmetry.
        let others: Vec<Node> = [door].into_iter().chain(target).collect();
        if options.generator.row().loops {
            for &end in &others {
                join(&mut half, first, end);
            }
        } else {
            one_tree(&mut half, first, &others);
        }
        let protected: Vec<Node> = [first, door].into_iter().chain(target).collect();
        notes = add_loops(&mut half, random, &options, &protected, None);
        thin(&mut half, random, options.sparse, &protected);
    }
    scatter_terrain(&mut half, options.seed, options.terrain);
    for node in fold.unfold(maze, &half, &doorway) {
        steps.emit_cell(node).await;
    }
    Outcome { goal, notes }
}

/// Adds routes to the first half while the whole maze has at most `limit`, starting from one.
fn add_routes(half: &mut Maze, random: &mut Random, stretches: &[(Node, Node)], limit: usize) {
    let Some(&(from, to)) = stretches.first() else { return };
    for share in (2..=limit).rev() {
        let mut tried = half.clone();
        up_to_routes(&mut tried, random, from, to, share);
        let routes: usize = stretches
            .iter()
            .map(|&(from, to)| count_routes(&tried, from, to, limit + 1))
            .product();
        if routes <= limit {
            *half = tried;
            return;
        }
    }
}
