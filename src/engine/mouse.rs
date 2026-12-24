//! Micromouse: a mouse learns a maze of rooms, goes back to the start and runs the shortest route it found.
//! Clock-free; the front end keeps the time.

use super::SolverKind;
use crate::maze::{BLOCK, Maze, OPEN, Random};
use crate::micromouse;
use std::collections::VecDeque;
use std::rc::Rc;

/// The sides of a room, clockwise from the top, and the way across each.
pub(super) const SIDES: usize = 4;
const ACROSS: [(isize, isize); SIDES] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
/// Farther than any route.
const NEVER: u32 = u32::MAX;
/// How many moves for each room of the maze a mouse going at random makes before it gives up.
const PATIENCE: usize = 100;

/// The side facing `side`.
pub(super) fn facing(side: usize) -> usize {
    (side + 2) % SIDES
}

/// A square maze as rooms with walls between them, closed all round.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Rooms {
    pub(crate) height: usize,
    pub(crate) width: usize,
    /// The cell of the first room.
    first: (usize, usize),
    /// Whether each side of each room is walled.
    walls: Vec<[bool; SIDES]>,
    pub(crate) start: usize,
    pub(crate) goals: Vec<usize>,
}

impl Rooms {
    /// Rooms with every wall standing, from the bottom left to the middle.
    pub(super) fn closed(height: usize, width: usize) -> Option<Self> {
        let (start, goals) = micromouse::contest_ends(height, width)?;
        let room = |(row, col): (usize, usize)| row * width + col;
        Some(Self {
            height,
            width,
            first: (1, 1),
            walls: vec![[true; SIDES]; height * width],
            start: room(start),
            goals: goals.into_iter().map(room).collect(),
        })
    }

    /// The rooms of a maze a micromouse map can hold, with the ends its file names; none of any other, or of one room.
    pub(crate) fn of(maze: &Maze) -> Option<Self> {
        let first = micromouse::first_room(maze)?;
        let mut rooms = Self::closed((maze.rows() - first.0).div_ceil(2), (maze.cols() - first.1).div_ceil(2))?;
        rooms.first = first;
        for room in 0..rooms.len() {
            for side in 0..SIDES {
                let open = rooms.next(room, side).is_some()
                    && rooms.between(room, side).is_some_and(|(row, col)| maze.data[row][col] == OPEN);
                rooms.walls[room][side] = !open;
            }
        }
        if let Some(ends) = &maze.ends {
            let room = |&cell: &(usize, usize)| (0..rooms.len()).find(|&room| rooms.cell(room) == cell);
            if let (Some(start), Some(goals)) = (room(&ends.start), ends.goals.iter().map(room).collect()) {
                (rooms.start, rooms.goals) = (start, goals);
            }
        }
        Some(rooms)
    }

    /// The maze these rooms are, with a cell for each wall and corner.
    pub(super) fn maze(&self) -> Maze {
        let (rows, cols) = (self.height * 2 + 1, self.width * 2 + 1);
        let mut maze = Maze::new(crate::maze::UnitShape::Square, rows, cols, BLOCK);
        // Its outer wall is made too, so the first room is one cell in.
        let rooms = Self { first: (1, 1), ..self.clone() };
        for room in 0..rooms.len() {
            let (row, col) = rooms.cell(room);
            maze.data[row][col] = OPEN;
            for side in 0..SIDES {
                if let Some((row, col)) = rooms.between(room, side).filter(|_| !rooms.wall(room, side)) {
                    maze.data[row][col] = OPEN;
                }
            }
        }
        maze.ends = Some(crate::maze::Ends {
            start: rooms.cell(rooms.start),
            goals: rooms.goals.iter().map(|&goal| rooms.cell(goal)).collect(),
        });
        maze
    }

    pub(crate) fn len(&self) -> usize {
        self.walls.len()
    }

    /// The room across `side`; none past the outer wall.
    pub(crate) fn next(&self, room: usize, side: usize) -> Option<usize> {
        let (row, col) = (room / self.width, room % self.width);
        let row = row.checked_add_signed(ACROSS[side].0).filter(|&row| row < self.height)?;
        let col = col.checked_add_signed(ACROSS[side].1).filter(|&col| col < self.width)?;
        Some(row * self.width + col)
    }

