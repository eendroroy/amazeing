//! The side panel: the Build, Solve and Play tasks, each with one main button at the bottom.

use super::menus::Tool;
use super::pickers;
use super::race::{MAX_LANES, Race};
use super::{App, Discard, Tab};
use crate::engine::{SolveReport, SolverKind, ratio, solve_report};
use crate::maze::Node;
use clap::ValueEnum;
use eframe::egui;

/// What makes one blank grid differ from another.
pub(super) type GridKey = (crate::maze::UnitShape, usize, usize, String, usize);

impl App {
    pub(super) fn side_panel(&mut self, ui: &mut egui::Ui) {
        let before = self.tab;
        // Short enough that a slider, its value and its name fit the panel.
        ui.spacing_mut().slider_width = 80.0;
        ui.horizontal(|ui| {
            for (tab, name) in [(Tab::Build, "Build"), (Tab::Solve, "Solve"), (Tab::Play, "Play")] {
                ui.selectable_value(&mut self.tab, tab, name);
            }
        });
        ui.separator();
        if self.tab != before {
            self.enter_tab(before);
        }
        // Fog belongs to its tab.
        if self.tab != Tab::Play
            && let Some(session) = &mut self.session
        {
            session.set_fog(None);
        }
        egui::Panel::bottom("action").show(ui, |ui| {
            ui.add_space(4.0);
            match self.tab {
                Tab::Build => self.build_actions(ui),
                Tab::Solve => self.solve_actions(ui),
                Tab::Play => self.play_actions(ui),
            }
        });
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| match self.tab {
            Tab::Build => self.build_tab(ui),
            Tab::Solve => self.solve_tab(ui),
            Tab::Play => self.play_tab(ui),
        });
    }

    /// The start and goal stay with the maze; only runs belong to a tab.
    fn enter_tab(&mut self, before: Tab) {
        self.race = None;
        if self.tab == Tab::Play && self.tool.edits() {
            self.tool = Tool::Start;
        }
        let Some(session) = &mut self.session else { return };
        if before == Tab::Play && session.play.is_some() {
            session.stop();
        }
        if self.tab == Tab::Play && session.selection.endpoints().is_none() {
            session.pick_challenge_ends();
        }
        if self.tab == Tab::Solve && !session.is_running() {
            session.solve(self.solve.options());
        }
    }

    /// Draws the route again after a setting that changes it.
    pub(super) fn resolve(&mut self) {
        self.race = None;
        if let Some(session) = &mut self.session
            && !session.is_running()
            && session.play.is_none()
        {
            session.solve(self.solve.options());
        }
    }

    pub(super) fn grid_key(&self) -> GridKey {
        (
            self.create.shape,
            self.create.rows,
            self.create.cols,
            self.create.mask.trim().to_owned(),
            self.create.mask_data.as_ref().map_or(0, Vec::len),
        )
    }

    /// Asks only when hand drawing would be lost; a seed brings a generated maze back.
    pub(super) fn request_unless_replaceable(&mut self, ctx: &egui::Context, action: Discard) {
        if self.session.as_ref().is_some_and(|s| s.unsaved && s.edited) {
            self.confirm = Some(action);
        } else {
            self.perform(ctx, action);
        }
    }

    /// Why Generate cannot run, if it cannot.
    pub(super) fn build_refusal(&self) -> Option<String> {
        let options = self.create.options();
        let session = self
            .session
            .as_ref()
            .filter(|_| self.shown_grid.as_ref() == Some(&self.grid_key()));
        if let Some(session) = session {
            if session.is_running() {
                return Some("A run is in progress; Reset stops it.".to_owned());
            }
            if let Some(reason) = options.generator.refusal(&session.canvas.maze, session.selection.sources.len()) {
                return Some(format!("{} {reason}.", options.generator));
            }
        }
        // The picks belong to the grid made from these settings.
        let Some(session) = session else {
            return Some("Press New blank grid, then pick a start.".to_owned());
        };
        if session.selection.sources.is_empty() {
            return Some("Pick a start with the Start tool.".to_owned());
        }
        let Some(goal) = session.selection.destination else {
            return Some("Pick a goal with the Goal tool.".to_owned());
        };
        session
            .selection
            .sources
            .contains(&goal)
            .then(|| "Pick a goal apart from the start.".to_owned())
    }

    /// Makes a maze from the settings, making the blank grid first if need be.
    pub(super) fn generate_maze(&mut self, animate: bool) {
        self.notice = None;
        let reuse =
            self.shown_grid.as_ref() == Some(&self.grid_key()) && self.session.as_ref().is_some_and(|s| s.draft);
        if !reuse {
            // Picks carry over to a grid of the same make.
            let picks = (self.shown_grid.as_ref() == Some(&self.grid_key()))
                .then(|| self.session.as_ref().map(|s| s.selection.clone()))
                .flatten();
            if !self.new_grid() {
                return;
            }
            if let (Some(picks), Some(session)) = (picks, &mut self.session) {
                for node in picks.sources {
                    session.pick_for_generation((node.row, node.col), false);
                }
                if let Some(node) = picks.destination {
                    session.pick_for_generation((node.row, node.col), true);
                }
            }
        }
        let Some(session) = &mut self.session else { return };
        if session.selection.sources.is_empty() || session.selection.destination.is_none() {
            return;
        }
        let options = self.create.next_options();
        if let Some(reason) = options.generator.refusal(&session.canvas.maze, session.selection.sources.len()) {
            self.error = Some(format!("{} {reason}.", options.generator));
        } else if animate {
            session.animate_generate(options);
        } else {
            session.generate(options);
        }
    }

    fn build_tab(&mut self, ui: &mut egui::Ui) {
        let before = (self.create.shape, self.create.rows, self.create.cols);
        self.create.shape_ui(ui);
        let session = self
            .session
            .as_ref()
            .filter(|_| self.shown_grid.as_ref() == Some(&self.grid_key()));
        let maze = session.map(|s| (&s.canvas.maze, s.selection.sources.len()));
        pickers::generator(ui, &mut self.create.generator, maze);
        self.create.seed_ui(ui);
        ui.checkbox(&mut self.create.multiple_routes, "Multiple routes")
            .on_hover_text("On: at least two routes from start to goal, where there is room. Off: exactly one.");
        let changed = self.create.changed_options();
        let title = if changed == 0 {
            "More options".to_owned()
        } else {
            format!("More options ({changed} changed)")
        };
        egui::CollapsingHeader::new(title)
            .id_salt("build more")
            .show(ui, |ui| self.create.more_ui(ui));
        if let Some(reason) = self.build_refusal() {
            ui.label(reason);
        }
        // A new shape or size shows at once, unless hand drawing would be lost.
        let resized = before != (self.create.shape, self.create.rows, self.create.cols);
        let free = self
            .session
            .as_ref()
            .is_none_or(|s| !s.is_running() && !(s.unsaved && s.edited));
        if resized && free {
            self.new_grid();
        }
    }

    fn build_actions(&mut self, ui: &mut egui::Ui) {
        let ready = self.build_refusal().is_none();
        let mut animate = None;
        let blank = ui.button("New blank grid").on_hover_text("Draw your own with the Open tool");
        if blank.clicked() {
            self.tool = Tool::Open;
            self.request_unless_replaceable(ui.ctx(), Discard::NewGrid);
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(ready, primary("Generate")).clicked() {
                animate = Some(false);
            }
            if ui
                .add_enabled(ready, egui::Button::new("Watch").min_size(egui::vec2(0.0, 32.0)))
                .on_hover_text("Watch it being made (Space)")
                .clicked()
            {
                animate = Some(true);
            }
        });
        if let Some(animate) = animate {
            self.request_unless_replaceable(ui.ctx(), Discard::Generate(animate));
        }
    }

    /// The chosen solver and those compared with it.
    fn solvers(&self) -> Vec<SolverKind> {
        std::iter::once(self.solve.solver).chain(self.compare.iter().copied()).collect()
    }

    pub(super) fn start_race(&mut self) {
        let solvers = self.solvers();
        let Some(session) = &mut self.session else { return };
        session.stop();
        let maze = &session.canvas.maze;
        match Race::new(maze, &session.selection, &solvers, self.solve.options(), &self.scheme) {
            Ok(race) => {
                self.race = Some(race);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    pub(super) fn watch_solve(&mut self) {
        if !self.compare.is_empty() {
            self.start_race();
        } else if let Some(session) = &mut self.session {
            session.animate_solve(self.solve.options());
        }
    }

    pub(super) fn solve_tab(&mut self, ui: &mut egui::Ui) {
        let mut changed = self.solve.solver_ui(ui);
        let mut removed = None;
        for (index, solver) in self.compare.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                changed |= pickers::solver(ui, egui::ComboBox::from_id_salt(("compare", index)), solver);
                if ui.button("×").on_hover_text("Stop comparing this one").clicked() {
                    removed = Some(index);
                }
            });
        }
        if let Some(index) = removed {
            self.compare.remove(index);
            changed = true;
        }
        let room = self.compare.len() + 1 < MAX_LANES;
        if ui.add_enabled(room, egui::Button::new("+ Compare another")).clicked() {
            let used = self.solvers();
            let next = SolverKind::value_variants().iter().find(|s| !used.contains(s));
            self.compare.extend(next);
            changed = true;
        }
        let others = self.compare.clone();
        changed |= self.solve.settings_ui(ui, &others);
        if changed {
            self.resolve();
        }
        ui.separator();
        self.results_ui(ui);
    }

    fn results_ui(&mut self, ui: &mut egui::Ui) {
        let solvers = self.solvers();
        let options = self.solve.options();
        let Some(session) = self.session.as_mut().filter(|session| !session.draft) else {
            ui.weak("Generate or open a maze to solve it.");
            return;
        };
        let Some((source, destination)) = session.selection.endpoints() else {
            ui.weak("Set a start and a goal with the tools beside the maze.");
            return;
        };
        if !session.compared.iter().map(|(solver, _)| *solver).eq(solvers.iter().copied()) {
            session.compared = solvers
                .iter()
                .map(|&solver| {
                    let options = crate::engine::SolveOptions { solver, ..options };
                    (solver, solve_report(&session.canvas.maze, source, destination, &options))
                })
                .collect();
        }
        let race = self.race.as_ref();
        egui::ScrollArea::horizontal().id_salt("results").show(ui, |ui| {
            egui::Grid::new("results table").striped(true).show(ui, |ui| {
                ui.strong("");
                for (solver, _) in &session.compared {
                    ui.strong(solver.to_string());
                }
                ui.end_row();
                let mut row = |name: &str, value: &dyn Fn(usize, &SolveReport) -> String| {
                    ui.label(name);
                    for (index, (_, report)) in session.compared.iter().enumerate() {
                        ui.label(value(index, report));
                    }
                    ui.end_row();
                };
                if let Some(race) = race {
                    row("Place", &|i, _| {
                        let place = race.lanes.get(i).and_then(|lane| lane.place);
                        place.map_or("-".to_owned(), |p| p.to_string())
                    });
                }
                row("Path", &|_, r| match r.path.len() {
                    0 => "none".to_owned(),
                    n => n.to_string(),
                });
                row("Shortest", &|_, r| r.shortest.to_string());
                row("Visited", &|_, r| r.visited.to_string());
                if session.canvas.maze.has_terrain() {
                    row("Cost", &|_, r| r.cost.map_or("-".to_owned(), |(cost, _)| cost.to_string()));
                }
                row("Time (ms)", &|_, r| format!("{:.2}", r.elapsed.as_secs_f64() * 1000.0));
            });
        });
        let solution = session.report.as_ref().map(|report| report.solution);
        let stats = session.maze_stats();
        egui::CollapsingHeader::new("About this maze").show(ui, |ui| {
            let Some(stats) = stats else { return };
            egui::Grid::new("about").show(ui, |ui| {
                let mut row = |name: &str, value: String| {
                    ui.label(name);
                    ui.label(value);
                    ui.end_row();
                };
                row("Open cells", stats.open.to_string());
                row("Dead ends", stats.dead_ends.to_string());
                row("Junctions", stats.junctions.to_string());
                row("Loops", stats.loops.to_string());
                row("Corridor length", format!("{:.1}", stats.corridor_length()));
                if let Some(solution) = solution.filter(|solution| solution.cells > 0) {
                    row("Route share", format!("{:.1}%", 100.0 * ratio(solution.cells, stats.open)));
                    row("Turns", solution.turns.to_string());
                    row("Branches", solution.branches.to_string());
                }
            });
        });
    }

    fn solve_actions(&mut self, ui: &mut egui::Ui) {
        let ready = self
            .session
            .as_ref()
            .is_some_and(|s| !s.draft && !s.is_running() && s.selection.endpoints().is_some());
        let button = ui.add_enabled(ready, primary("Watch"));
        if button.on_disabled_hover_text("Set a start and a goal first").clicked() {
            self.watch_solve();
        }
    }

    /// The cell under a click, for the Start and Goal tools.
    pub(super) fn pick_end(&mut self, cell: (usize, usize), goal: bool) {
        let options = self.solve.options();
        let Some(session) = &mut self.session else { return };
        if self.tab == Tab::Build && session.draft {
            session.pick_for_generation(cell, goal);
        } else {
            session.pick_for_solving(cell, goal, options);
        }
    }

    pub(super) fn picked(&self, goal: bool) -> Option<Node> {
        let selection = &self.session.as_ref()?.selection;
        if goal { selection.destination } else { selection.source() }
    }
}

/// The one main button of a tab.
pub(super) fn primary(name: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(name).strong())
        .selected(true)
        .min_size(egui::vec2(130.0, 32.0))
}
