//! Labyrinths: one path with no junctions, from the edge to the centre, laid out the way
//! historic labyrinths are.
//!
//! A labyrinth is a set of circuits, rings around the centre numbered from the outside, and a
//! path that walks them in a fixed order. The path turns back from one circuit to another at
//! an axis: a line out from the centre. Each turn crosses the circuits between the two it
//! joins, so those circuits stop short of it: turns at one side of an axis nest inside each
//! other, and each sits one slot further from the axis than the turn around it.

use super::{Rooms, open_cells};
use crate::maze::circular::{angle_of, place_at_angle, ring_cells};
use crate::maze::helper::validate_node;
use crate::maze::random::Random;
use crate::maze::steps::{Algorithm, Emitter};
use crate::maze::{BLOCK, Maze, Node, OPEN, UnitShape, VOID};
use std::collections::{HashMap, VecDeque};

forms!(classical, classical_impl);
forms!(chartres, chartres_impl);
forms!(roman, roman_impl);

/// The labyrinths drawn from a design of circuits, with what they need of the grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Labyrinth {
    Classical,
    Chartres,
}

/// The fewest rings `classical` draws on: its 3-circuit form.
pub(super) const CLASSICAL_RINGS: usize = 7;
/// The fewest rings `chartres` draws on.
pub(super) const CHARTRES_RINGS: usize = 26;
/// The fewest rows and columns `classical` draws on a square grid, whatever the source.
pub(super) const CLASSICAL_SQUARE: (usize, usize) = (14, 18);

impl Labyrinth {
    /// Why this labyrinth cannot be drawn on `maze` from this many sources, if it cannot.
    pub(crate) fn refusal(self, maze: &Maze, sources: usize) -> Option<&'static str> {
        let shape = maze.unit_shape;
        match (self, shape) {
            (Self::Classical, UnitShape::Square | UnitShape::Circular) | (Self::Chartres, UnitShape::Circular) => {}
            (Self::Classical, _) => return Some("works on square and circular grids only"),
            (Self::Chartres, _) => return Some("works on circular grids only"),
        }
        let rows = maze.rows();
        let whole = if shape == UnitShape::Circular {
            rows > 0
                && maze.cols() == ring_cells(rows - 1)
                && (0..rows).all(|ring| maze.data[ring][..ring_cells(ring)].iter().all(|&cell| cell != VOID))
        } else {
            maze.data.iter().flatten().all(|&cell| cell != VOID)
        };
        if !whole {
            Some("needs a whole grid, without a mask")
        } else if sources > 1 {
            Some("takes a single source")
        } else if shape == UnitShape::Square && (rows < CLASSICAL_SQUARE.0 || maze.cols() < CLASSICAL_SQUARE.1) {
            Some("needs at least 14 rows and 18 columns")
        } else if shape == UnitShape::Circular && self == Self::Classical && rows < CLASSICAL_RINGS {
            Some("needs at least 7 rings")
        } else if shape == UnitShape::Circular && self == Self::Chartres && rows < CHARTRES_RINGS {
            Some("needs at least 26 rings")
        } else {
            None
        }
    }
}

/// Which side of an axis a turn is on: before it going clockwise, or after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    Before,
    After,
}

/// Where a stretch of circuit ends: at a side of an axis, in a slot counted out from the axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct End {
    axis: usize,
    side: Side,
    slot: usize,
}

/// One circuit walked from one turn to the next.
#[derive(Debug, Clone, Copy)]
struct Segment {
    circuit: usize,
    clockwise: bool,
    /// Carries on across an axis, so spans two sectors.
    crosses: bool,
    from: End,
    to: End,
}

/// A labyrinth as circuits and turns, before it is put on a grid.
#[derive(Debug)]
struct Design {
    /// Axes, evenly spaced from twelve o'clock; the sectors between them are numbered with the
    /// axis they start at.
    axes: usize,
    circuits: usize,
    /// The way in, from outside to the first circuit.
    entrance: End,
    segments: Vec<Segment>,
    /// The way from the last circuit to the centre.
    centre: End,
}

