//! What the rest of the window asks of whatever walks the maze by itself: the snake on Snake, the mouse on Mouse.

use super::canvas::Glide;
use super::mouse::MouseMsg;
use super::snake::SnakeMsg;
use super::{App, Tab};
use crate::maze::Node;

/// What the playback row and its keys do to the walker.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Walk {
    Pause,
    Step,
    Back,
    Reset,
    /// Steps a second.
    Speed(f32),
}

impl Tab {
    /// Whether something walks the maze by itself here, so there are no start and goal to pick and no search to show.
    pub(super) fn has_walker(self) -> bool {
        matches!(self, Self::Snake | Self::Mouse)
    }
}

impl App {
    pub(super) fn walk(&mut self, walk: Walk) {
        if self.tab == Tab::Mouse {
            self.mouse_update(MouseMsg::Walk(walk));
        } else {
            self.snake_update(match walk {
                Walk::Pause => SnakeMsg::Pause,
                Walk::Step => SnakeMsg::Step,
                Walk::Back => SnakeMsg::Back,
                Walk::Reset => SnakeMsg::Reset,
                Walk::Speed(speed) => SnakeMsg::Speed(speed),
            });
        }
    }

    /// Whether there is one on the maze.
    pub(super) fn walker_ready(&self) -> bool {
        match self.tab {
            Tab::Mouse => self.mouse.run.is_some(),
            _ => self.snake.run.is_some(),
        }
    }

    /// Whether it counts as a run going, for the recorder and the playback row.
    pub(super) fn walker_started(&self) -> bool {
        self.snake_started() || self.mouse_started()
    }

    pub(super) fn walker_paused(&self) -> bool {
        match self.tab {
            Tab::Mouse => self.mouse.paused,
            _ => self.snake.paused,
        }
    }

    /// Pauses or plays it.
    pub(super) fn hold_walker(&mut self, hold: bool) {
        match self.tab {
            Tab::Mouse => self.mouse.paused = hold,
            _ => self.snake.paused = hold,
        }
    }

    pub(super) fn can_step_walker_back(&self) -> bool {
        match self.tab {
            Tab::Mouse => self.can_step_mouse_back(),
            _ => self.can_step_snake_back(),
        }
    }

    pub(super) fn walker_speed(&self) -> f32 {
        match self.tab {
            Tab::Mouse => self.mouse.speed,
            _ => self.snake.speed,
        }
    }

    /// The cell it is on, and whether it moves; none away from its tab.
    pub(super) fn walker_head(&self) -> Option<(Node, bool)> {
        match self.tab {
            Tab::Mouse => Some((self.mouse_node()?, self.mouse_started())),
            Tab::Snake => {
                let snake = &self.snake.run.as_ref()?.snake;
                Some((snake.head(), snake.moving()))
            }
            _ => None,
        }
    }

    /// It as drawn now, on its way between two steps.
    pub(super) fn walker_glide(&self, now: f64) -> Option<Glide> {
        match self.tab {
            Tab::Mouse => self.mouse_glide(now),
            _ => self.snake_glide(now),
        }
    }

    /// Forgets both, for a new maze; the settings of their tabs stay.
    pub(super) fn forget_walkers(&mut self) {
        self.forget_snake();
        self.forget_mouse();
    }

    /// On entering a tab: its walker ready, and the marks of the other gone.
    pub(super) fn enter_walker_tab(&mut self) {
        self.leave_mouse_tab();
        self.enter_snake_tab();
        self.enter_mouse_tab();
    }
}
