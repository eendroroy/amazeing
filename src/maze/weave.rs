//! Weave crossings: on a square or hexagon grid a passage may run under another. The cell where they cross,
//! the bridge, carries the passage over; the passage under it joins the cells on either side of the
//! bridge directly, as a tunnel. On hexagons the ends of a tunnel also touch cells beside the bridge: a
//! wall closes each off, or the two passages would meet there.

use crate::maze::{BLOCK, Maze, Node, OPEN, Random, UnitShape, Wrap};
use std::collections::{HashSet, VecDeque};

/// Which way a tunnel runs under its bridge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Axis {
    /// Left to right: on squares, the bridge carries a passage up and down.
    Across,
    /// Top to bottom, on squares: the bridge carries a passage left and right.
    Down,
    /// Upper left to lower right, on hexagons.
    DownRight,
    /// Upper right to lower left, on hexagons.
    DownLeft,
}

impl Axis {
    /// The axes of `shape`; on hexagons in turning order, so that each is a sixth of a turn from the next.
    fn of(shape: UnitShape) -> &'static [Axis] {
        match shape {
            UnitShape::Square => &[Axis::Across, Axis::Down],
            UnitShape::Hexagon => &[Axis::Across, Axis::DownRight, Axis::DownLeft],
            _ => &[],
        }
    }

    /// One step along the axis from a cell in `row`, forwards (right or down) or back, as (rows, columns). Odd rows
    /// of hexagons sit half a cell to the right.
    pub fn step(self, row: usize, forwards: bool) -> (isize, isize) {
        let odd = (row % 2) as isize;
        match (self, forwards) {
            (Axis::Across, true) => (0, 1),
            (Axis::Across, false) => (0, -1),
            (Axis::Down, true) => (1, 0),
            (Axis::Down, false) => (-1, 0),
            (Axis::DownRight, true) => (1, odd),
            (Axis::DownRight, false) => (-1, odd - 1),
            (Axis::DownLeft, true) => (1, odd - 1),
            (Axis::DownLeft, false) => (-1, odd),
        }
    }

    /// The way forwards along the axis as drawn: right, then down.
    pub(crate) fn drawn(self) -> (f32, f32) {
        let tall = 3f32.sqrt() / 2.0;
        match self {
            Axis::Across => (1.0, 0.0),
            Axis::Down => (0.0, 1.0),
            Axis::DownRight => (0.5, tall),
            Axis::DownLeft => (-0.5, tall),
        }
    }

    fn letter(self) -> char {
        match self {
            Axis::Across => 'a',
            Axis::Down => 'd',
            Axis::DownRight => 'r',
            Axis::DownLeft => 'l',
        }
    }
}

/// The setting in a maze file that lists its bridges.
pub const WEAVE_KEY: &str = "weave";

/// Whether a grid of `shape` can weave at all, joined as `wrap` says.
pub fn allows(shape: UnitShape, wrap: Wrap) -> bool {
    !Axis::of(shape).is_empty() && wrap == Wrap::None
}

/// Why `maze` cannot be woven, if it cannot.
pub fn refusal(maze: &Maze) -> Option<&'static str> {
    if Axis::of(maze.unit_shape).is_empty() {
        Some("weaves square and hexagon grids only")
    } else if maze.wrap() != Wrap::None {
        Some("weaves flat grids only, not wrapped ones")
    } else {
        None
    }
}

/// The cell beside `node` along `axis`, if it is on the grid.
fn along(maze: &Maze, node: Node, axis: Axis, forwards: bool) -> Option<Node> {
    let (dr, dc) = axis.step(node.row, forwards);
    let row = node.row.checked_add_signed(dr)?;
    let col = node.col.checked_add_signed(dc)?;
    maze.factory().at(row, col)
}

/// The axis of the step from `from` to the cell `to` beside it, and whether it goes forwards.
fn heading(maze: &Maze, from: Node, to: Node) -> Option<(Axis, bool)> {
    let step = (to.row as isize - from.row as isize, to.col as isize - from.col as isize);
    Axis::of(maze.unit_shape)
        .iter()
        .flat_map(|&axis| [(axis, true), (axis, false)])
        .find(|&(axis, forwards)| axis.step(from.row, forwards) == step)
}