impl Design {
    /// A design from the circuits visited, each with its sector. The walk starts clockwise in
    /// sector 0. A visit in the same sector as the one before turns back; one in the next sector
    /// is the same circuit carried on across the axis.
    fn new(axes: usize, circuits: usize, visits: &[(usize, usize)]) -> Self {
        let mut turns: HashMap<(usize, Side), Vec<(usize, usize)>> = HashMap::new();
        let first = visits[0].0;
        turns.entry((0, Side::After)).or_default().push((0, first));
        // Segments as (circuit, clockwise, from, to), with the sides only.
        let mut spans = Vec::new();
        let (mut clockwise, mut from, mut crosses) = (true, (0, Side::After), false);
        for (index, &(circuit, sector)) in visits.iter().enumerate() {
            let to = if clockwise {
                ((sector + 1) % axes, Side::Before)
            } else {
                (sector, Side::After)
            };
            match visits.get(index + 1) {
                Some(&(next, next_sector)) if next_sector == sector => {
                    turns.entry(to).or_default().push((circuit, next));
                    spans.push((circuit, clockwise, crosses, from, to));
                    (from, crosses) = (to, false);
                    clockwise = !clockwise;
                }
                Some(&(next, next_sector)) => {
                    let ahead = (if clockwise { sector + 1 } else { sector + axes - 1 }) % axes;
                    assert!(next == circuit && next_sector == ahead, "a visit carries on into the next sector");
                    crosses = true;
                }
                None => {
                    turns.entry(to).or_default().push((circuit, circuits + 1));
                    spans.push((circuit, clockwise, crosses, from, to));
                }
            }
        }
        // A turn's slot: one more than the turns around it at that side of the axis.
        let slot = |(axis, side): (usize, Side), circuit: usize| {
            let here = &turns[&(axis, side)];
            let &(a, b) = here
                .iter()
                .find(|&&(a, b)| a == circuit || b == circuit)
                .expect("the turn exists");
            let (low, high) = (a.min(b), a.max(b));
            let around = here.iter().filter(|&&(c, d)| c.min(d) < low && c.max(d) > high).count();
            End { axis, side, slot: around + 1 }
        };
        let segments: Vec<Segment> = spans
            .iter()
            .map(|&(circuit, clockwise, crosses, from, to)| Segment {
                circuit,
                clockwise,
                crosses,
                from: slot(from, circuit),
                to: slot(to, circuit),
            })
            .collect();
        let last = *segments.last().expect("a labyrinth has a circuit");
        Self {
            axes,
            circuits,
            entrance: slot((0, Side::After), 0),
            centre: slot((last.to.axis, last.to.side), circuits + 1),
            segments,
        }
    }

    /// The classical labyrinth of `circuits` circuits, a number 4k+3, drawn from its seed. For 7
    /// the walk is 3 2 1 4 7 6 5: in from the middle circuit to the outside, across to the
    /// innermost, and out again to the one beside the middle.
    fn classical(circuits: usize) -> Self {
        let middle = circuits / 2;
        let order = (1..=middle).rev().chain([middle + 1]).chain((middle + 2..=circuits).rev());
        Self::new(1, circuits, &order.map(|circuit| (circuit, 0)).collect::<Vec<_>>())
    }

    /// A labyrinth in the manner of Chartres: 11 circuits in four quarters, the way in at the
    /// fifth, each quarter walking every circuit once and carrying one on into the next. This is
    /// not the cathedral's own path.
    fn chartres() -> Self {
        const QUARTERS: [[usize; 11]; 4] = [
            [5, 6, 7, 8, 9, 10, 11, 4, 3, 2, 1],
            [1, 2, 3, 4, 11, 10, 9, 8, 7, 6, 5],
            [5, 4, 3, 2, 1, 6, 7, 8, 9, 10, 11],
            [11, 10, 9, 8, 1, 2, 3, 4, 5, 6, 7],
        ];
        let visits: Vec<(usize, usize)> = QUARTERS
            .iter()
            .enumerate()
            .flat_map(|(sector, circuits)| circuits.iter().map(move |&circuit| (circuit, sector)))
            .collect();
        Self::new(4, 11, &visits)
    }

