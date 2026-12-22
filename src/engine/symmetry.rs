//! Symmetric mazes. One half is made as a maze of its own and copied across a line of wall, then one doorway opened in
//! the line joins the two. Two trees and one link are a tree again, so a maze without loops keeps none, whatever the
//! generator.
//!
//! The line is one cell thick across an odd side and two across an even one. A half turn maps only the middle of the
//! grid to itself, so its doorway is always there; when both sides are even the middle is a corner of four cells, which
//! no doorway without a loop fits.

use crate::engine::catalog::Carving;
use crate::engine::dispatch::{
    GenerateOptions, Outcome, Routes, TOO_MANY_ROUTES, braid_note, loops_note, scatter_terrain,
};
use crate::engine::farthest_from;
use crate::engine::reach::distances;
use crate::maze::cycles::{RouteGuard, add_sparse_cycles, braid, count_routes, join, one_tree, thin, up_to_routes};
use crate::maze::random::Random;
use crate::maze::steps::Emitter;
use crate::maze::{BLOCK, Maze, Node, OPEN, Trace, UnitShape, VOID, Wrap};
use clap::ValueEnum;
use std::fmt::{Display, Formatter};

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
    /// Not a whole, flat square grid of one floor, or it is to be woven.
    NotPlain,
    /// No room for two halves and the line between them.
    TooSmall,
    /// A half turn of a grid with both sides even.
    EvenSides,
    /// An end on the middle line, where the doorway is not.
    EndOnLine,
    /// The generator cannot work on half of the grid.
    Half(&'static str),
}

impl Symmetry {
    /// Whether a maze of these settings can be symmetric at all, whatever its size.
    pub(crate) fn allows(shape: UnitShape, wrap: Wrap, floors: usize, weave: u8, cut: bool) -> bool {
        shape == UnitShape::Square && wrap == Wrap::None && floors <= 1 && weave == 0 && !cut
    }

    /// Why a grid of this size cannot be symmetric this way, if it cannot.
    pub(crate) fn size_refusal(self, rows: usize, cols: usize) -> Option<SymmetryRefusal> {
        (self != Self::None).then(|| Fold::sized(self, rows, cols).err()).flatten()
    }

    /// Where a generation starts unless told otherwise: about the middle of the first half, so that the farthest cell
    /// is on the other. None without symmetry, or where there can be none.
    pub(crate) fn start_cell(self, maze: &Maze) -> Option<Node> {
        if self == Self::None {
            return None;
        }
        let fold = Fold::sized(self, maze.rows(), maze.cols()).ok()?;
        let last = fold.depth - 1;
        // An even number of cells from the line, so that generators on rooms have a room beside it.
        let deep = last - ((last - fold.depth / 2) & !1);
        let (row, col) = fold.cell(deep, fold.breadth() / 2);
        maze.factory().at(row, col)
    }
}

/// Which side of the line a cell is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    First,
    Line,
    Second,
}

/// How a grid folds onto its first half. A cell of the first half has the same row and column in both.
#[derive(Debug, Clone, Copy)]
pub(super) struct Fold {
    symmetry: Symmetry,
    rows: usize,
    cols: usize,
    /// Whether the line runs from top to bottom, with a half on its left and right; else the halves are above and below.
    upright: bool,
    /// Cells from the edge to the line.
    depth: usize,
    /// How far along the line the doorway is, when the turn or an end settles it.
    door: Option<usize>,
}

impl Fold {
    /// The fold of a grid of this size.
    fn sized(symmetry: Symmetry, rows: usize, cols: usize) -> Result<Self, SymmetryRefusal> {
        let odd = |side: usize| !side.is_multiple_of(2);
        let turned = symmetry == Symmetry::HalfTurn;
        if turned && !odd(rows) && !odd(cols) {
            return Err(SymmetryRefusal::EvenSides);
        }
        // The doorway of a half turn is in the middle of the line, so the line is of odd length.
        let upright = !turned || (odd(rows) && cols >= 3);
        let (across, along) = if upright { (cols, rows) } else { (rows, cols) };
        if across < 3 || along == 0 || (turned && !odd(along)) {
            return Err(SymmetryRefusal::TooSmall);
        }
        Ok(Self {
            symmetry,
            rows,
            cols,
            upright,
            depth: (across - 1) / 2,
            door: turned.then_some(along / 2),
        })
    }

    /// The fold for making a maze on `maze` from these ends, or why it cannot be made.
    pub(super) fn of(
        maze: &Maze,
        options: &GenerateOptions,
        sources: &[Node],
        destination: Option<Node>,
    ) -> Result<Self, SymmetryRefusal> {
        let cut = maze.data.iter().flatten().any(|&cell| cell == VOID);
        if !Symmetry::allows(maze.unit_shape, maze.wrap(), maze.floors(), options.weave, cut) {
            return Err(SymmetryRefusal::NotPlain);
        }
        let mut fold = Self::sized(options.symmetry, maze.rows(), maze.cols())?;
        // An end on the line is open only as the doorway, and there is one.
        for &end in sources.iter().chain(&destination) {
            let (_, along) = fold.place(end);
            if fold.side(end) == Side::Line && *fold.door.get_or_insert(along) != along {
                return Err(SymmetryRefusal::EndOnLine);
            }
        }
        match options.generator.refusal(&fold.blank(), sources.len()) {
            Some(reason) => Err(SymmetryRefusal::Half(reason)),
            None => Ok(fold),
        }
    }