impl Maze {
    /// The bridges and the way each one's tunnel runs, by (row, column).
    pub fn crossings(&self) -> impl Iterator<Item = (Node, Axis)> + '_ {
        let factory = self.factory();
        self.crossings_map()
            .iter()
            .filter_map(move |(&(row, col), &axis)| Some((factory.at(row, col)?, axis)))
    }

    /// Whether any bridge is in use.
    pub fn is_woven(&self) -> bool {
        self.crossings().any(|(node, _)| self.live(node).is_some())
    }

    /// Makes `node` a bridge with its tunnel along `axis`, or, with none, a plain cell again.
    pub fn set_crossing(&mut self, node: Node, axis: Option<Axis>) {
        match axis {
            Some(axis) => self.crossings_mut().insert((node.row, node.col), axis),
            None => self.crossings_mut().remove(&(node.row, node.col)),
        };
    }

    /// The axis of the bridge at `node` while it stands: while it is open. A standing bridge never
    /// opens onto its own tunnel; the tunnel joins its two ends while both are open.
    pub fn live(&self, node: Node) -> Option<Axis> {
        let axis = *self.crossings_map().get(&(node.row, node.col))?;
        (self[node] == OPEN).then_some(axis)
    }

    /// Where a step from `from` to the cell `to` beside it leads: under a bridge to the far end of
    /// its tunnel (open or not), nowhere from a bridge into its own tunnel or past a wall by one
    /// ([`Maze::walled_off`]), and otherwise to `to`.
    pub fn step_through(&self, from: Node, to: Node) -> Option<Node> {
        if self.crossings_map().is_empty() {
            return Some(to);
        }
        let Some((axis, forwards)) = heading(self, from, to) else {
            return Some(to);
        };
        if self.live(to) == Some(axis) {
            return along(self, to, axis, forwards);
        }
        if self.live(from) == Some(axis) || self.walled_off(from, to) {
            return None;
        }
        Some(to)
    }

    /// Whether a wall by a standing bridge parts two cells beside each other: an end of its tunnel and a cell beside
    /// the bridge. Only on hexagons do such cells touch.
    pub(crate) fn walled_off(&self, a: Node, b: Node) -> bool {
        if self.unit_shape != UnitShape::Hexagon || self.crossings_map().is_empty() {
            return false;
        }
        let axes = Axis::of(self.unit_shape);
        let Some((axis, forwards)) = heading(self, a, b) else { return false };
        // The two cells beside both lie a sixth of a turn to either side. From there `a` and `b` lie along the two
        // other axes, so a tunnel along either ends at one of them.
        let turn = axes.iter().position(|&other| other == axis).unwrap_or(0) + if forwards { 0 } else { 3 };
        [turn + 1, turn + 5].into_iter().any(|turn| {
            along(self, a, axes[turn % 3], turn % 6 < 3)
                .and_then(|bridge| self.live(bridge))
                .is_some_and(|tunnel| tunnel != axis)
        })
    }

    /// The open cells parted by the walls of the bridge at `bridge`: each end of its tunnel with each cell beside
    /// both it and the bridge.
    pub(crate) fn parted_by(&self, bridge: Node) -> Vec<(Node, Node)> {
        let Some(axis) = self.live(bridge) else { return vec![] };
        let open = |node: &Node| self[*node] == OPEN;
        [false, true]
            .into_iter()
            .filter_map(|forwards| along(self, bridge, axis, forwards).filter(open))
            .flat_map(|end| {
                let beside = end.neighbours_iter(&self.unit_shape).filter(open);
                beside
                    .filter(|&next| heading(self, bridge, next).is_some())
                    .map(move |next| (end, next))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// The cells a step from `node` can reach, open or not, tunnels taken; stairs only while open.
    pub fn linked(&self, node: Node) -> impl Iterator<Item = Node> + '_ {
        node.neighbours_iter(&self.unit_shape)
            .filter_map(move |next| self.step_through(node, next))
            .chain(self.stair_from(node))
    }

    /// The bridges as the file keeps them: `row,col` and the letter of the tunnel's axis, split by `/`.
    pub(crate) fn crossings_text(&self) -> Option<String> {
        let text: Vec<String> = self
            .crossings_map()
            .iter()
            .map(|(&(row, col), &axis)| format!("{row},{col}{}", axis.letter()))
            .collect();
        (!text.is_empty()).then(|| text.join("/"))
    }

    /// Reads the bridges from the file's setting, keeping only those the grid can
    /// hold away from its edge; the rest are left out.
    pub(crate) fn read_crossings(&mut self, text: &str) {
        if !allows(self.unit_shape, self.wrap()) {
            return;
        }
        for word in text.split('/') {
            let Some((place, letter)) = word.trim().split_at_checked(word.trim().len().saturating_sub(1)) else {
                continue;
            };
            let Some(&axis) = (Axis::of(self.unit_shape).iter()).find(|axis| letter.starts_with(axis.letter())) else {
                continue;
            };
            let Some((row, col)) = place
                .split_once(',')
                .and_then(|(r, c)| Some((r.parse().ok()?, c.parse().ok()?)))
            else {
                continue;
            };
            let Some(node) = self.factory().at(row, col) else { continue };
            if along(self, node, axis, false).is_some() && along(self, node, axis, true).is_some() {
                self.set_crossing(node, Some(axis));
            }
        }
    }
}

/// Whether `node` is a bridge, or beside one.
fn near_crossing(maze: &Maze, node: Node) -> bool {
    std::iter::once(node)
        .chain(node.neighbours_iter(&maze.unit_shape))
        .any(|cell| maze.crossings_map().contains_key(&(cell.row, cell.col)))
}

/// The open cells a tunnel's `end` would join: those beside it, but not the bridge nor cells beside the bridge.
fn ways(maze: &Maze, end: Node, bridge: Node) -> Vec<Node> {
    maze.linked(end)
        .filter(|&next| next != bridge && maze[next] == OPEN && heading(maze, bridge, next).is_none())
        .collect()
}

/// A place where a tunnel can go under a straight passage, and the tunnel's axis.
fn candidate(maze: &Maze, bridge: Node, ends: &[Node]) -> Option<Axis> {
    if maze[bridge] != OPEN || ends.contains(&bridge) || near_crossing(maze, bridge) {
        return None;
    }
    let open: Vec<Node> = maze.linked(bridge).filter(|&next| maze[next] == OPEN).collect();
    let &[one, other] = &open[..] else { return None };
    let over = heading(maze, bridge, one)?.0;
    if heading(maze, bridge, other)?.0 != over {
        return None;
    }
    // The tunnel crosses the passage.
    let fits = |axis: Axis| {
        [false, true].into_iter().all(|forwards| {
            along(maze, bridge, axis, forwards).is_some_and(|end| {
                maze[end] == BLOCK
                    && !ends.contains(&end)
                    && !near_crossing(maze, end)
                    && !ways(maze, end, bridge).is_empty()
            })
        })
    };
    let mut across = Axis::of(maze.unit_shape).iter().copied();
    across.find(|&axis| axis != over && fits(axis))
}

/// The cells of a route from `from` to `to`, tunnels taken, that keeps off `avoid`, or none.
fn route(maze: &Maze, from: Node, to: Node, avoid: &[Node]) -> Option<Vec<Node>> {
    let mut parent = std::collections::HashMap::from([(from, from)]);
    let mut queue = VecDeque::from([from]);
    while let Some(node) = queue.pop_front() {
        if node == to {
            let mut path = vec![to];
            while let Some(&back) = parent.get(path.last()?).filter(|&&back| back != *path.last().unwrap()) {
                path.push(back);
            }
            return Some(path);
        }
        for next in node
            .neighbours_open_iter(maze, &maze.unit_shape)
            .filter(|next| !avoid.contains(next))
        {
            if let std::collections::hash_map::Entry::Vacant(entry) = parent.entry(next) {
                entry.insert(node);
                queue.push_back(next);
            }
        }
    }
    None
}

/// Closes cells, none of them in `keep` or by the crossing `around` (bridge and tunnel ends), until
/// no two of the cells the tunnel ends join meet but through the tunnel ends. Returns the cells closed, or, where that cannot be done, reopens them
/// and returns none.
fn cut_loops(
    maze: &mut Maze,
    random: &mut Random,
    keep: &HashSet<Node>,
    around: [Node; 3],
    from_west: &[Node],
    from_east: &[Node],
) -> Option<Vec<Node>> {
    let mut cuts = vec![];
    let joined: Vec<Node> = from_west.iter().chain(from_east).copied().collect();
    let pairs = (0..joined.len()).flat_map(|i| (0..i).map(move |j| (j, i)));
    for (from, to) in pairs.map(|(j, i)| (joined[j], joined[i])) {
        // A route between two of them that keeps off the tunnel ends closes a loop through them.
        let mut tries = 0;
        // A cell closed for an earlier pair no longer closes a loop.
        while maze[from] == OPEN
            && maze[to] == OPEN
            && let Some(path) = route(maze, from, to, &around[1..])
        {
            tries += 1;
            let beside = |cell: Node, of: Node| cell == of || of.neighbours_iter(&maze.unit_shape).any(|n| n == cell);
            let choices: Vec<Node> = path
                .iter()
                .copied()
                .filter(|&cell| !keep.contains(&cell) && !near_crossing(maze, cell))
                .filter(|&cell| !around.contains(&cell) && !beside(cell, around[0]))
                .filter(|&cell| cell.neighbours_open_iter(maze, &maze.unit_shape).count() == 2)
                .collect();
            if choices.is_empty() || tries > 8 {
                cuts.iter().for_each(|&cell| maze[cell] = OPEN);
                return None;
            }
            let cut = choices[random.below(choices.len())];
            maze[cut] = BLOCK;
            cuts.push(cut);
        }
    }
    // Each end still joins a cell besides the other end, or the tunnel leads nowhere.
    let leads = |end: Node| {
        maze.linked(end)
            .any(|next| next != around[0] && !around.contains(&next) && maze[next] == OPEN)
    };
    if !leads(around[1]) || !leads(around[2]) {
        cuts.iter().for_each(|&cell| maze[cell] = OPEN);
        return None;
    }
    Some(cuts)
}

/// Lays tunnels under about `density` percent of the straight passages of `maze` where one fits,
/// keeping every open cell reachable and adding no loop: each tunnel joins two parts of a route, and
/// a cell on the route it short-cuts is closed. `ends` are never closed or made bridges. Returns the
/// cells opened and closed, in order.
pub(crate) fn weave(maze: &mut Maze, random: &mut Random, density: u8, ends: &[Node]) -> (Vec<Node>, Vec<Node>) {
    let (mut opened, mut closed) = (vec![], vec![]);
    if density == 0 || refusal(maze).is_some() {
        return (opened, closed);
    }
    let factory = maze.factory();
    let mut places: Vec<Node> = (0..maze.rows() * maze.cols())
        .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
        .filter(|&node| candidate(maze, node, ends).is_some())
        .collect();
    random.shuffle(&mut places);

    let wanted = (places.len() * usize::from(density.min(100))).div_ceil(100);
    let mut made = 0;
    let keep: HashSet<Node> = ends.iter().copied().collect();
    for bridge in places {
        if made == wanted {
            break;
        }
        let Some(axis) = candidate(maze, bridge, ends) else { continue };
        let (Some(west), Some(east)) = (along(maze, bridge, axis, false), along(maze, bridge, axis, true)) else {
            continue;
        };
        let (from_west, from_east) = (ways(maze, west, bridge), ways(maze, east, bridge));
        for end in [west, east] {
            maze[end] = OPEN;
        }
        maze.set_crossing(bridge, Some(axis));
        if let Some(cuts) = cut_loops(maze, random, &keep, [bridge, west, east], &from_west, &from_east) {
            opened.extend([west, east]);
            closed.extend(cuts);
            made += 1;
        } else {
            maze[west] = BLOCK;
            maze[east] = BLOCK;
            maze.set_crossing(bridge, None);
        }
    }
    (opened, closed)
}