    /// The most slots a segment within one sector uses at its two ends together.
    fn deepest(&self) -> usize {
        let within = self.segments.iter().filter(|segment| !segment.crosses);
        within.map(|segment| segment.from.slot + segment.to.slot).max().unwrap_or(0)
    }

    /// The most slots out from an axis any turn takes.
    fn widest(&self) -> usize {
        self.segments
            .iter()
            .map(|segment| segment.from.slot.max(segment.to.slot))
            .max()
            .unwrap_or(0)
    }

    /// The innermost ring a circular grid can put this labyrinth around: its cells split evenly
    /// into the sectors, and each sector has room for the deepest turns at both ends.
    fn inner_ring(&self) -> usize {
        (1..)
            .find(|&ring| {
                let cells = ring_cells(ring);
                cells.is_multiple_of(self.axes) && cells / self.axes >= 2 * self.deepest()
            })
            .expect("rings widen without end")
    }

    /// Rings the labyrinth takes from its inner wall to the edge.
    fn rings(&self) -> usize {
        self.inner_ring() + 2 * self.circuits
    }
}

/// A design placed on a circular grid.
struct Disc<'a> {
    design: &'a Design,
    /// The ring inside the innermost circuit; the rings within it are solid but for the way in.
    inner: usize,
    /// How far the whole is turned clockwise, in cells of the inner ring.
    turn: usize,
}

impl Disc<'_> {
    fn ring(&self, circuit: usize) -> usize {
        let circuits = self.design.circuits;
        if circuit == circuits + 1 {
            self.inner
        } else {
            // The way in starts on the outermost circuit's ring.
            self.inner + 2 * (circuits - circuit.max(1)) + 1
        }
    }

    /// The place in `ring` of a turn's passage.
    fn place(&self, ring: usize, end: End) -> usize {
        if ring < self.inner {
            let (start, stop) = angle_of(self.inner, self.place(self.inner, end));
            return place_at_angle(ring, (start + stop) / 2.0);
        }
        let cells = ring_cells(ring);
        let scale = cells / ring_cells(self.inner);
        let axis = end.axis * cells / self.design.axes + self.turn * scale;
        let place = match end.side {
            Side::After => axis + 2 * end.slot * scale - 1,
            Side::Before => axis + cells - 2 * end.slot * scale,
        };
        place % cells
    }

    /// The cells of the path, in order from the way in to the centre.
    fn path(&self) -> Vec<(usize, usize)> {
        let mut path: Vec<(usize, usize)> = Vec::new();
        let mut push = |cell: (usize, usize)| {
            if path.last() != Some(&cell) {
                path.push(cell);
            }
        };
        let radial = |push: &mut dyn FnMut((usize, usize)), from: usize, to: usize, end: End| {
            let rings: Vec<usize> = if from >= to {
                (to..=from).rev().collect()
            } else {
                (from..=to).collect()
            };
            for ring in rings {
                push((ring, self.place(ring, end)));
            }
        };
        let design = self.design;
        let first = design.segments[0].circuit;
        radial(&mut push, self.ring(0), self.ring(first), design.entrance);
        for (index, segment) in design.segments.iter().enumerate() {
            let ring = self.ring(segment.circuit);
            let cells = ring_cells(ring);
            let (mut at, stop) = (self.place(ring, segment.from), self.place(ring, segment.to));
            push((ring, at));
            while at != stop {
                at = if segment.clockwise { (at + 1) % cells } else { (at + cells - 1) % cells };
                push((ring, at));
            }
            match design.segments.get(index + 1) {
                Some(next) => radial(&mut push, ring, self.ring(next.circuit), segment.to),
                None => radial(&mut push, ring, 0, design.centre),
            }
        }
        path
    }
}

/// The rooms of a square grid around the centre, ring by ring, with the axis down the middle
/// column. Only the classical design, with its one axis, is drawn on them.
struct Square<'a> {
    design: &'a Design,
    rooms: &'a Rooms,
    axis: usize,
}

