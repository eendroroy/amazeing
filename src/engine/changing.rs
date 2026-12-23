//! A maze that does not keep still while it is walked, in Play and on Snake. Clock-free; the front end keeps the time.

use crate::maze::living::{Change, Living, LivingRefusal};
use crate::maze::{Maze, Node, Random};

/// The most changes made at once; the rest are dropped, as after the window was hidden.
const MOST_AT_ONCE: usize = 30;

/// Shifts tried for one change: about half change nothing.
const TRIES: usize = 64;

/// The changes of a maze on rooms.
#[derive(Debug, Clone)]
pub(crate) struct Changing {
    living: Living,
    random: Random,
    /// Changes due, with the part of the next one.
    due: f64,
    /// Whether the maze has changed yet.
    pub(crate) changed: bool,
}

impl Changing {
    /// Gets `maze` ready to change, first around `near`.
    pub(crate) fn of(maze: &Maze, near: Node, seed: u32) -> Result<Self, LivingRefusal> {
        Ok(Self {
            living: Living::of(maze, near)?,
            random: Random::new(seed),
            due: 0.0,
            changed: false,
        })
    }

    /// Goes on from `maze`, first around `near`: after something else changed it, or to move to another part of it.
    pub(crate) fn read_again(&mut self, maze: &Maze, near: Node) {
        if let Ok(living) = Living::of(maze, near) {
            self.living = living;
        }
    }

    /// The changes to make once `seconds` more have gone by, at `rate` a second. The cells of `keep` stay open.
    pub(crate) fn pass(&mut self, keep: &[Node], seconds: f64, rate: f64) -> Vec<Change> {
        self.due = (self.due + seconds.max(0.0) * rate).min(MOST_AT_ONCE as f64);
        let mut changes = vec![];
        while self.due >= 1.0 {
            self.due -= 1.0;
            changes.extend((0..TRIES).find_map(|_| self.living.shift(&mut self.random, keep)));
        }
        self.changed |= !changes.is_empty();
        changes
    }
}