    pub(super) fn wall(&self, room: usize, side: usize) -> bool {
        self.walls[room][side]
    }

    /// Builds or takes away the wall on `side`, seen from both its rooms. The outer wall stays.
    pub(super) fn set_wall(&mut self, room: usize, side: usize, wall: bool) {
        if let Some(next) = self.next(room, side) {
            self.walls[room][side] = wall;
            self.walls[next][facing(side)] = wall;
        }
    }

    /// The cell a room is, as (row, column).
    pub(crate) fn cell(&self, room: usize) -> (usize, usize) {
        (self.first.0 + room / self.width * 2, self.first.1 + room % self.width * 2)
    }

    /// The cell between a room and what is across `side`, a wall or an opening; none where the maze has no outer wall.
    pub(crate) fn between(&self, room: usize, side: usize) -> Option<(usize, usize)> {
        let (row, col) = self.cell(room);
        let row = row.checked_add_signed(ACROSS[side].0)?;
        let col = col.checked_add_signed(ACROSS[side].1)?;
        (row < self.first.0 + self.height * 2 && col < self.first.1 + self.width * 2).then_some((row, col))
    }

    /// Moves from the nearest of `from` to every room, through the sides `open` lets by.
    pub(super) fn distances(&self, from: &[usize], open: impl Fn(usize, usize) -> bool) -> Vec<u32> {
        let mut far = vec![NEVER; self.len()];
        let mut queue: VecDeque<usize> = from.iter().copied().collect();
        for &room in from {
            far[room] = 0;
        }
        while let Some(room) = queue.pop_front() {
            for side in (0..SIDES).filter(|&side| open(room, side)) {
                if let Some(next) = self.next(room, side).filter(|&next| far[next] == NEVER) {
                    far[next] = far[room] + 1;
                    queue.push_back(next);
                }
            }
        }
        far
    }

    /// The moves of the shortest route from the start to a goal, if there is one.
    pub(crate) fn shortest(&self) -> Option<u32> {
        let far = self.distances(&[self.start], |room, side| !self.wall(room, side));
        self.goals.iter().map(|&goal| far[goal]).min().filter(|&far| far != NEVER)
    }

    /// Which way the mouse is put down: through the first opening of the start, clockwise from the top.
    pub(super) fn heading(&self) -> usize {
        (0..SIDES).find(|&side| !self.wall(self.start, side)).unwrap_or(0)
    }
}

/// How the mouse looks for the goal, seeing no farther than the sides of the room it is in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Explorer {
    /// As [`Explorer::FloodFill`], then looks on after the goal until no shorter route is possible.
    #[default]
    Auto,
    /// Heads for the goal as if what it has not seen were open.
    FloodFill,
    /// Takes ways it has not been, and turns back where there are none.
    Tremaux,
    /// Keeps a hand on a wall.
    RightHand,
    LeftHand,
    /// Takes any way but back.
    Random,
}

impl Explorer {
    pub(crate) const ALL: [Self; 6] =
        [Self::Auto, Self::FloodFill, Self::Tremaux, Self::RightHand, Self::LeftHand, Self::Random];

    /// The solver that goes about it the same way, for its name; none does as [`Explorer::Auto`].
    pub(crate) fn solver(self) -> Option<SolverKind> {
        match self {
            Self::Auto => None,
            Self::FloodFill => Some(SolverKind::FloodFill),
            Self::Tremaux => Some(SolverKind::Tremaux),
            Self::RightHand => Some(SolverKind::WallFollower),
            Self::LeftHand => Some(SolverKind::LeftWallFollower),
            Self::Random => Some(SolverKind::RandomMouse),
        }
    }
}

/// What a way of exploring remembers besides the walls.
#[derive(Debug, Clone)]
enum Memory {
    /// Nothing: the walls are all it goes by. Whether it looks on after the goal.
    Walls {
        looks_on: bool,
    },
    /// The rooms from the start to the one it goes to, less those it turned back from.
    Trail(Vec<usize>),
    /// The hand's side, in quarter turns clockwise from ahead, and by which headings it has been in each room.
    Hand {
        hand: usize,
        been: Vec<[bool; SIDES]>,
    },
    Chance(Random),
}

