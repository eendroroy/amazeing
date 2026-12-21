//! Effects state over a run: the clocks, the run's changes, pulses, flow and the frontier.

use super::*;

impl Canvas {
    /// Sets both clocks to `seconds`, as they run while nothing is paused.
    #[cfg(test)]
    pub(in crate::gui) fn set_clock(&mut self, seconds: f32) {
        self.set_clocks(seconds, seconds);
    }

    /// Sets the run's clock and the motion clock, in seconds; marks applied from now on arrive at
    /// these times.
    pub(in crate::gui) fn set_clocks(&mut self, run: f32, motion: f32) {
        self.clock = run;
        self.motion = motion;
        if let Some((_, start)) = self.settling {
            if motion - start >= FADE_OUT_SECONDS {
                self.settling = None;
                self.flood = None;
            }
            self.repaint_all();
        }
    }

    /// Notes a cell's mark changing from `old` to `new`, for the effects along the run.
    pub(super) fn note_change(&mut self, index: usize, old: Option<Mark>, new: Option<Mark>) {
        // The snake's head reaches cells as a search does, for the same effects, but ripples start from its food.
        let visiting = |mark: Option<Mark>| matches!(mark, Some(Mark::Visiting(_) | Mark::SnakeHead));
        if visiting(new) && !visiting(old) {
            self.reached[index] = self.clock;
            self.born[index] = self.motion;
            let head = matches!(new, Some(Mark::SnakeHead));
            if !head && self.pulses.last().is_none_or(|&(_, born)| self.motion - born >= PULSE_GAP) {
                self.pulses.push((self.centres[index], self.motion));
                if self.pulses.len() > MOST_PULSES {
                    self.pulses.remove(0);
                }
            }
        }
        self.frontier = None;
    }

    /// Forgets what the effects along the run kept of the last run.
    pub(super) fn forget_run(&mut self) {
        self.reached.fill(f32::NEG_INFINITY);
        self.born.fill(f32::NEG_INFINITY);
        self.frontier = None;
        self.pulses.clear();
        self.left = None;
        self.settling = None;
        self.flood = None;
    }

    /// Every cell's colour as drawn now, before the effects.
    pub(in crate::gui) fn colours(&self) -> Vec<Color32> {
        (0..self.marks.len()).map(|index| self.fill_of(index)).collect()
    }

    /// Turns the cells from the colours `before` to their own over a second, as a watched build ends.
    /// Flow's flood crosses the new maze from `start` meanwhile.
    pub(in crate::gui) fn settle_from(&mut self, before: Vec<Color32>, start: Option<Node>) {
        if before.len() == self.marks.len() {
            self.settling = Some((before, self.motion));
            self.flood = start.map(|start| self.distances_from(start));
            self.repaint_all();
        }
    }

    /// The cells a step from `cell` reaches, tunnels taken, by index.
    pub(in crate::gui) fn links(&self, cell: usize) -> Vec<usize> {
        let cols = self.maze.cols();
        let Some(node) = self.maze.factory().at(cell / cols, cell % cols) else {
            return vec![];
        };
        self.maze.linked(node).map(|next| next.row * cols + next.col).collect()
    }

    /// How far each open cell lies from `start`, in steps through open cells, as a share of the
    /// farthest; NaN for the rest.
    pub(super) fn distances_from(&self, start: Node) -> Vec<f32> {
        let cols = self.maze.cols();
        let open = |cell: usize| self.maze.data[cell / cols][cell % cols] != BLOCK;
        let mut steps = vec![f32::NAN; self.marks.len()];
        let first = start.row * cols + start.col;
        steps[first] = 0.0;
        let mut queue = std::collections::VecDeque::from([first]);
        while let Some(cell) = queue.pop_front() {
            for next in self.links(cell) {
                if steps[next].is_nan() && open(next) {
                    steps[next] = steps[cell] + 1.0;
                    queue.push_back(next);
                }
            }
        }
        let farthest = steps.iter().copied().filter(|d| !d.is_nan()).fold(0.0, f32::max).max(1.0);
        steps.into_iter().map(|d| d / farthest).collect()
    }

    /// Whether Flow's flood is crossing a just-built maze.
    pub(in crate::gui) fn is_flooding(&self) -> bool {
        self.flood.is_some() && self.settling.is_some()
    }

    /// Whether the cells are still turning to their own colours.
    pub(in crate::gui) fn is_settling(&self) -> bool {
        self.settling.is_some()
    }

    /// Puts in the maze a build has just made, keeping what its effects need to fade out as a
    /// solve's do: when each cell was reached, the ripples, and the marks it left.
    pub(in crate::gui) fn finish_maze(&mut self, maze: Maze) {
        let left = self.marks.clone();
        let (reached, born) = (std::mem::take(&mut self.reached), std::mem::take(&mut self.born));
        let pulses = std::mem::take(&mut self.pulses);
        self.set_maze(maze);
        (self.reached, self.born, self.pulses, self.left) = (reached, born, pulses, Some(left));
    }

