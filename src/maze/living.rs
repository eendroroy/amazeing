//! A perfect maze on rooms that keeps changing: Origin Shift. Every room links to a neighbour, and following the links
//! leads to one root. A shift links the root to a neighbour, which drops its own link and becomes the root, so one
//! passage opens, one closes, and there is still one way between any two rooms.

use super::generator::Rooms;
use super::{BLOCK, Maze, Node, OPEN, Random, UnitShape, Wrap};
use std::collections::VecDeque;

/// Why a maze cannot keep changing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LivingRefusal {
    /// Not rooms on every other row and column of a flat square grid, all open.
    NotRooms,
    /// More than one way between some rooms.
    Loops,
    /// Some rooms cannot be reached from others.
    Apart,
}

/// What a shift did to the cells of the maze.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Change {
    pub(crate) opened: Node,
    pub(crate) closed: Node,
}

/// The links of a perfect maze on rooms. It changes no cells itself: each [`shift`](Self::shift) tells which to change.
#[derive(Debug, Clone)]
pub(crate) struct Living {
    rooms: Rooms,
    /// The room each room links to, row by row; the root links to none.
    links: Vec<Option<usize>>,
    root: usize,
}

impl Living {
    /// Reads the links of `maze`, with the room at or just before `near` as the root.
    // Only the tests need it until Play reads mazes with it.
    #[cfg_attr(not(test), expect(dead_code))]
    pub(crate) fn of(maze: &Maze, near: Node) -> Result<Self, LivingRefusal> {
        let flat = maze.unit_shape == UnitShape::Square && maze.wrap() == Wrap::None;
        if !flat || maze.floors() > 1 || maze.is_woven() {
            return Err(LivingRefusal::NotRooms);
        }
        // The rooms line up with one of the first four cells; the wrong ones find walls where rooms would be.
        let factory = maze.factory();
        let mut refusal = LivingRefusal::NotRooms;
        for first in [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(row, col)| factory.at(row, col)) {
            match first.map(|first| Self::on(maze, Rooms::new(maze, first), near)) {
                Some(Ok(living)) => return Ok(living),
                Some(Err(found)) if found != LivingRefusal::NotRooms => refusal = found,
                _ => {}
            }
        }
        Err(refusal)
    }

    /// [`Self::of`], where the rooms are known.
    pub(super) fn on(maze: &Maze, rooms: Rooms, near: Node) -> Result<Self, LivingRefusal> {
        let count = rooms.rows * rooms.cols;
        let mut passages = 0;
        for (row, cells) in maze.data.iter().enumerate() {
            for (col, &cell) in cells.iter().enumerate() {
                match rooms.part(row, col) {
                    Part::Room if cell != OPEN => return Err(LivingRefusal::NotRooms),
                    Part::Passage if cell == OPEN => passages += 1,
                    Part::Wall if cell != BLOCK => return Err(LivingRefusal::NotRooms),
                    // A cell outside the maze can never open.
                    Part::Passage if cell != BLOCK => return Err(LivingRefusal::NotRooms),
                    _ => {}
                }
            }
        }
        if passages >= count {
            return Err(LivingRefusal::Loops);
        }
        let half = |at: usize, origin: usize, rooms: usize| (at.saturating_sub(origin) / 2).min(rooms - 1);
        let root = half(near.row, rooms.origin.0, rooms.rows) * rooms.cols + half(near.col, rooms.origin.1, rooms.cols);
        let mut links = vec![None; count];
        let mut reached = 1;
        let mut queue = VecDeque::from([root]);
        while let Some(room) = queue.pop_front() {
            let here = rooms.place(room);
            for next in rooms.next_to(here.0, here.1) {
                let index = next.0 * rooms.cols + next.1;
                if index != root && links[index].is_none() && maze[rooms.between(here, next)] == OPEN {
                    links[index] = Some(room);
                    reached += 1;
                    queue.push_back(index);
                }
            }
        }
        if reached < count {
            return Err(LivingRefusal::Apart);
        }
        Ok(Self { rooms, links, root })
    }

    /// How many rooms there are.
    pub(super) fn len(&self) -> usize {
        self.links.len()
    }

    /// Makes one shift: none if it changes no cell, or if it would close one of `keep`, which leaves all as it was.
    pub(crate) fn shift(&mut self, random: &mut Random, keep: &[Node]) -> Option<Change> {
        let from = self.rooms.place(self.root);
        let around = self.rooms.next_to(from.0, from.1).count();
        if around == 0 {
            return None;
        }
        let to = self.rooms.next_to(from.0, from.1).nth(random.below(around))?;
        let next = to.0 * self.rooms.cols + to.1;
        let old = self.links[next]?;
        let change = (old != self.root).then(|| Change {
            opened: self.rooms.between(from, to),
            closed: self.rooms.between(to, self.rooms.place(old)),
        });
        if change.is_some_and(|change| keep.contains(&change.closed)) {
            return None;
        }
        self.links[self.root] = Some(next);
        self.links[next] = None;
        self.root = next;
        change
    }
}

/// What a cell is to the rooms.
enum Part {
    Room,
    /// Between two rooms.
    Passage,
    /// Never open: a corner, or a row or column left over at the edge.
    Wall,
}

impl Rooms {
    fn part(&self, row: usize, col: usize) -> Part {
        let (Some(row), Some(col)) = (row.checked_sub(self.origin.0), col.checked_sub(self.origin.1)) else {
            return Part::Wall;
        };
        let inside = row < 2 * self.rows - 1 && col < 2 * self.cols - 1;
        match (row % 2, col % 2) {
            (0, 0) => Part::Room,
            (0, 1) | (1, 0) if inside => Part::Passage,
            _ => Part::Wall,
        }
    }