impl Square<'_> {
    fn ring(&self, circuit: usize) -> usize {
        circuit.clamp(1, self.design.circuits + 1) - 1
    }

    fn place(&self, ring: usize, end: End) -> (usize, usize) {
        match end.side {
            Side::After => (ring, self.axis + end.slot),
            Side::Before => (ring, self.axis - end.slot),
        }
    }

    /// The rooms of `ring` clockwise from the axis on its top row.
    fn around(&self, ring: usize) -> Vec<(usize, usize)> {
        let (top, bottom, left, right) = (ring, self.rooms.rows - 1 - ring, ring, self.rooms.cols - 1 - ring);
        let mut rooms: Vec<(usize, usize)> = (self.axis..=right).map(|col| (top, col)).collect();
        rooms.extend((top + 1..=bottom).map(|row| (row, right)));
        rooms.extend((left..right).rev().map(|col| (bottom, col)));
        rooms.extend((top + 1..bottom).rev().map(|row| (row, left)));
        rooms.extend((left..self.axis).map(|col| (top, col)));
        rooms
    }

    fn path(&self) -> Vec<(usize, usize)> {
        let mut path: Vec<(usize, usize)> = Vec::new();
        let mut push = |room: (usize, usize)| {
            if path.last() != Some(&room) {
                path.push(room);
            }
        };
        let radial = |push: &mut dyn FnMut((usize, usize)), from: usize, to: usize, end: End| {
            let rings: Vec<usize> = if from >= to {
                (to..=from).rev().collect()
            } else {
                (from..=to).collect()
            };
            for ring in rings {
                push(self.place(ring, end));
            }
        };
        let design = self.design;
        radial(&mut push, self.ring(0), self.ring(design.segments[0].circuit), design.entrance);
        for (index, segment) in design.segments.iter().enumerate() {
            let ring = self.ring(segment.circuit);
            let around = self.around(ring);
            let find = |end: End| {
                around
                    .iter()
                    .position(|&room| room == self.place(ring, end))
                    .expect("on the ring")
            };
            let (mut at, stop, count) = (find(segment.from), find(segment.to), around.len());
            push(around[at]);
            while at != stop {
                at = if segment.clockwise { (at + 1) % count } else { (at + count - 1) % count };
                push(around[at]);
            }
            let next = design.segments.get(index + 1).map_or(design.circuits + 1, |next| next.circuit);
            let end = if index + 1 == design.segments.len() { design.centre } else { segment.to };
            radial(&mut push, ring, self.ring(next), end);
        }
        path
    }
}

/// The most circuits, a number 4k+3, that fit `fits`.
fn most_circuits(fits: impl Fn(&Design) -> bool) -> Option<Design> {
    (0..).map(|k| Design::classical(4 * k + 3)).take_while(&fits).last()
}

/// The classical labyrinth, with as many circuits as the grid holds.
pub(crate) async fn classical_impl(maze: &mut Maze, _random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    if maze.unit_shape == UnitShape::Circular {
        let rings = maze.rows();
        if let Some(design) = most_circuits(|design| design.rings() <= rings) {
            draw_disc(maze, &design, source, steps).await;
        }
        return open_cells(maze, [source], steps).await;
    }
    let rooms = Rooms::new(maze, source);
    let axis = rooms.cols / 2;
    let fits = |design: &Design| {
        let (circuits, deepest) = (design.circuits, design.widest());
        rooms.rows > 2 * circuits && axis >= circuits + deepest && axis + deepest < rooms.cols - circuits
    };
    let Some(design) = most_circuits(fits) else {
        return open_cells(maze, [source], steps).await;
    };
    let square = Square {
        design: &design,
        rooms: &rooms,
        axis,
    };
    let chain = square.path();
    super::rooms::open_chain(maze, &rooms, chain.iter().copied(), steps).await;
    join_room(maze, &rooms, source, steps).await;
}

/// A labyrinth in the manner of Chartres: 11 circuits in four quarters.
pub(crate) async fn chartres_impl(maze: &mut Maze, _random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let design = Design::chartres();
    if maze.unit_shape == UnitShape::Circular && design.rings() <= maze.rows() {
        draw_disc(maze, &design, source, steps).await;
    }
    open_cells(maze, [source], steps).await;
}

