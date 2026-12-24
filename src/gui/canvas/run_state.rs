//! The canvas's side of the effects along a run: what it tells and asks its [`Run`].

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
        if self.run.set_clocks(run, motion) {
            self.repaint_all();
        } else if self.run.transitioning() {
            self.repaint_transitions();
            self.run.retire_transitions();
        }
    }

    /// Fades cells between colours over `seconds`, or not at all. With `sweeps`, the cells a build opens one after the
    /// other take theirs from where they join.
    pub(in crate::gui) fn set_transitions(&mut self, seconds: Option<f32>, along: Along, sweeps: bool) {
        self.run.transition_effects = along;
        self.run.sweeps = sweeps && seconds.is_some();
        self.run.set_transition_duration(seconds);
        if seconds.is_none() && self.run.transitioning() {
            self.repaint_transitions();
            self.run.clear_transitions();
        }
    }

    pub(in crate::gui) fn transitioning(&self) -> bool {
        self.run.transitioning()
    }

    /// Notes a cell's mark changing from `old` to `new`, for the effects along the run.
    pub(super) fn note_change(&mut self, index: usize, old: Option<Mark>, new: Option<Mark>) {
        self.run.note_change(index, self.centres[index], old, new);
    }

    /// Every cell's colour as drawn now, before the effects.
    pub(in crate::gui) fn colours(&self) -> Vec<Color32> {
        let scene = self.scene(Rect::ZERO);
        (0..self.marks.len()).map(|index| scene.fill_of(index)).collect()
    }

    /// Turns the cells from the colours `before` to their own over a second, as a watched build ends.
    /// Flow's flood crosses the new maze from `start` meanwhile.
    pub(in crate::gui) fn settle_from(&mut self, before: Vec<Color32>, start: Option<Node>) {
        if before.len() == self.marks.len() {
            let flood = start.map(|start| self.distances_from(start));
            self.run.settle(before, flood);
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
        self.run.is_flooding()
    }

    /// Whether the cells are still turning to their own colours.
    pub(in crate::gui) fn is_settling(&self) -> bool {
        self.run.is_settling()
    }

    /// Puts in the maze a build has just made, keeping what its effects need to fade out as a
    /// solve's do: when each cell was reached, the ripples, and the marks it left.
    pub(in crate::gui) fn finish_maze(&mut self, maze: Maze) {
        let left = self.marks.clone();
        let past = self.run.take_past();
        self.set_maze(maze);
        self.run.keep_past(past, left);
    }

    /// The motion clock, in seconds.
    pub(in crate::gui) fn motion(&self) -> f32 {
        self.run.motion()
    }

    /// Keeps the paused newest cell `cell` alive: it starts a ripple as often as ripples may start
    /// and, with `pop`, grows again every [`PAUSED_POP_SECONDS`](crate::gui::lighting::PAUSED_POP_SECONDS).
    pub(in crate::gui) fn pulse_at(&mut self, cell: Node, ripple: bool, pop: bool) {
        let index = cell.row * self.maze.cols() + cell.col;
        let Some(&centre) = self.centres.get(index) else { return };
        self.run.pulse_at(index, centre, ripple, pop);
    }

    /// Notes `cells` as just reached, for the trail, with a ripple from the last once the one before has had its gap. For
    /// what passes several cells between two frames, so that the marks alone do not show them all.
    pub(in crate::gui) fn pass(&mut self, cells: &[Node]) {
        for index in cells.iter().map(|cell| cell.row * self.maze.cols() + cell.col) {
            self.run.reach(index);
        }
        self.ripple_from(cells.last().copied());
    }

    /// Forgets that `cells` were reached, as a step back leaves them.
    pub(in crate::gui) fn unpass(&mut self, cells: &[Node]) {
        let cols = self.maze.cols();
        self.run.step_back(cells.iter().map(|cell| cell.row * cols + cell.col));
    }

    /// Whether the run reached `cell`, and when on its clock.
    #[cfg(test)]
    pub(in crate::gui) fn reached_at(&self, cell: Node) -> Option<f32> {
        Some(self.run.reached[cell.row * self.maze.cols() + cell.col]).filter(|at| at.is_finite())
    }

    /// Starts a ripple from `cell`, if there is one, once the last has had its gap.
    pub(in crate::gui) fn ripple_from(&mut self, cell: Option<Node>) {
        if let Some(cell) = cell {
            self.pulse_at(cell, true, false);
        }
    }

    /// Where the running ripples started.
    #[cfg(test)]
    pub(in crate::gui) fn pulse_centres(&self) -> Vec<Point> {
        self.run.pulses.iter().map(|&(at, _)| at).collect()
    }

    /// When the running ripples started, on the motion clock.
    #[cfg(test)]
    pub(in crate::gui) fn pulse_births(&self) -> Vec<f32> {
        self.run.pulses.iter().map(|&(_, born)| born).collect()
    }

    /// Tells the effects that follow the run's pace how many steps a second it takes.
    pub(in crate::gui) fn set_pace(&mut self, steps_per_second: f32) {
        self.run.set_pace(steps_per_second);
    }

    /// Moves the flow band on by `seconds` at `speed` route cells a second.
    pub(in crate::gui) fn advance_flow(&mut self, seconds: f32, speed: f32) {
        self.run.advance_flow(seconds, speed);
    }

    /// How many cells of its route the flow band has gone.
    #[cfg(test)]
    pub(in crate::gui) fn flow_gone(&self) -> f32 {
        self.run.flow_head.0
    }

    /// Works out what `effects` need of the marks before a lit frame.
    pub(super) fn refresh_effects(&mut self, effects: &EffectOptions) {
        if effects.along().frontier {
            self.run.refresh_frontier(&self.maze, &self.marks);
        }
    }

    /// Whether something drawn moves on its own while the run is paused, with `effects` at
    /// `motion` seconds of the motion clock: a ripple still running, a cell still growing, the
    /// cells settling, the band along a route, or the beacon or the frontier doors breathing.
    pub(in crate::gui) fn is_moving(&self, effects: &EffectOptions, motion: f32) -> bool {
        self.run.is_moving(effects, motion)
    }

    /// Sets the route the flow band travels along; an empty one leaves no band. Returns whether it changed.
    pub(in crate::gui) fn set_flow(&mut self, route: &[Node]) -> bool {
        let cols = self.maze.cols();
        let route = route.iter().map(|node| node.row * cols + node.col);
        self.run.set_flow(route, &self.centres, &self.seam)
    }
}