impl Memory {
    fn new(explorer: Explorer, rooms: &Rooms) -> Self {
        let hand = |hand: usize| Self::Hand {
            hand,
            been: vec![[false; SIDES]; rooms.len()],
        };
        match explorer {
            Explorer::Auto => Self::Walls { looks_on: true },
            Explorer::FloodFill => Self::Walls { looks_on: false },
            Explorer::Tremaux => Self::Trail(vec![rooms.start]),
            Explorer::RightHand => hand(1),
            Explorer::LeftHand => hand(SIDES - 1),
            // The same walk each time in the same maze.
            Explorer::Random => Self::Chance(Random::new(0)),
        }
    }

    /// Takes back what a step changed.
    fn undo(&mut self, change: Change) {
        match (self, change) {
            (Self::Trail(trail), Change::Longer) => {
                trail.pop();
            }
            (Self::Trail(trail), Change::Shorter(room)) => trail.push(room),
            (Self::Hand { been, .. }, Change::Been(room, heading)) => been[room][heading] = false,
            (Self::Chance(random), Change::Drawn(before)) => *random = before,
            _ => {}
        }
    }
}

/// What a step changed in the [`Memory`].
#[derive(Debug, Clone)]
enum Change {
    None,
    /// The trail got a room.
    Longer,
    /// The trail lost its last room.
    Shorter(usize),
    /// It was in a room by a heading for the first time.
    Been(usize, usize),
    /// The generator before it drew.
    Drawn(Random),
}

/// What the mouse is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// Looking for the goal, then for a shorter way to it.
    Exploring,
    /// Going back to the start.
    Returning,
    /// Running the shortest route.
    Fast,
    /// At the goal after the speed run.
    Done,
    /// Every room it can reach is seen, and no goal is among them.
    NoWay,
    /// Back where it was with its hand on the same wall, so it never comes to a goal.
    Circling,
    /// Out of patience after going at random.
    Tired,
}

/// What a part of the run took.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    /// From a room to the next.
    pub(crate) moves: usize,
    /// Quarter turns.
    pub(crate) turns: usize,
}

/// The mouse, and all it knows.
#[derive(Debug, Clone)]
pub(crate) struct Mouse {
    at: usize,
    heading: usize,
    part: Part,
    /// Whether it has been at a goal.
    reached: bool,
    /// Whether each side of each room is walled, once seen.
    known: Vec<[Option<bool>; SIDES]>,
    visited: Vec<bool>,
    memory: Memory,
    /// The side it is leaving the room by, for those that choose once a room; which is at hand changes as it turns.
    leaving: Option<usize>,
    /// What exploring, returning and the speed run took.
    tallies: [Tally; 3],
    /// The rooms of the speed run, and how far along it is.
    route: Rc<[usize]>,
    along: usize,
    /// How far each room is from what it heads for, as last worked out; none once it learns more.
    far: Option<Rc<Vec<u32>>>,
}

/// What a step changed, to take it back.
#[derive(Debug, Clone)]
pub(crate) struct Before {
    at: usize,
    heading: usize,
    part: Part,
    reached: bool,
    tallies: [Tally; 3],
    route: Rc<[usize]>,
    along: usize,
    /// The sides seen first in this step.
    learned: Vec<(usize, usize)>,
    /// Whether the room it came to was new.
    new_room: bool,
    leaving: Option<usize>,
    change: Change,
}

impl Before {
    /// The room it was in.
    pub(crate) fn at(&self) -> usize {
        self.at
    }

    pub(crate) fn heading(&self) -> usize {
        self.heading
    }

    /// The sides it saw for the first time, each of a room.
    pub(crate) fn learned(&self) -> &[(usize, usize)] {
        &self.learned
    }
}