/// Draws a design on a circular grid, with leftover rings at the centre, turned and shifted so
/// that the source lands on the path where it can.
async fn draw_disc(maze: &mut Maze, design: &Design, source: Node, steps: &Emitter) {
    let lowest = design.inner_ring();
    let mut inner = maze.rows() - 2 * design.circuits;
    let outer = inner + 2 * design.circuits - 1;
    let ring = source.row;
    // A source on a wall ring between circuits moves the labyrinth out by one, if it can.
    if ring > inner && ring < outer && (ring - inner).is_multiple_of(2) && inner > lowest {
        inner -= 1;
    }
    // The first turn that puts the source on the path, else one that leaves it beside one
    // path cell at most, so that a spur from it joins the path once.
    let shape = maze.unit_shape;
    let mut disc = Disc { design, inner, turn: 0 };
    let mut fallback = None;
    for turn in 0..ring_cells(inner) {
        disc.turn = turn;
        let path: std::collections::HashSet<(usize, usize)> = disc.path().into_iter().collect();
        if path.contains(&(ring, source.col)) {
            fallback = Some(turn);
            break;
        }
        let beside = source
            .neighbours_iter(&shape)
            .filter(|next| path.contains(&(next.row, next.col)))
            .count();
        if beside <= 1 && fallback.is_none() {
            fallback = Some(turn);
        }
    }
    disc.turn = fallback.unwrap_or(0);
    let factory = maze.factory();
    let path: Vec<Node> = disc
        .path()
        .into_iter()
        .map(|(ring, place)| factory.at(ring, place).expect("the path is on the grid"))
        .collect();
    open_cells(maze, path, steps).await;
    join_cell(maze, source, steps).await;
}

/// Opens a way from a source off the path to the nearest cell beside one open cell, through
/// cells beside none, so that the way joins the path once.
async fn join_cell(maze: &mut Maze, source: Node, steps: &Emitter) {
    if maze[source] == OPEN {
        return;
    }
    let shape = maze.unit_shape;
    let touching = |node: Node| node.neighbours_open_iter(maze, &shape).take(2).count();
    let mut parent = HashMap::from([(source, source)]);
    let mut queue = VecDeque::from([source]);
    while let Some(node) = queue.pop_front() {
        let touches = touching(node);
        if touches > 1 {
            continue;
        }
        if touches == 1 {
            let mut way = vec![node];
            while let Some(&back) = parent.get(way.last().expect("not empty")) {
                if back == *way.last().expect("not empty") {
                    break;
                }
                way.push(back);
            }
            open_cells(maze, way, steps).await;
            return;
        }
        for next in node.neighbours_block_iter(maze, &shape) {
            if let std::collections::hash_map::Entry::Vacant(entry) = parent.entry(next) {
                entry.insert(node);
                queue.push_back(next);
            }
        }
    }
    open_cells(maze, [source], steps).await;
}

/// Joins a source room off the path to the nearest room on it, through unused rooms.
async fn join_room(maze: &mut Maze, rooms: &Rooms, source: Node, steps: &Emitter) {
    if maze[source] == OPEN {
        return;
    }
    let start = ((source.row - rooms.origin.0) / 2, (source.col - rooms.origin.1) / 2);
    let mut parent = HashMap::from([(start, start)]);
    let mut queue = VecDeque::from([start]);
    while let Some(room) = queue.pop_front() {
        let found = rooms
            .next_to(room.0, room.1)
            .find(|&(r, c)| maze[rooms.at(2 * r, 2 * c)] == OPEN);
        if let Some(found) = found {
            let mut chain = vec![found, room];
            while let Some(&back) = parent.get(chain.last().expect("not empty")) {
                if back == *chain.last().expect("not empty") {
                    break;
                }
                chain.push(back);
            }
            super::rooms::open_chain(maze, rooms, chain, steps).await;
            return;
        }
        for next in rooms.next_to(room.0, room.1) {
            if maze[rooms.at(2 * next.0, 2 * next.1)] == BLOCK && !parent.contains_key(&next) {
                parent.insert(next, room);
                queue.push_back(next);
            }
        }
    }
}

