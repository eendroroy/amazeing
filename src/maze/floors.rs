//! Floors: a maze may stack several mazes of one size, one above the other, joined by stairs.
//! The floors lie top to bottom in the one grid, the first at the top, each split from the next
//! by a row outside the maze. A stair joins a cell to the cell at the same place on the floor
//! below it in the grid, the next floor up the stack.

use crate::maze::{Maze, Node, OPEN, Random, UnitShape, VOID, Wrap};

/// The setting in a maze file that says how many floors it has.
pub const FLOORS_KEY: &str = "floors";

/// The setting in a maze file that lists its stairs.
pub const STAIRS_KEY: &str = "stairs";

/// The most floors a maze may have.
pub const MOST_FLOORS: usize = 8;

/// Whether a grid of `shape`, joined as `wrap` says, can have floors.
pub fn allows(shape: UnitShape, wrap: Wrap) -> bool {
    matches!(shape, UnitShape::Square | UnitShape::Hexagon) && wrap == Wrap::None
}

/// Why a grid of `shape`, joined as `wrap` says, cannot have `floors` floors, if it cannot.
pub fn refusal(shape: UnitShape, wrap: Wrap, floors: usize) -> Option<String> {
    if floors <= 1 {
        None
    } else if floors > MOST_FLOORS {
        Some(format!("at most {MOST_FLOORS} floors"))
    } else if !matches!(shape, UnitShape::Square | UnitShape::Hexagon) {
        Some(format!("only square and hexagon grids have floors, not {shape}"))
    } else if wrap != Wrap::None {
        Some("floors stack flat grids only, not wrapped ones".to_owned())
    } else {
        None
    }
}

/// The rows each floor of `shape` gets when `rows` are asked for: a hexagon floor and the row
/// after it span whole repeats of the shape's rows, so every floor lies the same way.
pub fn floor_rows(shape: UnitShape, rows: usize) -> usize {
    let period = Wrap::row_period(shape);
    let mut rows = rows.max(2);
    while !(rows + 1).is_multiple_of(period) {
        rows += 1;
    }
    rows
}

/// The rows of the whole grid when `floors` floors of `rows` rows are stacked.
pub fn stacked_rows(shape: UnitShape, rows: usize, floors: usize) -> usize {
    let floors = floors.max(1);
    floors * (floor_rows(shape, rows) + 1) - 1
}

impl Maze {
    /// How many floors the maze has: one, unless its setting asks for a number that fits the
    /// grid, its shape and its edges.
    pub fn floors(&self) -> usize {
        let Some(floors) = self.settings.get(FLOORS_KEY).and_then(|value| value.parse::<usize>().ok()) else {
            return 1;
        };
        let fits = (2..=MOST_FLOORS).contains(&floors)
            && allows(self.unit_shape, self.wrap())
            && (self.rows() + 1).is_multiple_of(floors)
            && ((self.rows() + 1) / floors).is_multiple_of(Wrap::row_period(self.unit_shape))
            && (self.rows() + 1) / floors >= 3;
        if fits { floors } else { 1 }
    }

    /// Rows from a floor's first row to the next floor's, the row between them included.
    pub fn floor_band(&self) -> usize {
        (self.rows() + 1) / self.floors()
    }

    /// Rows of each floor.
    pub fn floor_height(&self) -> usize {
        self.floor_band() - 1
    }

    /// The floor `node` is on, from 0 at the top of the grid.
    pub fn floor_of(&self, node: Node) -> usize {
        (node.row / self.floor_band()).min(self.floors() - 1)
    }

    /// The rows of floor `floor`, from its first to past its last.
    pub fn floor_rows(&self, floor: usize) -> std::ops::Range<usize> {
        let band = self.floor_band();
        let first = floor * band;
        first..(first + band - 1).min(self.rows())
    }

    /// Stacks the grid into `floors` floors: the rows between them leave the maze. One floor
    /// keeps no setting and changes no cell.
    pub fn set_floors(&mut self, floors: usize) {
        self.stairs_mut().clear();
        if floors <= 1 {
            self.settings.remove(FLOORS_KEY);
            return;
        }
        self.settings.insert(FLOORS_KEY.to_owned(), floors.to_string());
        if self.floors() != floors {
            self.settings.remove(FLOORS_KEY);
            return;
        }
        let band = self.floor_band();
        for floor in 1..floors {
            let row = floor * band - 1;
            self.data[row].fill(VOID);
        }
    }

    /// Whether `node` could hold the lower end of a stair: a cell on a floor with one below it.
    fn stair_spot(&self, row: usize, col: usize) -> bool {
        let floors = self.floors();
        let band = self.floor_band();
        floors > 1 && col < self.cols() && row + band < self.rows() && !(row + 1).is_multiple_of(band)
    }

    /// Puts a stair from `node` down the grid to the floor after it, or takes it away.
    pub fn set_stair(&mut self, node: Node, stair: bool) {
        if !stair {
            self.stairs_mut().remove(&(node.row, node.col));
        } else if self.stair_spot(node.row, node.col) {
            self.stairs_mut().insert((node.row, node.col));
        }
    }