impl Mouse {
    /// A mouse on the start. It knows how large the maze is, so the outer wall too, and what it sees from there.
    pub(crate) fn new(rooms: &Rooms, explorer: Explorer) -> Self {
        let mut known = vec![[None; SIDES]; rooms.len()];
        for (room, sides) in known.iter_mut().enumerate() {
            for (side, known) in sides.iter_mut().enumerate() {
                *known = rooms.next(room, side).is_none().then_some(true);
            }
        }
        let mut visited = vec![false; rooms.len()];
        visited[rooms.start] = true;
        let mut mouse = Self {
            at: rooms.start,
            heading: rooms.heading(),
            part: Part::Exploring,
            reached: false,
            known,
            visited,
            memory: Memory::new(explorer, rooms),
            leaving: None,
            tallies: Default::default(),
            route: Rc::from([]),
            along: 0,
            far: None,
        };
        mouse.look(rooms);
        mouse.settle(rooms);
        mouse
    }

    pub(crate) fn at(&self) -> usize {
        self.at
    }

    /// The side it faces, clockwise from the top.
    pub(crate) fn heading(&self) -> usize {
        self.heading
    }

    pub(crate) fn part(&self) -> Part {
        self.part
    }

    pub(crate) fn finished(&self) -> bool {
        matches!(self.part, Part::Done | Part::NoWay | Part::Circling | Part::Tired)
    }

    /// What exploring, returning and the speed run took so far.
    pub(crate) fn tallies(&self) -> [Tally; 3] {
        self.tallies
    }

    pub(crate) fn visited(&self, room: usize) -> bool {
        self.visited[room]
    }

    /// Whether the side is walled, once the mouse has seen it.
    pub(crate) fn known(&self, room: usize, side: usize) -> Option<bool> {
        self.known[room][side]
    }

    /// One room on, or a quarter turn; none once it has finished.
    pub(crate) fn step(&mut self, rooms: &Rooms) -> Option<Before> {
        if self.finished() {
            return None;
        }
        let mut before = Before {
            at: self.at,
            heading: self.heading,
            part: self.part,
            reached: self.reached,
            tallies: self.tallies,
            route: self.route.clone(),
            along: self.along,
            learned: vec![],
            new_room: false,
            leaving: self.leaving,
            change: Change::None,
        };
        let part = match self.part {
            Part::Exploring => 0,
            Part::Returning => 1,
            _ => 2,
        };
        let toward = self.toward(rooms);
        // What is behind is unseen until it turns, so it never walks through a side it has not seen.
        if toward == self.heading && self.known[self.at][toward] == Some(false) {
            self.at = rooms.next(self.at, toward).unwrap_or(self.at);
            self.along += usize::from(self.part == Part::Fast);
            self.tallies[part].moves += 1;
            self.leaving = None;
            before.new_room = !std::mem::replace(&mut self.visited[self.at], true);
        } else {
            let left = (self.heading + SIDES - 1) % SIDES;
            self.heading = if toward == left { left } else { (self.heading + 1) % SIDES };
            self.tallies[part].turns += 1;
        }
        before.learned = self.look(rooms);
        before.change = self.settle(rooms);
        Some(before)
    }

    /// Takes the last step back, given what [`Mouse::step`] returned for it.
    pub(crate) fn back(&mut self, rooms: &Rooms, before: Before) {
        if before.new_room {
            self.visited[self.at] = false;
        }
        for (room, side) in before.learned {
            self.know(rooms, room, side, None);
        }
        self.at = before.at;
        self.heading = before.heading;
        self.part = before.part;
        self.reached = before.reached;
        self.tallies = before.tallies;
        self.route = before.route;
        self.along = before.along;
        self.leaving = before.leaving;
        self.memory.undo(before.change);
        self.far = None;
    }