/// How a quarter of a Roman labyrinth is filled.
#[derive(Debug, Clone, Copy)]
enum Fill {
    /// Row after row, turning at the ends.
    Across,
    /// Column after column.
    Down,
    /// Rows on the left part, then columns on the rest.
    Meander,
    /// Columns on the top part, then rows on the rest.
    MeanderDown,
}

/// Every room of `high` by `wide` rooms, both odd, from the top left corner to the bottom right.
fn corner_to_corner(high: usize, wide: usize, fill: Fill) -> Vec<(usize, usize)> {
    let turned = |rooms: Vec<(usize, usize)>| rooms.into_iter().map(|(row, col)| (col, row)).collect();
    match fill {
        Fill::Across => (0..high)
            .flat_map(|row| {
                let cols: Vec<usize> = if row % 2 == 0 { (0..wide).collect() } else { (0..wide).rev().collect() };
                cols.into_iter().map(move |col| (row, col))
            })
            .collect(),
        Fill::Down => turned(corner_to_corner(wide, high, Fill::Across)),
        Fill::Meander if wide < 3 => corner_to_corner(high, wide, Fill::Across),
        Fill::Meander => {
            let left = if (wide / 2) % 2 == 1 { wide / 2 } else { wide / 2 - 1 }.max(1);
            let mut rooms = corner_to_corner(high, left, Fill::Across);
            for col in left..wide {
                let rows: Vec<usize> = if (col - left) % 2 == 0 {
                    (0..high).rev().collect()
                } else {
                    (0..high).collect()
                };
                rooms.extend(rows.into_iter().map(|row| (row, col)));
            }
            rooms
        }
        Fill::MeanderDown => turned(corner_to_corner(wide, high, Fill::Meander)),
    }
}

/// Every room of `high` by `wide` rooms, both odd, from the top left corner to the bottom left;
/// one room when `high` is 1.
fn corner_to_corner_below(high: usize, wide: usize) -> Vec<(usize, usize)> {
    if high == 1 {
        return vec![(0, 0)];
    }
    let mut rooms: Vec<(usize, usize)> = (0..wide).map(|col| (0, col)).collect();
    for (index, col) in (0..wide).rev().enumerate() {
        let rows: Vec<usize> = if index % 2 == 0 {
            (1..high).collect()
        } else {
            (1..high).rev().collect()
        };
        rooms.extend(rows.into_iter().map(|row| (row, col)));
    }
    rooms
}

