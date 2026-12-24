//! A watched run over time: ticking it on, pausing, stepping either way and stopping.

use super::*;

impl Session {
    pub(in crate::gui) fn toggle_pause(&mut self) {
        match &mut self.view.run {
            Run::Idle => {}
            Run::Generating(run) => run.toggle_pause(),
            Run::Solving(run) => run.toggle_pause(),
        }
    }

    /// Advances a paused run by one step.
    pub(in crate::gui) fn step(&mut self) {
        if self.is_running() && self.is_paused() {
            self.view.owed += 1;
        }
    }

    pub(in crate::gui) fn can_step_back(&self) -> bool {
        self.is_running() && self.is_paused() && self.view.history.can_go_back()
    }

    /// Takes the latest step of a paused run off the screen. Going forward again shows it again.
    pub(in crate::gui) fn step_back(&mut self) {
        if self.can_step_back() && self.view.history.back(&mut self.canvas) {
            self.view.steps -= 1;
            self.view.owed = 0;
        }
    }

    /// Stops any run and removes its traces and routes, keeping the picked cells.
    pub(in crate::gui) fn stop(&mut self) {
        if let Some(maze) = self.view.before_run.take()
            && self.is_running()
        {
            self.canvas.set_maze(maze);
        }
        self.view.run = Run::Idle;
        self.view.live = LiveSolve::default();
        self.view.steps = 0;
        self.view.budget = 0.0;
        self.view.owed = 0;
        self.view.history.clear();
        self.view.report = None;
        self.view.compared.clear();
        self.view.solved.clear();
        self.view.finale = None;
        self.view.watched = 0.0;
        self.view.heat.clear();
        self.message = None;
        self.redraw();
    }

    /// Advances the run by `steps` trace steps, which may be a fraction, and collects results.
    pub(in crate::gui) fn tick(&mut self, steps: f32, options: SolveOptions) {
        if self.is_running() && !self.is_paused() {
            self.view.budget += steps;
        }
        let whole = self.view.budget.floor() as usize;
        self.view.budget -= whole as f32;

        // A requested step runs the paused work for just that long.
        if self.view.owed > 0 && self.is_running() && self.is_paused() {
            let before = self.view.steps;
            self.toggle_pause();
            self.advance(self.view.owed, options);
            if self.is_running() {
                self.toggle_pause();
            }
            self.view.owed = self.view.owed.saturating_sub(self.view.steps - before);
            return;
        }
        self.advance(whole, options);
    }

    pub(super) fn advance(&mut self, whole: usize, options: SolveOptions) {
        match self.view.run {
            Run::Idle => self.poll_live(options),
            Run::Generating(_) => self.advance_generating(whole),
            Run::Solving(_) => self.advance_solving(whole, options),
        }
    }

    /// Shows what the live solve has found since the last frame.
    fn poll_live(&mut self, options: SolveOptions) {
        if self.draft {
            return;
        }
        let marks = self.view.live.poll_alternatives(self.canvas.maze(), &self.selection, options);
        self.canvas.apply(&marks);
        if let Some(summary) = self.view.live.take_summary() {
            self.message = Some(summary);
        }
    }

    fn advance_generating(&mut self, whole: usize) {
        let started = Instant::now();
        let Run::Generating(run) = &mut self.view.run else { return };
        if !run.is_running() {
            return;
        }
        // One at a time, to count the steps that show something.
        for _ in 0..whole {
            if self.view.history.forward(&mut self.canvas) {
                self.view.steps += 1;
                continue;
            }
            let (marks, progress) = run.poll(1, &self.selection);
            if !marks.is_empty() {
                self.view.steps += 1;
                self.view.history.record(self.canvas.apply_recorded(&marks));
            }
            match progress {
                Progress::Running if started.elapsed() >= FRAME_BUDGET => break,
                Progress::Running => {}
                Progress::Finished(made) => {
                    // The watched build's last colours turn into the new maze's.
                    let before = self.canvas.colours();
                    self.finish_generation(made.maze, made.outcome);
                    let start = self.selection.sources.first().copied();
                    self.canvas.settle_from(before, start);
                    break;
                }
                Progress::Failed => {
                    self.message = Some(text::generation_failed().to_owned());
                    break;
                }
            }
        }
    }

    fn advance_solving(&mut self, whole: usize, options: SolveOptions) {
        let started = Instant::now();
        let mut solved = false;
        let Run::Solving(run) = &mut self.view.run else { return };
        self.canvas.apply(&run.poll_alternatives(&self.selection));
        if let Some(summary) = run.take_summary() {
            self.message = Some(summary);
        }
        if !run.is_running() {
            return;
        }
        for _ in 0..whole {
            if self.view.history.forward(&mut self.canvas) {
                self.view.steps += 1;
                continue;
            }
            let (marks, progress) = run.poll(1, self.canvas.maze(), &self.selection, options);
            if !marks.is_empty() {
                self.view.steps += 1;
                self.view.history.record(self.canvas.apply_recorded(&marks));
            }
            match progress {
                Progress::Running if started.elapsed() >= FRAME_BUDGET => break,
                Progress::Running => {}
                Progress::Finished(path) => {
                    self.view.history.clear();
                    solved = true;
                    self.message = Some(if path.is_empty() {
                        text::no_path().to_owned()
                    } else {
                        text::path_of(path.len())
                    });
                    if !path.is_empty() {
                        self.view.finale = Some(Finale::Burst(self.canvas.motion()));
                    }
                    // The band along the route starts anew, even along the same route as before.
                    self.canvas.set_flow(&[]);
                    self.view.solved = path;
                    break;
                }
                Progress::Failed => {
                    self.message = Some(text::solving_failed().to_owned());
                    break;
                }
            }
        }
        if solved {
            self.describe_solve(options);
        }
    }
}