    /// The shortest way from the start to a goal through openings it has seen, with the fewest turns of those as
    /// short; empty while it knows none.
    pub(crate) fn best(&self, rooms: &Rooms) -> Vec<usize> {
        let open = |room: usize, side: usize| self.known[room][side] == Some(false);
        let far = rooms.distances(&[rooms.start], open);
        let Some(nearest) = rooms.goals.iter().map(|&goal| far[goal]).min().filter(|&far| far != NEVER) else {
            return vec![];
        };
        // The fewest turns to come into each room by each heading, room by room outward, and where from.
        let mut turns = vec![[NEVER; SIDES]; rooms.len()];
        let mut from = vec![[SIDES; SIDES]; rooms.len()];
        turns[rooms.start][rooms.heading()] = 0;
        let mut order: Vec<usize> = (0..rooms.len()).filter(|&room| far[room] < nearest).collect();
        order.sort_by_key(|&room| far[room]);
        for room in order {
            for side in (0..SIDES).filter(|&side| open(room, side)) {
                let Some(next) = rooms.next(room, side).filter(|&next| far[next] == far[room] + 1) else {
                    continue;
                };
                for (heading, so_far) in turns[room].into_iter().enumerate().filter(|&(_, turns)| turns != NEVER) {
                    let quarter = side.abs_diff(heading);
                    let taken = so_far + quarter.min(SIDES - quarter) as u32;
                    if taken < turns[next][side] {
                        turns[next][side] = taken;
                        from[next][side] = heading;
                    }
                }
            }
        }
        let last = rooms
            .goals
            .iter()
            .filter(|&&goal| far[goal] == nearest)
            .flat_map(|&goal| (0..SIDES).map(move |side| (goal, side)))
            .min_by_key(|&(goal, side)| turns[goal][side]);
        let Some((mut room, mut heading)) = last else { return vec![] };
        let mut route = vec![room];
        while room != rooms.start {
            let earlier = from[room][heading];
            room = rooms.next(room, facing(heading)).unwrap_or(rooms.start);
            heading = earlier;
            route.push(room);
        }
        route.reverse();
        route
    }

    /// Sees the walls left, right and ahead; the sides new to it come back.
    fn look(&mut self, rooms: &Rooms) -> Vec<(usize, usize)> {
        let mut learned = vec![];
        let behind = facing(self.heading);
        for side in (0..SIDES).filter(|&side| side != behind) {
            if self.known[self.at][side].is_none() {
                self.know(rooms, self.at, side, Some(rooms.wall(self.at, side)));
                learned.push((self.at, side));
            }
        }
        if !learned.is_empty() {
            self.far = None;
        }
        learned
    }

    /// Notes a side for both its rooms.
    fn know(&mut self, rooms: &Rooms, room: usize, side: usize, wall: Option<bool>) {
        self.known[room][side] = wall;
        if let Some(next) = rooms.next(room, side) {
            self.known[next][facing(side)] = wall;
        }
    }

    /// Goes on to the next part once this one is done, or chooses the way on.
    fn settle(&mut self, rooms: &Rooms) -> Change {
        let mut change = Change::None;
        if self.part == Part::Exploring && !self.reached && rooms.goals.contains(&self.at) {
            self.reached = true;
            self.far = None;
        }
        if self.part == Part::Exploring {
            let next = if self.reached && !matches!(self.memory, Memory::Walls { looks_on: true }) {
                Some(Part::Returning)
            } else if matches!(self.memory, Memory::Walls { .. }) {
                // Before the goal nothing is left to try; after it nothing shorter is.
                let after = if self.reached { Part::Returning } else { Part::NoWay };
                (self.far(rooms)[self.at] == NEVER).then_some(after)
            } else if self.leaving.is_none() {
                let (way, changed) = self.choose(rooms);
                change = changed;
                self.leaving = way.ok();
                way.err()
            } else {
                None
            };
            if let Some(next) = next {
                self.part = next;
                self.far = None;
            }
        }
        if self.part == Part::Returning && self.at == rooms.start && self.heading == rooms.heading() {
            self.part = Part::Fast;
            self.route = self.best(rooms).into();
            self.along = 0;
            self.far = None;
        }
        if self.part == Part::Fast && self.along + 1 >= self.route.len() {
            self.part = Part::Done;
        }
        change
    }