/// A Roman mosaic labyrinth: four quarters walked one after another, each filled by a pattern
/// the seed picks, from the middle of the bottom edge to the centre.
pub(crate) async fn roman_impl(maze: &mut Maze, random: &mut Random, sources: &[Node], steps: &Emitter) {
    sources.iter().for_each(|source| validate_node(maze, *source));
    let Some(&source) = sources.first() else { return };
    let rooms = Rooms::new(maze, source);
    let odd = |count: usize| if count % 2 == 1 { count } else { count.saturating_sub(1) };
    let (high, wide) = (odd(rooms.rows / 2), odd(rooms.cols / 2));
    if high == 0 || wide == 0 {
        return open_cells(maze, [source], steps).await;
    }
    // The rooms left over go on the side away from the source.
    let room = ((source.row - rooms.origin.0) / 2, (source.col - rooms.origin.1) / 2);
    let offset = |at: usize, used: usize, count: usize| at.saturating_sub(used - 1).min(count - used);
    let (top, left) = (offset(room.0, 2 * high, rooms.rows), offset(room.1, 2 * wide, rooms.cols));
    let fills = [Fill::Across, Fill::Down, Fill::Meander, Fill::MeanderDown];
    let mut pick = || corner_to_corner(high, wide, fills[random.below(fills.len())]);
    let (bottom_left, top_left, top_right) = (pick(), pick(), pick());
    let mut chain: Vec<(usize, usize)> = Vec::with_capacity(4 * high * wide);
    // Bottom left, from its bottom right corner to its top left.
    chain.extend(bottom_left.iter().rev().map(|&(r, c)| (high + r, c)));
    // Top left, from its bottom left corner to its top right.
    chain.extend(top_left.iter().map(|&(r, c)| (high - 1 - r, c)));
    // Top right, from its top left corner to its bottom right.
    chain.extend(top_right.iter().map(|&(r, c)| (r, wide + c)));
    // Bottom right, from its top right corner to its top left, the centre.
    let last = corner_to_corner_below(wide, high);
    chain.extend(last.iter().map(|&(r, c)| (high + c, 2 * wide - 1 - r)));
    let chain = chain.into_iter().map(|(r, c)| (top + r, left + c));
    super::rooms::open_chain(maze, &rooms, chain, steps).await;
    join_room(maze, &rooms, source, steps).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::NodeFactory;

    /// Each turn at one side of an axis nests inside the others or stays clear of them.
    fn turns_nest(design: &Design) {
        let mut ends: Vec<(usize, Side, usize, usize)> = vec![];
        let mut add = |end: End, a: usize, b: usize| ends.push((end.axis, end.side, a.min(b), a.max(b)));
        add(design.entrance, 0, design.segments[0].circuit);
        for pair in design.segments.windows(2) {
            add(pair[0].to, pair[0].circuit, pair[1].circuit);
        }
        add(design.centre, design.segments.last().unwrap().circuit, design.circuits + 1);
        for &(axis, side, low, high) in &ends {
            for &(other_axis, other_side, a, b) in &ends {
                if (axis, side) == (other_axis, other_side) {
                    assert!(!(a < low && low < b && b < high) && !(low < a && a < high && high < b), "{ends:?}");
                }
            }
        }
    }

    #[test]
    fn classical_seven_walks_its_circuits_in_the_known_order() {
        let design = Design::classical(7);
        let order: Vec<usize> = design.segments.iter().map(|segment| segment.circuit).collect();
        assert_eq!(order, [3, 2, 1, 4, 7, 6, 5]);
        for circuits in [3, 7, 11, 15, 19] {
            turns_nest(&Design::classical(circuits));
        }
    }

    #[test]
    fn chartres_walks_every_circuit_once_in_each_quarter() {
        let design = Design::chartres();
        turns_nest(&design);
        // Three segments carry on across an axis, so 44 visits make 41 segments.
        assert_eq!(design.segments.len(), 41);
        assert_eq!(design.segments[0].circuit, 5);
        assert_eq!(design.deepest(), 3);
        assert_eq!(design.inner_ring(), 4);
        assert_eq!(Design::classical(7).inner_ring(), 2);
    }

    /// Whether the open cells make one path: connected, two ends, no junctions.
    pub(super) fn one_path(maze: &Maze) -> Result<(), String> {
        let shape = maze.unit_shape;
        let factory = NodeFactory::new(maze.rows(), maze.cols());
        let open: Vec<Node> = (0..maze.rows() * maze.cols())
            .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
            .filter(|&node| maze[node] == OPEN)
            .collect();
        let mut ends = 0;
        for &node in &open {
            match node.neighbours_open_iter(maze, &shape).count() {
                1 => ends += 1,
                2 => {}
                n => return Err(format!("{node:?} has {n} open neighbours")),
            }
        }
        if ends != 2 {
            return Err(format!("{ends} ends"));
        }
        let mut seen = std::collections::HashSet::from([open[0]]);
        let mut stack = vec![open[0]];
        while let Some(node) = stack.pop() {
            for next in node.neighbours_open_iter(maze, &shape) {
                if seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        if seen.len() != open.len() { Err("not connected".into()) } else { Ok(()) }
    }

    fn disc(rings: usize) -> Maze {
        Maze::new(UnitShape::Circular, rings, ring_cells(rings - 1), BLOCK)
    }

    fn sources(maze: &Maze) -> Vec<Node> {
        let factory = NodeFactory::new(maze.rows(), maze.cols());
        let mut all = vec![];
        for row in 0..maze.rows() {
            let count = if maze.unit_shape == UnitShape::Circular {
                ring_cells(row)
            } else {
                maze.cols()
            };
            for col in (0..count).step_by(count.div_ceil(5).max(1)) {
                all.push(factory.at(row, col).unwrap());
            }
        }
        all
    }

    /// Draws with every sort of source: the source always ends up open and joined, and the
    /// whole is one path when the source lies on it, or one path and a spur.
    type Generator = fn(&mut Maze, &mut Random, &[Node]);

    fn check(generate: Generator, blank: &Maze) -> usize {
        let mut on_path = 0;
        for source in sources(blank) {
            let mut maze = blank.clone();
            generate(&mut maze, &mut Random::new(7), &[source]);
            let at = format!("{:?} {}x{} from {source:?}", blank.unit_shape, blank.rows(), blank.cols());
            assert_eq!(maze[source], OPEN, "{at}");
            match one_path(&maze) {
                Ok(()) => on_path += 1,
                Err(why) => {
                    // A spur: open cells are one tree with three ends at most.
                    let shape = maze.unit_shape;
                    let factory = NodeFactory::new(maze.rows(), maze.cols());
                    let open: Vec<Node> = (0..maze.rows() * maze.cols())
                        .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
                        .filter(|&node| maze[node] == OPEN)
                        .collect();
                    let links: usize = open.iter().map(|n| n.neighbours_open_iter(&maze, &shape).count()).sum();
                    let ends = open
                        .iter()
                        .filter(|n| n.neighbours_open_iter(&maze, &shape).count() == 1)
                        .count();
                    assert!(links / 2 + 1 == open.len() && ends <= 3, "{at}: {why}");
                }
            }
        }
        on_path
    }

    #[test]
    fn circular_labyrinths_are_one_path_on_every_size() {
        for rings in CLASSICAL_RINGS..40 {
            assert!(check(|m, r, s| classical(m, r, s).run(), &disc(rings)) > 0, "{rings}");
        }
        for rings in CHARTRES_RINGS..40 {
            assert!(check(|m, r, s| chartres(m, r, s).run(), &disc(rings)) > 0, "{rings}");
        }
    }

    #[test]
    fn square_labyrinths_are_one_path_on_every_size() {
        for rows in CLASSICAL_SQUARE.0..34 {
            for cols in [CLASSICAL_SQUARE.1, CLASSICAL_SQUARE.1 + 1, 25, 40] {
                assert!(
                    check(|m, r, s| classical(m, r, s).run(), &Maze::new(UnitShape::Square, rows, cols, BLOCK)) > 0,
                    "{rows} {cols}"
                );
            }
        }
        for rows in 4..24 {
            for cols in [4, 5, 9, 14, 23] {
                assert!(
                    check(|m, r, s| roman(m, r, s).run(), &Maze::new(UnitShape::Square, rows, cols, BLOCK)) > 0,
                    "{rows} {cols}"
                );
            }
        }
    }

    #[test]
    fn roman_quarters_change_with_the_seed() {
        let source = NodeFactory::new(29, 29).at(0, 0).unwrap();
        let draw = |seed| {
            let mut maze = Maze::new(UnitShape::Square, 29, 29, BLOCK);
            roman(&mut maze, &mut Random::new(seed), &[source]).run();
            maze.data
        };
        assert!((1..10).any(|seed| draw(seed) != draw(0)));
        let mut maze = Maze::new(UnitShape::Square, 29, 29, BLOCK);
        roman(&mut maze, &mut Random::new(0), &[source]).run();
        // Every room of 14 by 14 used: 7 by 7 in each quarter.
        assert_eq!(maze.data.iter().flatten().filter(|&&cell| cell == OPEN).count(), 2 * 14 * 14 - 1);
    }

    #[test]
    fn the_least_rings_are_as_the_refusals_say() {
        assert_eq!(Design::classical(3).rings(), CLASSICAL_RINGS);
        assert_eq!(Design::chartres().rings(), CHARTRES_RINGS);
    }
}
