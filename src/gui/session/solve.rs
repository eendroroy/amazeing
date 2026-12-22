//! Solving a maze (the Solve tab): picking ends, solving at once or watched, difficulty and statistics.

use super::*;

impl Session {
    /// Picks an end of the route without showing the route, which waits to be asked for.
    pub(in crate::gui) fn pick_end(&mut self, (row, col): (usize, usize), as_destination: bool) {
        if self.draft || self.is_running() {
            return;
        }
        let Some(node) = self.canvas.node(row, col) else { return };
        if self
            .selection
            .pick_for_solving(node, self.canvas.maze()[node], as_destination)
            .is_empty()
        {
            return;
        }
        self.auto_goal &= !as_destination;
        self.auto_start &= as_destination;
        self.stop();
    }

    /// Picks an end of the route, and shows the route once both are chosen.
    pub(in crate::gui) fn pick_for_solving(
        &mut self,
        (row, col): (usize, usize),
        as_destination: bool,
        options: SolveOptions,
    ) {
        if self.draft || self.is_running() {
            return;
        }
        let Some(node) = self.canvas.node(row, col) else { return };
        if self
            .selection
            .pick_for_solving(node, self.canvas.maze()[node], as_destination)
            .is_empty()
        {
            return;
        }
        self.auto_goal &= !as_destination;
        self.auto_start &= as_destination;
        self.solve(options);
    }

    /// Shows the route between the picked cells at once.
    pub(in crate::gui) fn solve(&mut self, options: SolveOptions) {
        if self.draft {
            return;
        }
        self.stop();
        if self.selection.endpoints().is_none() {
            return;
        }
        let marks = self.view.live.solve(self.canvas.maze(), &self.selection, options);
        self.canvas.apply(&marks);
        if self.view.live.path_len() == 0 {
            self.message = Some(text::no_path().to_owned());
        }
        self.describe_solve(options);
    }

    pub(in crate::gui) fn animate_solve(&mut self, options: SolveOptions) {
        if self.draft {
            return;
        }
        self.stop();
        let mut run = Solving::default();
        if run.start(self.canvas.maze().clone(), &self.selection, options) {
            self.view.run = Run::Solving(run);
        }
    }

    /// Records statistics and draws the heatmap for the picked ends.
    pub(super) fn describe_solve(&mut self, options: SolveOptions) {
        let Some((source, destination)) = self.selection.endpoints() else {
            return;
        };
        let maze = self.canvas.maze();
        self.view.report = Some(solve_report(maze, source, destination, &options));
        let Some(kind) = options.heatmap else { return };
        self.view.heat = heat(maze, source, destination, &options, kind);
        // The route and the picked cells stay on top.
        let route = self
            .view
            .report
            .as_ref()
            .map(|report| report.path.as_slice())
            .unwrap_or_default();
        let marks: Vec<_> = self
            .view
            .heat
            .iter()
            .filter(|(node, _)| !self.selection.is_pinned(*node) && !route.contains(node))
            .map(|&(node, level)| (node, Mark::Heat(level)))
            .collect();
        self.canvas.apply(&marks);
    }

    /// How hard the walk between the picked ends is, once there is a made maze and both ends.
    pub(in crate::gui) fn maze_difficulty(&mut self) -> Option<Difficulty> {
        if self.draft || self.is_running() {
            return None;
        }
        let ends = self.selection.endpoints()?;
        match self.difficulty {
            Some((rated, difficulty)) if rated == ends => difficulty,
            _ => {
                let difficulty = rate(self.canvas.maze(), ends.0, ends.1);
                self.difficulty = Some((ends, difficulty));
                difficulty
            }
        }
    }

    /// Statistics of the maze, once there is one.
    pub(in crate::gui) fn maze_stats(&mut self) -> Option<MazeStats> {
        if self.draft {
            return None;
        }
        Some(*self.stats.get_or_insert_with(|| maze_stats(self.canvas.maze())))
    }
}