    /// The side to leave a room by, or how exploring ends, and what that changed in its memory. It has seen every
    /// side that is open: what is behind is where it came from, and on the start it was put down facing an opening.
    fn choose(&mut self, rooms: &Rooms) -> (Result<usize, Part>, Change) {
        let (at, heading, known) = (self.at, self.heading, self.known[self.at]);
        let open = |turn: usize| Some((heading + turn) % SIDES).filter(|&side| known[side] == Some(false));
        match &mut self.memory {
            Memory::Walls { .. } => (Err(Part::NoWay), Change::None),
            Memory::Trail(trail) => {
                let new = |&side: &usize| rooms.next(at, side).is_some_and(|next| !self.visited[next]);
                // Straight on first, then left and right.
                if let Some(side) = [0, 3, 1, 2].into_iter().filter_map(open).find(new) {
                    trail.extend(rooms.next(at, side));
                    return (Ok(side), Change::Longer);
                }
                trail.pop();
                let back =
                    (0..SIDES).find(|&side| trail.last().is_some_and(|&room| rooms.next(at, side) == Some(room)));
                (back.ok_or(Part::NoWay), Change::Shorter(at))
            }
            Memory::Hand { hand, been } => {
                if std::mem::replace(&mut been[at][heading], true) {
                    return (Err(Part::Circling), Change::None);
                }
                let way = [*hand, 0, SIDES - *hand, 2].into_iter().find_map(open);
                (way.ok_or(Part::NoWay), Change::Been(at, heading))
            }
            Memory::Chance(random) => {
                if self.tallies[0].moves >= PATIENCE * rooms.len() {
                    return (Err(Part::Tired), Change::None);
                }
                let before = random.clone();
                let ways: Vec<usize> = [0, 3, 1].into_iter().filter_map(open).collect();
                let way = if ways.is_empty() {
                    open(2)
                } else {
                    Some(ways[random.below(ways.len())])
                };
                (way.ok_or(Part::NoWay), Change::Drawn(before))
            }
        }
    }

    /// The side to go through next, or to see next.
    fn toward(&mut self, rooms: &Rooms) -> usize {
        if self.part == Part::Fast {
            let next = self.route[self.along + 1];
            return (0..SIDES)
                .find(|&side| rooms.next(self.at, side) == Some(next))
                .unwrap_or(self.heading);
        }
        if self.part == Part::Returning && self.at == rooms.start {
            return rooms.heading();
        }
        if let Some(side) = self.leaving {
            return side;
        }
        let far = self.far(rooms);
        let here = far[self.at];
        // Straight on first, then left, right and back.
        let sides = [0, 3, 1, 2].map(|turn| (self.heading + turn) % SIDES);
        let nearer = |&side: &usize| {
            self.known[self.at][side] != Some(true) && rooms.next(self.at, side).is_some_and(|next| far[next] < here)
        };
        // Beside the side it came to see, which is behind it: any turn shows it.
        sides.into_iter().find(nearer).unwrap_or(facing(self.heading))
    }

    /// How far each room is from what it heads for, taking unseen sides as open while it explores.
    fn far(&mut self, rooms: &Rooms) -> Rc<Vec<u32>> {
        if let Some(far) = &self.far {
            return far.clone();
        }
        let maybe = |room: usize, side: usize| self.known[room][side] != Some(true);
        let sure = |room: usize, side: usize| self.known[room][side] == Some(false);
        let far = Rc::new(match (self.part, self.reached) {
            (Part::Exploring, false) => rooms.distances(&rooms.goals, maybe),
            (Part::Exploring, true) => rooms.distances(&self.to_see(rooms), maybe),
            _ => rooms.distances(&[rooms.start], sure),
        });
        self.far = Some(far.clone());
        far
    }

    /// The rooms to go to for a side that may make the route shorter; none once the best route it knows is as short
    /// as any could be.
    fn to_see(&self, rooms: &Rooms) -> Vec<usize> {
        let sure = rooms.distances(&rooms.goals, |room, side| self.known[room][side] == Some(false));
        let maybe = rooms.distances(&rooms.goals, |room, side| self.known[room][side] != Some(true));
        let mut room = rooms.start;
        if sure[room] == maybe[room] {
            return vec![];
        }
        let mut unseen = vec![];
        while maybe[room] > 0 {
            let next = (0..SIDES)
                .filter(|&side| self.known[room][side] != Some(true))
                .filter_map(|side| Some((side, rooms.next(room, side)?)))
                .filter(|&(_, next)| maybe[next] < maybe[room])
                // Sides already seen first, so it does not go to look for no gain.
                .min_by_key(|&(side, _)| self.known[room][side].is_none());
            let Some((side, next)) = next else { break };
            if self.known[room][side].is_none() {
                unseen.extend([room, next]);
            }
            room = next;
        }
        unseen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GenerateOptions, GeneratorKind, blank_maze, generate_maze};
    use crate::file::parse_maze;
    use crate::maze::UnitShape;

