//! Making a maze (the Build tab): picking its ends, generating at once or watched, and finishing.

use super::*;

impl Session {
    /// Picks a cell as a starting point for generation. Only blank grids accept these.
    pub(in crate::gui) fn pick_for_generation(&mut self, (row, col): (usize, usize), as_destination: bool) {
        if !self.draft || self.is_running() {
            return;
        }
        let Some(node) = self.canvas.node(row, col) else { return };
        self.selection
            .pick_for_generation(node, self.canvas.maze()[node], as_destination);
        self.auto_goal &= !as_destination;
        self.auto_start &= as_destination;
        self.redraw();
    }

    /// Starts from `start` until a start is picked, in place of the one the app chose before.
    pub(in crate::gui) fn choose_start(&mut self, start: Node) {
        if self.auto_start {
            self.selection.sources.clear();
        }
        if self.selection.sources.is_empty() {
            self.pick_for_generation((start.row, start.col), false);
            self.auto_start = !self.selection.sources.is_empty();
        }
    }

    pub(in crate::gui) fn generate(&mut self, options: GenerateOptions, code: Option<String>) {
        let sources = self.selection.sources.len();
        if !self.draft
            || self.is_running()
            || !options.can_start(&self.selection)
            || options.generator.refusal(self.canvas.maze(), sources).is_some()
            || options
                .symmetry_refusal(self.canvas.maze(), &self.selection.sources, self.selection.destination)
                .is_some()
        {
            return;
        }
        self.recipe = Some(Recipe {
            blank: self.canvas.maze().clone(),
            selection: self.selection.clone(),
            options,
            code,
        });
        let mut maze = self.canvas.maze().clone();
        let outcome = generate_maze(&mut maze, &self.selection.sources, self.selection.destination, &options);
        self.finish_generation(maze, outcome);
        self.seed = Some(options.seed);
    }

    pub(in crate::gui) fn animate_generate(&mut self, options: GenerateOptions, code: Option<String>) {
        if !self.draft || self.is_running() {
            return;
        }
        let seed = options.seed;
        let mut run = Generation::default();
        if run.start(self.canvas.maze().clone(), &self.selection, options) {
            self.recipe = Some(Recipe {
                blank: self.canvas.maze().clone(),
                selection: self.selection.clone(),
                options,
                code,
            });
            self.view.before_run = Some(self.canvas.maze().clone());
            self.view.steps = 0;
            self.view.watched = 0.0;
            self.view.history.clear();
            self.message = None;
            self.seed = Some(seed);
            self.view.run = Run::Generating(run);
        }
    }

    /// Shows a made maze, with the goal the engine kept its routes to and anything it could not do.
    pub(super) fn finish_generation(&mut self, maze: Maze, outcome: Outcome) {
        let made_for = outcome.goal;
        self.canvas.finish_maze(maze);
        self.stats = None;
        self.difficulty = None;
        self.view.owed = 0;
        self.view.history.clear();
        // An end the maze could not reach stays a wall, and cannot be solved from.
        let maze = self.canvas.maze();
        let starts = self.selection.sources.len();
        self.selection.sources.retain(|&node| maze[node] == OPEN);
        let start_dropped = self.selection.sources.len() < starts;
        // Without a goal of its own, the maze gets the cell farthest from the start.
        let picked = self.selection.destination;
        let goal_dropped = picked.is_some_and(|node| maze[node] != OPEN);
        let goal = picked
            .or(made_for)
            .filter(|&node| maze[node] == OPEN)
            .or_else(|| self.selection.source().and_then(|source| farthest_from(maze, source)));
        self.auto_goal = goal.is_some() && goal != picked;
        self.selection.destination = goal;
        let mut notes = outcome.notes;
        if start_dropped {
            notes.push(text::start_dropped().to_owned());
        }
        if goal_dropped {
            notes.push(if goal.is_some() {
                text::goal_moved().to_owned()
            } else {
                text::goal_dropped().to_owned()
            });
        }
        self.message = (!notes.is_empty()).then(|| notes.join(" "));
        self.canvas.apply(&self.selection.marks());
        self.draft = false;
        self.unsaved = true;
        self.view.before_run = None;
    }
}