    /// A blank first half.
    fn blank(&self) -> Maze {
        let (rows, cols) = self.cell(self.depth, self.breadth());
        Maze::new(UnitShape::Square, rows, cols, BLOCK)
    }

    /// The length of the line.
    fn breadth(&self) -> usize {
        if self.upright { self.rows } else { self.cols }
    }

    /// Cells from edge to edge across the line.
    fn width(&self) -> usize {
        if self.upright { self.cols } else { self.rows }
    }

    /// The row and column of the cell `deep` cells from the first edge and `along` the line.
    fn cell(&self, deep: usize, along: usize) -> (usize, usize) {
        if self.upright { (along, deep) } else { (deep, along) }
    }

    /// How deep and how far along the line a cell is.
    fn place(&self, node: Node) -> (usize, usize) {
        if self.upright { (node.col, node.row) } else { (node.row, node.col) }
    }

    fn side(&self, node: Node) -> Side {
        let (deep, _) = self.place(node);
        if deep < self.depth {
            Side::First
        } else if deep < self.width() - self.depth {
            Side::Line
        } else {
            Side::Second
        }
    }

    /// The cell that matches this one.
    fn twin(&self, (row, col): (usize, usize)) -> (usize, usize) {
        let col = self.cols - 1 - col;
        match self.symmetry {
            Symmetry::HalfTurn => (self.rows - 1 - row, col),
            _ => (row, col),
        }
    }

    /// The cell of the first half a cell of the grid stands for; for one on the line, the cell beside it.
    fn folded(&self, half: &Maze, node: Node) -> Node {
        let (row, col) = match self.side(node) {
            Side::First => (node.row, node.col),
            Side::Line => self.cell(self.depth - 1, self.place(node).1),
            Side::Second => self.twin((node.row, node.col)),
        };
        half.factory().at(row, col).expect("the fold ends in the first half")
    }

    /// The step of a run on the first half as both halves take it. The walker is followed in the first.
    fn both(&self, maze: &Maze, step: Trace) -> Trace {
        let factory = maze.factory();
        let at = |(row, col)| factory.at(row, col).expect("both halves are in the grid");
        let one = |node: Node| at((node.row, node.col));
        let two = |node: Node| [one(node), at(self.twin((node.row, node.col)))];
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

    /// How far along the line the doorway goes: where it must be, or beside any of the cells the maze from `first`
    /// has nearest the line.
    fn doorway(&self, half: &Maze, random: &mut Random, first: Node) -> usize {
        if let Some(door) = self.door {
            return door;
        }
        let reached: Vec<(usize, usize)> = distances(half, first)
            .iter()
            .enumerate()
            .filter(|(_, distance)| distance.is_some())
            .filter_map(|(index, _)| half.factory().at(index / half.cols(), index % half.cols()))
            .map(|node| self.place(node))
            .collect();
        let nearest = reached.iter().map(|&(deep, _)| deep).max();
        let beside: Vec<usize> = reached
            .iter()
            .filter(|&&(deep, _)| Some(deep) == nearest)
            .map(|&(_, along)| along)
            .collect();
        if beside.is_empty() {
            self.place(first).1
        } else {
            beside[random.below(beside.len())]
        }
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

    /// Copies `half` onto both halves of `maze`, walls up the line and opens the doorway beside `door`. Returns the
    /// cells of the doorway.
    fn unfold(&self, maze: &mut Maze, half: &Maze, door: Node) -> Vec<Node> {
        for row in 0..half.rows() {
            for col in 0..half.cols() {
                for (r, c) in [(row, col), self.twin((row, col))] {
                    maze.data[r][c] = half.data[row][col];
                    maze.set_terrain(r, c, half.terrain(row, col));
                }
            }
        }
        let line = self.depth..self.width() - self.depth;
        for deep in line.clone() {
            for along in 0..self.breadth() {
                let (row, col) = self.cell(deep, along);
                maze.data[row][col] = BLOCK;
            }
        }
        let factory = maze.factory();
        let (_, along) = self.place(door);
        let doorway: Vec<Node> = line
            .filter_map(|deep| {
                let (row, col) = self.cell(deep, along);
                factory.at(row, col)
            })
            .collect();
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
    let mut half = fold.blank();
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

    let along = fold.doorway(&half, random, first);
    let (row, col) = fold.cell(fold.depth - 1, along);
    let door = half.factory().at(row, col).expect("the doorway is beside the first half");
    let mut goal = destination;
    let mut notes = vec![];
    if let Routes::UpTo(limit) = options.routes {
        let others: Vec<Node> = [door].into_iter().chain(target).collect();
        one_tree(&mut half, first, &others);
        if goal.is_none() {
            // The cell farthest from the doorway, on the side the start is not.
            let farthest = farthest_from(&half, door).unwrap_or(door);
            let cell = (farthest.row, farthest.col);
            let near = 2 * fold.place(source).0 < fold.width();
            let (row, col) = if near { fold.twin(cell) } else { cell };
            goal = maze.factory().at(row, col);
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
        if options.generator.row().loops {
            join(&mut half, first, door);
        } else {
            one_tree(&mut half, first, &[door]);
        }
        let protected: Vec<Node> = [first, door].into_iter().chain(target).collect();
        notes = add_loops(&mut half, random, &options, &protected, None);
        thin(&mut half, random, options.sparse, &protected);
    }
    scatter_terrain(&mut half, options.seed, options.terrain);
    for node in fold.unfold(maze, &half, door) {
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