    /// Everything but what it can work out again.
    fn state(mouse: &Mouse) -> String {
        format!("{:?}", Mouse { far: None, ..mouse.clone() })
    }

    fn run(rooms: &Rooms) -> Mouse {
        run_as(rooms, Explorer::Auto)
    }

    /// Runs the mouse to its end, checking each step, and returns it.
    fn run_as(rooms: &Rooms, explorer: Explorer) -> Mouse {
        let mut mouse = Mouse::new(rooms, explorer);
        let mut steps = 0;
        while !mouse.finished() {
            let seen = mouse.known.clone();
            let before = mouse.step(rooms).unwrap();
            if mouse.at() != before.at() {
                let side = before.heading();
                assert_eq!(rooms.next(before.at(), side), Some(mouse.at()), "it goes the way it faces");
                assert_eq!(seen[before.at()][side], Some(false), "through a side it has seen open");
            } else {
                assert_ne!(mouse.heading(), before.heading(), "a step moves or turns");
            }
            steps += 1;
            assert!(steps < 4 * PATIENCE * rooms.len(), "it never ends");
        }
        for room in 0..rooms.len() {
            for side in 0..SIDES {
                assert!(mouse.known(room, side).is_none_or(|wall| wall == rooms.wall(room, side)));
            }
        }
        mouse
    }

    fn made(generator: GeneratorKind, (rows, cols): (usize, usize), braid: u8, seed: u32) -> Rooms {
        let mut maze = blank_maze(UnitShape::Square, rows, cols, 1.0);
        let start = maze.factory().at(0, 0).unwrap();
        let options = GenerateOptions {
            generator,
            seed,
            braid,
            ..Default::default()
        };
        generate_maze(&mut maze, &[start], None, &options);
        Rooms::of(&maze).unwrap()
    }

    #[test]
    fn the_speed_run_is_the_shortest_there_is() {
        let mut shorter_later = 0;
        for generator in [GeneratorKind::Wilson, GeneratorKind::Eller, GeneratorKind::RecursiveDivision] {
            for size in [(17, 17), (31, 31), (12, 25)] {
                for braid in [0, 60, 100] {
                    for seed in 1..=6 {
                        let rooms = made(generator, size, braid, seed);
                        let mouse = run(&rooms);
                        assert_eq!(mouse.part(), Part::Done, "{generator} {size:?} {braid} {seed}");
                        let [explored, _, fast] = mouse.tallies();
                        assert_eq!(Some(fast.moves as u32), rooms.shortest(), "{generator} {size:?} {braid} {seed}");
                        assert!(explored.moves >= fast.moves);
                        assert!(rooms.goals.contains(&mouse.at()));
                        shorter_later += usize::from(explored.moves > fast.moves);
                    }
                }
            }
        }
        assert!(shorter_later > 50, "{shorter_later}");
    }

    #[test]
    fn of_routes_as_short_it_runs_the_one_with_fewest_turns() {
        // Two ways of four moves from the bottom left to the top right: up then across, or in stairs.
        let map = "\
+---+---+---+
|         G |
+   +   +   +
|           |
+   +   +   +
| S         |
+---+---+---+
";
        let rooms = Rooms::of(&parse_maze(map).unwrap()).unwrap();
        let mouse = run(&rooms);
        let fast = mouse.tallies()[2];
        assert_eq!((fast.moves, fast.turns), (4, 1));
    }

    #[test]
    fn a_goal_walled_off_is_given_up_once_all_is_seen() {
        let map = "\
+---+---+---+
|   |       |
+   +---+   +
|   | G |   |
+   +---+   +
| S         |
+---+---+---+
";
        let rooms = Rooms::of(&parse_maze(map).unwrap()).unwrap();
        assert_eq!(rooms.shortest(), None);
        for explorer in Explorer::ALL {
            let mut mouse = run_as(&rooms, explorer);
            let end = match explorer {
                Explorer::Auto | Explorer::FloodFill | Explorer::Tremaux => Part::NoWay,
                Explorer::RightHand | Explorer::LeftHand => Part::Circling,
                Explorer::Random => Part::Tired,
            };
            assert_eq!(mouse.part(), end, "{explorer:?}");
            assert!(mouse.step(&rooms).is_none());
            assert!(mouse.best(&rooms).is_empty());
        }
    }