    /// The motion clock, in seconds.
    pub(in crate::gui) fn motion(&self) -> f32 {
        self.motion
    }

    /// Keeps the paused newest cell `cell` alive: it starts a ripple as often as ripples may start
    /// and, with `pop`, grows again every [`PAUSED_POP_SECONDS`](crate::gui::lighting::PAUSED_POP_SECONDS).
    pub(in crate::gui) fn pulse_at(&mut self, cell: Node, ripple: bool, pop: bool) {
        let index = cell.row * self.maze.cols() + cell.col;
        let Some(&centre) = self.centres.get(index) else { return };
        if ripple && self.pulses.last().is_none_or(|&(_, born)| self.motion - born >= PULSE_GAP) {
            self.pulses.push((centre, self.motion));
            if self.pulses.len() > MOST_PULSES {
                self.pulses.remove(0);
            }
        }
        if pop && self.motion - self.born[index] >= crate::gui::lighting::PAUSED_POP_SECONDS {
            self.born[index] = self.motion;
        }
    }

    /// Starts a ripple from one of `cells` once the last has had its gap, taking them in turn.
    pub(in crate::gui) fn ripple_from(&mut self, cells: &[Node]) {
        if cells.is_empty() || self.pulses.last().is_some_and(|&(_, born)| self.motion - born < PULSE_GAP) {
            return;
        }
        let cell = cells[(self.motion / PULSE_GAP) as usize % cells.len()];
        self.pulse_at(cell, true, false);
    }

    /// Where the running ripples started.
    #[cfg(test)]
    pub(in crate::gui) fn pulse_centres(&self) -> Vec<Point> {
        self.pulses.iter().map(|&(at, _)| at).collect()
    }

    /// Moves the flow band on by `seconds` at `speed` route cells a second.
    pub(in crate::gui) fn advance_flow(&mut self, seconds: f32, speed: f32) {
        if !self.flow.is_empty() {
            self.flow_head = (self.flow_head.0 + seconds * speed, speed);
        }
    }

    /// Whether something drawn moves on its own while the run is paused, with `effects` at
    /// `motion` seconds of the motion clock: a ripple still running, a cell still growing, the
    /// cells settling, the band along a route, or the beacon or the frontier doors breathing.
    pub(in crate::gui) fn is_moving(&self, effects: &EffectOptions, motion: f32) -> bool {
        let shown = effects.effects;
        let age = |born: f32| motion - born;
        let rippling = shown.ripple && self.pulses.iter().any(|&(_, born)| age(born) < PULSE_SECONDS);
        let popping = shown.along.pop && self.born.iter().any(|&born| (0.0..effects::POP_SECONDS).contains(&age(born)));
        let flowing = shown.along.flow && !self.flow.is_empty();
        let breathing = (shown.along.beacon || shown.along.frontier) && !shown.calm;
        rippling || popping || flowing || breathing || self.settling.is_some()
    }

    /// Works out the open doors a solve left behind: cells it is done with, not among those it is
    /// visiting now, that still have an open neighbour it has not reached.
    pub(super) fn refresh_frontier(&mut self) {
        if self.frontier.is_some() {
            return;
        }
        let grid = self.maze.grid();
        let cols = self.maze.cols();
        let marks = &self.marks;
        let reached = |mark: Option<Mark>| matches!(mark, Some(Mark::Traversed));
        let unreached = |cell: usize| {
            self.maze.data[cell / cols][cell % cols] == OPEN && matches!(marks[cell], None | Some(Mark::Destination))
        };
        let frontier = (0..marks.len())
            .map(|cell| reached(marks[cell]) && grid.neighbours(cell).into_iter().any(unreached))
            .collect();
        self.frontier = Some(frontier);
    }

    /// Sets the route the flow band travels along; an empty one leaves no band. Returns whether it changed.
    pub(in crate::gui) fn set_flow(&mut self, route: &[Node]) -> bool {
        let cols = self.maze.cols();
        let indices = route.iter().map(|node| node.row * cols + node.col);
        if self.flow.len() == route.len() && self.flow.iter().map(|&(index, _)| index).eq(indices.clone()) {
            return false;
        }
        let mut along = 0.0;
        let mut last: Option<usize> = None;
        self.flow = indices
            .map(|index| {
                if let Some(last) = last {
                    let ((x0, y0), (x1, y1)) = (self.centres[last], self.centres[index]);
                    along += (x1 - x0).hypot(y1 - y0);
                }
                last = Some(index);
                (index, along)
            })
            .collect();
        self.flow_at.clear();
        self.flow_index.clear();
        self.flow_head = (0.0, self.flow_head.1);
        if !self.flow.is_empty() {
            self.flow_at.resize(self.marks.len(), f32::NAN);
            self.flow_index.resize(self.marks.len(), f32::NAN);
            for (place, &(index, along)) in self.flow.iter().enumerate() {
                self.flow_at[index] = along;
                self.flow_index[index] = place as f32;
            }
        }
        true
    }
}