    /// Every stair, both its ends, whether it is in use or not.
    pub fn stairs(&self) -> impl Iterator<Item = (Node, Node)> + '_ {
        let factory = self.factory();
        let band = self.floor_band();
        self.stairs_set()
            .iter()
            .filter(|&&(row, col)| self.stair_spot(row, col))
            .filter_map(move |&(row, col)| Some((factory.at(row, col)?, factory.at(row + band, col)?)))
    }

    /// The stairs in use: both their ends open.
    pub fn live_stairs(&self) -> impl Iterator<Item = (Node, Node)> + '_ {
        self.stairs()
            .filter(|&(lower, upper)| self[lower] == OPEN && self[upper] == OPEN)
    }

    /// Whether any stair is in use.
    pub fn has_stairs(&self) -> bool {
        self.live_stairs().next().is_some()
    }

    /// Whether some step goes further than to the cell beside: under a bridge or up a stair. Such
    /// a maze breaks the estimates that measure distance on the plane.
    pub fn has_shortcuts(&self) -> bool {
        self.is_woven() || self.has_stairs()
    }

    /// The other end of the stair at `node`, while both its ends are open.
    pub fn stair_from(&self, node: Node) -> Option<Node> {
        if self.stairs_set().is_empty() || self[node] != OPEN {
            return None;
        }
        let band = self.floor_band();
        let factory = self.factory();
        let other = if self.stairs_set().contains(&(node.row, node.col)) && self.stair_spot(node.row, node.col) {
            factory.at(node.row + band, node.col)
        } else if node.row >= band
            && self.stairs_set().contains(&(node.row - band, node.col))
            && self.stair_spot(node.row - band, node.col)
        {
            factory.at(node.row - band, node.col)
        } else {
            None
        }?;
        (self[other] == OPEN).then_some(other)
    }

    /// The stairs as the file keeps them: `row,col` of each lower end, split by `/`.
    pub(crate) fn stairs_text(&self) -> Option<String> {
        let text: Vec<String> = self.stairs_set().iter().map(|&(row, col)| format!("{row},{col}")).collect();
        (!text.is_empty()).then(|| text.join("/"))
    }

    /// Reads the stairs from the file's setting, keeping only those with a floor below them.
    pub(crate) fn read_stairs(&mut self, text: &str) {
        for word in text.split('/') {
            let Some((row, col)) = word
                .trim()
                .split_once(',')
                .and_then(|(r, c)| Some((r.trim().parse().ok()?, c.trim().parse().ok()?)))
            else {
                continue;
            };
            if self.stair_spot(row, col) {
                self.stairs_mut().insert((row, col));
            }
        }
    }
}

/// Lays `per_pair` stairs between each floor and the next, on cells open on both, away from
/// `ends`, bridges and other stairs. One floor, or none asked for, draws nothing.
pub(crate) fn lay_stairs(maze: &mut Maze, random: &mut Random, per_pair: usize, ends: &[Node]) {
    let floors = maze.floors();
    if floors <= 1 || per_pair == 0 {
        return;
    }
    let band = maze.floor_band();
    let factory = maze.factory();
    for floor in 0..floors - 1 {
        let mut spots: Vec<Node> = maze
            .floor_rows(floor)
            .flat_map(|row| (0..maze.cols()).filter_map(move |col| factory.at(row, col)))
            .filter(|&lower| {
                let Some(upper) = factory.at(lower.row + band, lower.col) else {
                    return false;
                };
                maze[lower] == OPEN
                    && maze[upper] == OPEN
                    && !ends.contains(&lower)
                    && !ends.contains(&upper)
                    && maze.live(lower).is_none()
                    && maze.live(upper).is_none()
            })
            .collect();
        random.shuffle(&mut spots);
        let mut laid: Vec<Node> = vec![];
        for spot in spots {
            if laid.len() == per_pair {
                break;
            }
            if laid
                .iter()
                .all(|other| other.row.abs_diff(spot.row).max(other.col.abs_diff(spot.col)) > 2)
            {
                laid.push(spot);
            }
        }
        for spot in laid {
            maze.set_stair(spot, true);
        }
    }
}

/// The cell on `floor` nearest the place `node` has on its own floor, still blocked, for a
/// generator to start that floor from.
pub(crate) fn same_place(maze: &Maze, node: Node, floor: usize) -> Option<Node> {
    let band = maze.floor_band();
    let row = floor * band + node.row % band;
    let factory = maze.factory();
    let rows = maze.floor_rows(floor);
    rows.clone()
        .flat_map(|r| (0..maze.cols()).map(move |c| (r, c)))
        .filter(|&(r, c)| maze.data[r][c] == crate::maze::BLOCK)
        .min_by_key(|&(r, c)| r.abs_diff(row) + c.abs_diff(node.col))
        .and_then(|(r, c)| factory.at(r, c))
}