    #[test]
    fn without_loops_every_way_of_exploring_finds_the_only_route() {
        for generator in [GeneratorKind::Wilson, GeneratorKind::Eller, GeneratorKind::RecursiveDivision] {
            for seed in 1..=6 {
                let rooms = made(generator, (17, 17), 0, seed);
                for explorer in Explorer::ALL {
                    let mouse = run_as(&rooms, explorer);
                    assert_eq!(mouse.part(), Part::Done, "{explorer:?} {generator} {seed}");
                    assert_eq!(Some(mouse.tallies()[2].moves as u32), rooms.shortest());
                }
            }
        }
    }

    #[test]
    fn with_loops_it_runs_the_best_route_it_saw() {
        let mut longer = 0;
        for seed in 1..=20 {
            let rooms = made(GeneratorKind::Wilson, (17, 17), 100, seed);
            for explorer in [Explorer::FloodFill, Explorer::Tremaux, Explorer::Random] {
                let mouse = run_as(&rooms, explorer);
                assert_eq!(mouse.part(), Part::Done, "{explorer:?} {seed}");
                let moves = mouse.tallies()[2].moves;
                assert_eq!(moves + 1, mouse.best(&rooms).len());
                let shortest = rooms.shortest().unwrap() as usize;
                assert!(moves >= shortest);
                longer += usize::from(moves > shortest);
            }
        }
        assert!(longer > 0, "never longer than the shortest, so this shows nothing");
    }

    #[test]
    fn auto_looks_on_where_flood_fill_goes_back() {
        let mut shorter = 0;
        for seed in 1..=20 {
            let rooms = made(GeneratorKind::Wilson, (17, 17), 100, seed);
            let [auto, plain] =
                [Explorer::Auto, Explorer::FloodFill].map(|explorer| run_as(&rooms, explorer).tallies());
            assert!(auto[0].moves >= plain[0].moves && auto[2].moves <= plain[2].moves, "{seed}");
            shorter += usize::from(auto[2].moves < plain[2].moves);
        }
        assert!(shorter > 0, "looking on never paid, so this shows nothing");
    }

    #[test]
    fn a_step_back_undoes_a_step() {
        for explorer in Explorer::ALL {
            let rooms = made(GeneratorKind::Wilson, (17, 17), 60, 3);
            let mut mouse = Mouse::new(&rooms, explorer);
            let (mut states, mut befores) = (vec![state(&mouse)], vec![]);
            while let Some(before) = mouse.step(&rooms) {
                befores.push(before);
                states.push(state(&mouse));
            }
            assert!(states.len() > 20, "{explorer:?} {}", states.len());
            // All the way back, then on again: the same steps.
            for before in befores.into_iter().rev() {
                states.pop();
                mouse.back(&rooms, before);
                assert_eq!(&state(&mouse), states.last().unwrap(), "{explorer:?}");
            }
            assert_eq!(run_as(&rooms, explorer).tallies(), {
                while mouse.step(&rooms).is_some() {}
                mouse.tallies()
            });
        }
    }

    #[test]
    fn rooms_are_read_with_or_without_the_outer_wall_and_written_back() {
        let open = made(GeneratorKind::Eller, (17, 17), 0, 5);
        assert_eq!((open.height, open.width, open.first), (9, 9, (0, 0)));
        assert_eq!(open.between(0, 0), None);
        let maze = open.maze();
        let walled = Rooms::of(&maze).unwrap();
        assert_eq!((walled.first, &walled.walls), ((1, 1), &open.walls));
        assert_eq!((walled.start, &walled.goals), (open.start, &open.goals));
        assert_eq!(walled.between(0, 0), Some((0, 1)));
        assert_eq!(Rooms::of(&Maze::new(UnitShape::Hexagon, 5, 5, OPEN)), None);
        assert_eq!(Rooms::of(&Maze::new(UnitShape::Square, 1, 1, OPEN)), None, "one room");
    }
}
