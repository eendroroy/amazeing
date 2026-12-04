//! The steps of a run that has been shown, so that it can be gone through backwards.

use crate::gui::canvas::{Canvas, Change};
use std::collections::VecDeque;

/// Cell changes kept; the oldest steps are forgotten beyond this.
const KEPT_CHANGES: usize = 2_000_000;

#[derive(Default)]
pub(super) struct History {
    /// Steps shown on the canvas, oldest first.
    shown: VecDeque<Vec<Change>>,
    /// Steps gone back over, the next one to show again last.
    ahead: Vec<Vec<Change>>,
    /// Cell changes held in `shown`.
    held: usize,
}

impl History {
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) fn can_go_back(&self) -> bool {
        !self.shown.is_empty()
    }

    /// Records a newly shown step.
    pub(super) fn record(&mut self, changes: Vec<Change>) {
        self.held += changes.len();
        self.shown.push_back(changes);
        while self.held > KEPT_CHANGES {
            let Some(oldest) = self.shown.pop_front() else { break };
            self.held -= oldest.len();
        }
    }

    /// Takes the latest step off the canvas.
    pub(super) fn back(&mut self, canvas: &mut Canvas) -> bool {
        let Some(changes) = self.shown.pop_back() else {
            return false;
        };
        self.held -= changes.len();
        canvas.replay(&changes, true);
        self.ahead.push(changes);
        true
    }

    /// Shows again a step that was gone back over.
    pub(super) fn forward(&mut self, canvas: &mut Canvas) -> bool {
        let Some(changes) = self.ahead.pop() else {
            return false;
        };
        canvas.replay(&changes, false);
        self.record(changes);
        true
    }
}