    /// The row and column of the room at `index`, counted in rooms.
    fn place(&self, index: usize) -> (usize, usize) {
        (index / self.cols, index % self.cols)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GenerateOptions, GeneratorKind, generate_maze, maze_stats};
    use clap::ValueEnum;

    fn made(generator: GeneratorKind, rows: usize, cols: usize, from: (usize, usize), seed: u32) -> Maze {
        let mut maze = Maze::new(UnitShape::Square, rows, cols, BLOCK);
        let source = maze.factory().at(from.0, from.1).unwrap();
        let options = GenerateOptions {
            generator,
            seed,
            ..Default::default()
        };
        generate_maze(&mut maze, &[source], None, &options);
        maze
    }

    fn perfect(maze: &Maze) -> bool {
        Living::of(maze, Node::default()).is_ok()
    }

    #[test]
    fn a_maze_stays_perfect_through_ten_thousand_shifts() {
        for (rows, cols, from) in [(21, 21, (0, 0)), (12, 17, (1, 1)), (5, 30, (0, 1)), (3, 3, (0, 0))] {
            let mut maze = made(GeneratorKind::BinaryTree, rows, cols, from, 3);
            let mut living = Living::of(&maze, Node::default()).unwrap();
            let random = &mut Random::new(9);
            let mut changes = 0;
            for turn in 0..10_000 {
                let Some(Change { opened, closed }) = living.shift(random, &[]) else {
                    continue;
                };
                assert_eq!((maze[opened], maze[closed]), (BLOCK, OPEN));
                maze[opened] = OPEN;
                maze[closed] = BLOCK;
                changes += 1;
                if turn % 97 == 0 {
                    assert!(perfect(&maze), "{rows}x{cols} after {turn}");
                }
            }
            assert!(perfect(&maze), "{rows}x{cols}");
            assert!(changes > 2_000, "{rows}x{cols}: {changes}");
        }
    }

    #[test]
    fn cells_to_keep_never_close() {
        let mut maze = made(GeneratorKind::Wilson, 11, 11, (0, 0), 5);
        let kept: Vec<Node> = (0..11)
            .flat_map(|row| (0..11).map(move |col| (row, col)))
            .filter_map(|(row, col)| maze.factory().at(row, col))
            .filter(|&node| maze[node] == OPEN && (node.row + node.col) % 2 == 1)
            .take(2)
            .collect();
        let mut living = Living::of(&maze, kept[0]).unwrap();
        let random = &mut Random::new(1);
        let mut changes = 0;
        for _ in 0..5_000 {
            if let Some(change) = living.shift(random, &kept) {
                maze[change.opened] = OPEN;
                maze[change.closed] = BLOCK;
                changes += 1;
            }
            assert!(kept.iter().all(|&cell| maze[cell] == OPEN));
        }
        assert!(changes > 1_000 && perfect(&maze), "{changes}");
    }

    #[test]
    fn a_row_a_column_and_one_room_have_nothing_to_change() {
        for (rows, cols) in [(1, 9), (9, 1), (1, 1), (2, 2)] {
            let maze = made(GeneratorKind::BinaryTree, rows, cols, (0, 0), 1);
            let mut living = Living::of(&maze, Node::default()).unwrap();
            let random = &mut Random::new(1);
            assert!((0..200).all(|_| living.shift(random, &[]).is_none()), "{rows}x{cols}");
        }
    }

    #[test]
    fn every_perfect_maze_on_rooms_can_change() {
        for &generator in GeneratorKind::value_variants().iter().filter(|kind| kind.works_on_rooms()) {
            // A labyrinth or a chamber need not open every room.
            if matches!(generator, GeneratorKind::Bsp | GeneratorKind::Roman | GeneratorKind::Unicursal) {
                continue;
            }
            for from in [(0, 0), (1, 1), (0, 1), (1, 0)] {
                let maze = made(generator, 15, 20, from, 4);
                assert!(perfect(&maze), "{generator} from {from:?}");
            }
        }
    }

    #[test]
    fn mazes_that_cannot_change_say_why() {
        let refusal = |maze: &Maze| Living::of(maze, Node::default()).err();
        let maze = made(GeneratorKind::Wilson, 11, 11, (0, 0), 2);
        assert_eq!(refusal(&maze), None);
        assert_eq!(refusal(&made(GeneratorKind::Dfs, 21, 21, (0, 0), 2)), Some(LivingRefusal::NotRooms));

        let passage = |maze: &Maze, value: i8| {
            (0..11)
                .flat_map(|row| (0..11).map(move |col| (row, col)))
                .filter(|(row, col)| row % 2 + col % 2 == 1)
                .find(|&(row, col)| maze.data[row][col] == value)
                .unwrap()
        };
        let mut looped = maze.clone();
        let (row, col) = passage(&maze, BLOCK);
        looped.data[row][col] = OPEN;
        assert_eq!(refusal(&looped), Some(LivingRefusal::Loops));

        let mut apart = maze.clone();
        let (row, col) = passage(&maze, OPEN);
        apart.data[row][col] = BLOCK;
        assert_eq!(refusal(&apart), Some(LivingRefusal::Apart));

        let mut masked = maze.clone();
        masked.data[1][1] = crate::maze::VOID;
        assert_eq!(refusal(&masked), Some(LivingRefusal::NotRooms));
        assert_eq!(refusal(&Maze::new(UnitShape::Square, 11, 11, BLOCK)), Some(LivingRefusal::NotRooms));
        assert_eq!(refusal(&Maze::new(UnitShape::Hexagon, 11, 11, BLOCK)), Some(LivingRefusal::NotRooms));
        assert_eq!(maze_stats(&maze).open, 71);
    }
}
