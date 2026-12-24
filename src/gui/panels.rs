//! The side panel: the Build and Solve tasks, each with one main button at the bottom.

use super::canvas;
use super::forms::{Contender, CreateForm, heuristic_ui};
use super::look;
use super::maze_code;
use super::menus::Window;
use super::pickers;
use super::race::{MAX_LANES, Race};
use super::reasons::DisabledReason;
use super::session::Session;
use super::text;
use super::{App, Discard, Tab};
use crate::engine::{SolveReport, SolverKind, Symmetry, TRIES, ratio, seek, solve_report, start_cell};
use crate::maze::Node;
use clap::ValueEnum;
use eframe::egui;

/// How much of the maze's height a phone's settings cover while open.
const SHEET_SHARE: f32 = 0.6;

/// Shown instead of a number while the run that it describes is still being watched.
const WATCHED: &str = "…";

/// What makes one blank grid differ from another.
pub(super) type GridKey = (
    crate::maze::UnitShape,
    usize,
    usize,
    String,
    usize,
    crate::maze::Wrap,
    usize,
    Option<crate::engine::outline::Outline>,
    // Trims the grid, last so that keys can be compared without it.
    Symmetry,
);

/// Whether two grids differ in what symmetry trims from them, or not at all.
fn alike_but_trimmed(a: &GridKey, b: &GridKey) -> bool {
    let without = |key: &GridKey| {
        let mut key = key.clone();
        key.8 = Symmetry::None;
        key
    };
    without(a) == without(b)
}

impl App {
    pub(super) fn side_panel(&mut self, ui: &mut egui::Ui) {
        // Short enough that a slider, its value and its name fit the panel.
        ui.spacing_mut().slider_width = 80.0;
        // The tabs sit in the tool row and the main buttons in the bottom bar; the video settings
        // stay at the foot of the panel.
        if self.recorder.on {
            egui::Panel::bottom("video").show(ui, |ui| {
                ui.add_space(4.0);
                self.video_section(ui);
            });
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.tab_form(ui));
    }

    /// The side panel as a sheet along the bottom of a phone held upright: the tabs, with the view
    /// settings as a third, a toggle for the settings, which open over the maze, and the main
    /// buttons under the thumb.
    pub(super) fn sheet(&mut self, ui: &mut egui::Ui) {
        let row = egui::vec2(ui.available_width(), look::segmented_height(ui));
        ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // The toggle first, so that the tabs share what room it leaves.
            self.settings_toggle(ui);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| self.tab_row(ui, true));
        });
        self.actions_folding(ui);
    }

    /// The side panel as a drawer at the side of a phone on its side: the tabs, the settings, which
    /// scroll, and the main buttons at its foot.
    pub(super) fn drawer(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().slider_width = 80.0;
        self.tab_row(ui, true);
        egui::Panel::bottom("drawer actions").show_separator_line(false).show(ui, |ui| {
            ui.add_space(4.0);
            self.tab_actions(ui);
        });
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| self.phone_settings(ui));
    }

    /// A phone's settings: the video's, which the Video chip opens, or the tab's or the view's.
    fn phone_settings(&mut self, ui: &mut egui::Ui) {
        if self.style.sheet_video && self.recorder.on {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if ui.button(text::done()).clicked() {
                    self.close_video_page();
                }
            });
            self.video_section(ui);
            return;
        }
        if self.style.sheet_view {
            self.view_sections(ui);
        } else {
            self.tab_form(ui);
        }
    }

    /// Shows or hides the settings over the maze. Locked while recording, so nothing covers it.
    fn settings_toggle(&mut self, ui: &mut egui::Ui) {
        let locked = self.view_locked();
        let shown = ui.add_enabled(!locked, egui::Button::new(text::settings()).selected(!self.style.folded));
        let shown = shown.on_disabled_reason(text::locked_recording());
        if shown.on_hover_text(text::settings_hint()).clicked() {
            self.style.folded = !self.style.folded;
            self.style.sheet_video = false;
        }
    }

    /// Opens or closes a phone's video settings, from the Video chip.
    pub(super) fn toggle_video_page(&mut self) {
        if self.video_page_shown() {
            self.close_video_page();
        } else if !self.view_locked() {
            self.style.sheet_video = true;
            self.style.folded = false;
        }
    }

    /// Whether a phone shows its video settings.
    pub(super) fn video_page_shown(&self) -> bool {
        let open = !self.style.folded || self.style.layout == super::Layout::Landscape;
        self.style.sheet_video && self.recorder.on && open
    }

    /// Leaves the video settings: a phone held upright folds them away, one on its side goes back to
    /// the tab's.
    fn close_video_page(&mut self) {
        self.style.sheet_video = false;
        if self.style.layout == super::Layout::Portrait {
            self.style.folded = true;
        }
    }

    /// The main buttons; starting a run folds the settings away, so the run has the screen.
    fn actions_folding(&mut self, ui: &mut egui::Ui) {
        let running = |app: &Self| {
            app.session.as_ref().is_some_and(|s| s.is_running()) || app.race.is_some() || app.mouse_started()
        };
        let before = running(self);
        self.tab_actions(ui);
        if running(self) && !before {
            self.style.folded = true;
        }
    }

    /// A phone's settings, over the lower part of the maze in `over` while they are open. A tap on
    /// the maze above them folds them away.
    pub(super) fn sheet_settings(&mut self, ctx: &egui::Context, over: egui::Rect) {
        if self.style.folded || self.view_locked() || !over.is_positive() {
            return;
        }
        let height = (over.height() * SHEET_SHARE).round();
        let rect = egui::Rect::from_min_max(egui::pos2(over.left(), over.bottom() - height), over.max);
        // A veil over the rest of the maze, which takes the tap that folds the settings.
        let veil = egui::Area::new(egui::Id::unique("sheet veil"))
            .order(egui::Order::Middle)
            .fixed_pos(over.min)
            .show(ctx, |ui| {
                let (_, response) = ui.allocate_exact_size(over.size(), egui::Sense::click_and_drag());
                ui.painter().rect_filled(over, 0.0, egui::Color32::from_black_alpha(60));
                response
            })
            .inner;
        if veil.clicked() || veil.drag_started() {
            self.style.folded = true;
            self.style.sheet_video = false;
        }
        egui::Area::new(egui::Id::unique("sheet settings"))
            .order(egui::Order::Middle)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                let fill = ctx.global_style().visuals.panel_fill;
                let stroke = ctx.global_style().visuals.widgets.noninteractive.bg_stroke;
                egui::Frame::NONE.fill(fill).stroke(stroke).inner_margin(8).show(ui, |ui| {
                    let inner = rect.size() - egui::vec2(16.0, 16.0);
                    ui.set_min_size(inner);
                    ui.set_max_size(inner);
                    egui::ScrollArea::vertical()
                        .auto_shrink(false)
                        .show(ui, |ui| self.phone_settings(ui));
                });
            });
    }

    /// The Build and Solve tabs, and with `view` a third for the view settings.
    pub(super) fn tab_row(&mut self, ui: &mut egui::Ui, view: bool) {
        let tabs = [Tab::Build, Tab::Solve, Tab::Snake, Tab::Mouse];
        let names = [text::tab_build(), text::tab_solve(), text::tab_snake(), text::tab_mouse(), text::tab_view()];
        let names = if view { &names[..] } else { &names[..tabs.len()] };
        let refusal = self.maze_refusal();
        if self.tab == Tab::Solve && refusal.is_some() {
            // The maze is gone, as after a code that made none: Build is where to make another.
            self.tab = Tab::Build;
            self.enter_tab();
        }
        // Mouse opens without a maze, to make or open one there.
        let refusals = tabs.map(|tab| match tab {
            Tab::Solve | Tab::Snake => refusal,
            Tab::Mouse if self.build_watched() => Some(text::play_needs_still()),
            _ => None,
        });
        let chosen = match tabs.iter().position(|tab| *tab == self.tab) {
            _ if view && self.style.sheet_view => tabs.len(),
            at => at.unwrap_or(0),
        };
        let Some(index) = look::segmented_or(ui, &self.style.scheme, names, chosen, &refusals) else {
            return;
        };
        self.style.sheet_video = false;
        if index == tabs.len() {
            self.style.sheet_view = true;
            // Nothing opens over the maze while it is recorded.
            self.style.folded = self.style.folded && self.view_locked();
            return;
        }
        self.style.sheet_view = false;
        if tabs[index] != self.tab {
            self.tab = tabs[index];
            self.enter_tab();
        }
    }

    pub(super) fn tab_actions(&mut self, ui: &mut egui::Ui) {
        match self.tab {
            Tab::Build => self.build_actions(ui),
            Tab::Solve => self.solve_actions(ui),
            Tab::Snake => self.snake_actions(ui, look::action_height(ui)),
            Tab::Mouse => self.mouse_actions(ui, look::action_height(ui)),
        }
    }

    fn tab_form(&mut self, ui: &mut egui::Ui) {
        // Room for the first field's hover outline, which the scroll area would otherwise clip.
        ui.add_space(FORM_TOP);
        match self.tab {
            Tab::Build => self.build_tab(ui),
            Tab::Solve if self.game.is_some() => self.play_panel(ui),
            Tab::Solve => self.solve_tab(ui),
            Tab::Snake => self.snake_tab(ui),
            Tab::Mouse => self.mouse_tab(ui),
        }
    }

    /// The start and goal stay with the maze; only runs belong to a tab.
    pub(super) fn enter_tab(&mut self) {
        self.race = None;
        // The route waits for Solve or Watch.
        self.route_asked = false;
        self.enter_walker_tab();
        let Some(session) = &mut self.session else { return };
        if self.tab == Tab::Solve && !session.is_running() {
            session.stop();
        }
    }

    /// Shows the route at once, and the compared solvers' routes beside it; from then on it
    /// follows the ends and settings.
    pub(super) fn show_route(&mut self) {
        self.route_asked = true;
        self.race = None;
        if let Some(session) = &mut self.session
            && !session.is_running()
        {
            session.solve(self.forms.solve.options());
        }
        self.show_comparison();
    }

    /// Draws the route again after a setting that changes it, once one is shown.
    pub(super) fn resolve(&mut self) {
        self.race = None;
        if !self.route_asked {
            return;
        }
        if let Some(session) = &mut self.session
            && !session.is_running()
        {
            session.solve(self.forms.solve.options());
        }
        self.show_comparison();
    }

    /// Redraws a shown comparison after the maze changed under it.
    pub(super) fn refresh_comparison(&mut self) {
        if self.race.is_some() {
            self.resolve();
        }
    }

    /// Shows the compared solvers' routes side by side, without waiting for Watch.
    pub(super) fn show_comparison(&mut self) {
        if self.tab != Tab::Solve || self.forms.compare.is_empty() || !self.route_asked {
            return;
        }
        let solvers = self.solvers();
        let Some(session) = &self.session else { return };
        if session.draft() || session.is_running() {
            return;
        }
        let maze = session.canvas.maze();
        // Without both ends there is nothing to compare yet.
        if let Ok(mut race) =
            Race::new(maze, session.selection(), &solvers, self.forms.solve.options(), &self.style.scheme)
        {
            race.settle(maze, session.selection());
            self.race = Some(race);
        }
    }

    pub(super) fn grid_key(&self) -> GridKey {
        (
            self.forms.create.shape,
            self.forms.create.rows,
            self.forms.create.cols,
            self.forms.create.mask.trim().to_owned(),
            self.forms.create.mask_data.as_ref().map_or(0, |data| data.len()),
            self.forms.create.wrap_here(),
            self.forms.create.floors_here(),
            self.forms.create.outline.clone(),
            // Every cell of a square grid has a match.
            match self.forms.create.shape {
                crate::maze::UnitShape::Square => Symmetry::None,
                _ => self.forms.create.symmetry_here(),
            },
        )
    }

    /// Asks only when hand drawing would be lost; a seed brings a generated maze back.
    pub(super) fn request_unless_replaceable(&mut self, ctx: &egui::Context, action: Discard) {
        if self.session.as_ref().is_some_and(|s| s.unsaved() && s.editor.edited) {
            self.prompts.confirm = Some(action);
        } else {
            self.perform(ctx, action);
        }
    }

    /// Why Generate cannot run, if it cannot. Without picks it starts near the middle, and only a
    /// generator that heads for the goal needs one picked.
    pub(super) fn build_refusal(&self) -> Option<String> {
        let options = self.forms.create.options();
        let generator = options.generator.title();
        let session = self
            .session
            .as_ref()
            .filter(|_| self.forms.shown_grid.as_ref() == Some(&self.grid_key()));
        if let Some(session) = session {
            if session.is_running() {
                return Some(text::run_in_progress().to_owned());
            }
            let sources = session.selection().sources.len().max(1);
            if let Some(reason) = options.generator.refusal(session.canvas.maze(), sources) {
                return Some(text::generator_refused(&generator, &reason));
            }
            let (sources, goal) = (&session.selection().sources, session.selection().destination);
            if let Some(refusal) = options.symmetry_refusal(session.canvas.maze(), sources, goal) {
                return Some(text::symmetry_refused(&refusal));
            }
        } else if let CreateForm { shape, rows, cols, .. } = self.forms.create
            && let Some(refusal) = options.symmetry.size_refusal(shape, rows, cols)
        {
            return Some(text::symmetry_refused(&refusal));
        }
        // The picks belong to the grid made from these settings.
        let Some(session) = session else {
            let needs = options.generator.needs_destination();
            return needs.then(|| text::generator_needs_goal_grid(&generator));
        };
        let Some(goal) = session.selection().destination else {
            let needs = options.generator.needs_destination();
            return needs.then(|| text::generator_needs_goal(&generator));
        };
        session
            .selection()
            .sources
            .contains(&goal)
            .then(|| text::goal_apart().to_owned())
    }

    /// Where Generate will start and end when nothing is picked.
    fn build_hint(&self) -> Option<&'static str> {
        let session = self
            .session
            .as_ref()
            .filter(|_| self.forms.shown_grid.as_ref() == Some(&self.grid_key()));
        let selection = session.map(|session| session.selection());
        let started = selection.is_some_and(|selection| !selection.sources.is_empty());
        let aimed = selection.is_some_and(|selection| selection.destination.is_some());
        match (started, aimed) {
            (false, false) => Some(text::ends_both_auto()),
            (false, true) => Some(text::ends_start_auto()),
            (true, false) => Some(text::ends_goal_auto()),
            (true, true) => None,
        }
    }

    /// The ends the user picked on a grid of the make Build asks for, not those the app chose.
    pub(super) fn own_picks(&self) -> (Vec<Node>, Option<Node>) {
        let shown = self.forms.shown_grid.as_ref();
        let same = shown.is_some_and(|shown| alike_but_trimmed(shown, &self.grid_key()));
        let Some(session) = self.session.as_ref().filter(|_| same) else {
            return (vec![], None);
        };
        let picks = session.selection();
        let starts = if session.auto_start() { vec![] } else { picks.sources.clone() };
        (starts, picks.destination.filter(|_| !session.auto_goal()))
    }

    /// Shows a blank grid. Picks carry over from a grid of the same make, where their cells are still in it; ends the
    /// app chose are chosen again.
    fn new_grid_with_picks(&mut self) -> bool {
        let (starts, goal) = self.own_picks();
        if !self.new_grid() {
            return false;
        }
        if let Some(session) = &mut self.session {
            for node in starts {
                session.pick_for_generation((node.row, node.col), false);
            }
            if let Some(node) = goal {
                session.pick_for_generation((node.row, node.col), true);
            }
        }
        true
    }

    /// Shows what another symmetry trims from the blank grid, so that no end is picked on a cell that goes.
    fn trim_draft(&mut self) {
        let key = self.grid_key();
        let shown = self.forms.shown_grid.as_ref();
        if shown.is_some_and(|shown| *shown != key && alike_but_trimmed(shown, &key))
            && self.session.as_ref().is_some_and(|s| s.draft() && !s.is_running())
        {
            self.new_grid_with_picks();
        }
    }

    /// Makes a maze from the settings, making the blank grid first if need be.
    pub(super) fn generate_maze(&mut self, animate: bool) {
        self.prompts.notice = None;
        self.forget_walkers();
        let reuse = self.forms.shown_grid.as_ref() == Some(&self.grid_key())
            && self.session.as_ref().is_some_and(|s| s.draft());
        if !reuse && !self.new_grid_with_picks() {
            return;
        }
        let Some(session) = &mut self.session else { return };
        let maze = session.canvas.maze();
        let symmetry = self.forms.create.symmetry_here();
        if let Some(start) = symmetry.start_cell(maze).or_else(|| start_cell(maze)) {
            session.choose_start(start);
        }
        let generator = self.forms.create.generator;
        if session.selection().sources.is_empty()
            || (generator.needs_destination() && session.selection().destination.is_none())
        {
            return;
        }
        let mut options = self.forms.create.next_options();
        let (sources, goal) = (&session.selection().sources, session.selection().destination);
        let symmetry_refusal = options.symmetry_refusal(session.canvas.maze(), sources, goal);
        if let Some(level) = self.forms.create.difficulty.filter(|_| !self.forms.create.keep_seed)
            && options
                .generator
                .refusal(session.canvas.maze(), session.selection().sources.len())
                .is_none()
            && symmetry_refusal.is_none()
        {
            let (sources, goal) = (&session.selection().sources, session.selection().destination);
            if let Some(sought) = seek(session.canvas.maze(), sources, goal, &options, level, TRIES) {
                (options.seed, self.forms.create.seed) = (sought.seed, sought.seed);
                if !sought.hit {
                    self.prompts.notice = Some(text::difficulty_missed(
                        &level.title().to_lowercase(),
                        TRIES,
                        sought.difficulty.level.title(),
                        sought.difficulty.score,
                    ));
                }
            }
        }
        let code = code_of(&self.forms.create, session);
        if let Some(reason) = options
            .generator
            .refusal(session.canvas.maze(), session.selection().sources.len())
        {
            self.prompts.error = Some(text::generator_refused(&options.generator.title(), &reason));
        } else if let Some(refusal) = symmetry_refusal {
            self.prompts.error = Some(text::symmetry_refused(&refusal));
        } else if animate {
            session.animate_generate(options, code);
        } else {
            session.generate(options, code);
        }
    }

    /// Whether the maze settings are locked, because a build is being watched.
    pub(super) fn build_watched(&self) -> bool {
        self.session.as_ref().is_some_and(|session| session.build_watched())
    }

    fn build_tab(&mut self, ui: &mut egui::Ui) {
        let locked = self.build_watched();
        let session = self
            .session
            .as_ref()
            .filter(|_| self.forms.shown_grid.as_ref() == Some(&self.grid_key()));
        let maze = session.map(|s| (s.canvas.maze(), s.selection().sources.len()));
        let area = self.snapshot.area.size();
        let msgs = build_view(ui, &self.forms.create, locked, area, maze);
        ui.add_space(GROUP_GAP);
        if locked {
            ui.weak(text::locked());
        } else if let Some(reason) = self.build_refusal() {
            ui.label(reason);
        } else if let Some(hint) = self.build_hint() {
            ui.weak(hint);
        }
        for msg in msgs {
            self.build_update(ui.ctx(), msg);
        }
    }

    /// Does what the user asked on Build: the form's rules first, then what they leave for the maze.
    pub(super) fn build_update(&mut self, ctx: &egui::Context, msg: BuildMsg) {
        match self.forms.build_update(msg) {
            BuildThen::Nothing => self.trim_draft(),
            // A new shape or size shows at once; hand drawing is not thrown away without asking.
            BuildThen::Resize if !self.session.as_ref().is_some_and(|s| s.is_running()) => {
                self.request_unless_replaceable(ctx, Discard::Resize);
            }
            BuildThen::Resize => {}
            BuildThen::Generate { watch } => self.request_unless_replaceable(ctx, Discard::Generate(watch)),
        }
    }

    fn build_actions(&mut self, ui: &mut egui::Ui) {
        let ready = self.build_refusal().is_none();
        let locked = self.build_watched();
        let mut msgs = vec![];
        ui.horizontal(|ui| {
            let scheme = &self.style.scheme;
            let watch_width = 88.0;
            let height = look::action_height(ui);
            let wide = ui.available_width() - watch_width - ui.spacing().item_spacing.x;
            let generate = look::button(ui, scheme, strong(text::generate()), true, ready, egui::vec2(wide, height));
            let generate = if locked { generate.on_disabled_reason(text::locked()) } else { generate };
            if generate.clicked() {
                msgs.push(BuildMsg::Generate { watch: false });
            }
            let watch = look::button(ui, scheme, text::watch(), false, ready, egui::vec2(watch_width, height));
            if watch.on_hover_text(text::watch_build_hint()).clicked() {
                msgs.push(BuildMsg::Generate { watch: true });
            }
        });
        for msg in msgs {
            self.build_update(ui.ctx(), msg);
        }
    }

    /// The chosen solver and those compared with it, each with its heuristic.
    fn solvers(&self) -> Vec<Contender> {
        std::iter::once(self.forms.solve.contender())
            .chain(self.forms.compare.iter().cloned())
            .collect()
    }

    pub(super) fn start_race(&mut self) {
        self.route_asked = true;
        // A watched race ends on its routes, not on an overlay that would replace them.
        self.forms.overlay = None;
        let solvers = self.solvers();
        let Some(session) = &mut self.session else { return };
        session.stop();
        let maze = session.canvas.maze();
        match Race::new(maze, session.selection(), &solvers, self.forms.solve.options(), &self.style.scheme) {
            Ok(race) => {
                self.race = Some(race);
                self.prompts.error = None;
            }
            Err(error) => self.prompts.error = Some(error.to_string()),
        }
    }

    pub(super) fn watch_solve(&mut self) {
        if !self.forms.compare.is_empty() {
            self.start_race();
        } else if let Some(session) = &mut self.session {
            self.route_asked = true;
            session.animate_solve(self.forms.solve.options());
        }
    }

    /// The solver, the compared ones and their settings, then the results.
    pub(super) fn solve_tab(&mut self, ui: &mut egui::Ui) {
        let shape = self
            .session
            .as_ref()
            .map(|s| (s.canvas.maze().unit_shape, s.canvas.maze().wrap(), s.canvas.maze().has_shortcuts()));
        for msg in solve_view(ui, &self.forms.solve, &self.forms.compare, &self.style.scheme, shape) {
            self.solve_update(msg);
        }
        ui.separator();
        self.results_ui(ui);
    }

    /// Does what the user asked on Solve: the form's rules first, then what they leave for the maze.
    pub(super) fn solve_update(&mut self, msg: SolveMsg) {
        match self.forms.solve_update(msg) {
            SolveThen::Nothing => {}
            SolveThen::Resolve => self.resolve(),
            SolveThen::Overlay => self.sync_overlay(),
            SolveThen::ShowRoute => self.show_route(),
            SolveThen::Watch => self.watch_solve(),
            SolveThen::Statistics => self.window = Some(Window::Statistics),
        }
    }

    /// Which compared solvers are still being watched, whose numbers would give their run away.
    /// In a race each lane counts on its own; a single watched solve holds back every row.
    pub(super) fn watched(&self) -> Vec<bool> {
        let count = self.session.as_ref().map_or(0, |session| session.view.compared.len());
        match &self.race {
            Some(race) if !race.instant => (0..count)
                .map(|index| race.lanes.get(index).is_some_and(|lane| lane.is_running()))
                .collect(),
            _ => vec![self.session.as_ref().is_some_and(|session| session.is_solving()); count],
        }
    }

    pub(super) fn results_ui(&mut self, ui: &mut egui::Ui) {
        let solvers = self.solvers();
        let options = self.forms.solve.options();
        let Some(session) = self.session.as_mut().filter(|session| !session.draft()) else {
            ui.weak(text::solve_needs_maze());
            return;
        };
        let Some((source, destination)) = session.selection().endpoints() else {
            ui.weak(text::solve_needs_ends());
            return;
        };
        // The numbers would give the route away before it is asked for.
        if !self.route_asked {
            ui.weak(text::solve_how());
            return;
        }
        if !session.view.compared.iter().map(|(contender, _)| contender).eq(solvers.iter()) {
            session.view.compared = solvers
                .iter()
                .map(|contender| {
                    let options = contender.options(options);
                    (contender.clone(), solve_report(session.canvas.maze(), source, destination, &options))
                })
                .collect();
        }
        let watched = self.watched();
        let Some(session) = self.session.as_ref() else { return };
        let race = self.race.as_ref().filter(|race| !race.instant);
        // Big mazes have long numbers, which scroll rather than widen the panel.
        egui::ScrollArea::horizontal().id_salt("results").show(ui, |ui| {
            egui::Grid::new("summary").striped(true).show(ui, |ui| {
                for heading in ["", text::summary_path(), text::summary_visited(), text::summary_ms()] {
                    ui.strong(heading);
                }
                ui.end_row();
                for (index, (solver, report)) in session.view.compared.iter().enumerate() {
                    let place = race.and_then(|race| race.lanes.get(index)?.place);
                    let title = solver.title();
                    let name = place.map_or(title.clone(), |place| text::status_place(place, &title));
                    // Long solver names must not widen the panel.
                    ui.add_sized([80.0, 18.0], egui::Label::new(&name).truncate())
                        .on_hover_text(name);
                    if watched.get(index) == Some(&true) {
                        for _ in 0..3 {
                            ui.weak(WATCHED).on_hover_text(text::watched_result_hint());
                        }
                    } else {
                        ui.label(length(report));
                        ui.label(text::number(&report.visited.to_string()));
                        ui.label(milliseconds(report));
                    }
                    ui.end_row();
                }
            });
        });
        if side_button(ui, &self.style.scheme, text::more_statistics(), true).clicked() {
            self.solve_update(SolveMsg::Statistics);
        }
        self.overlay_ui(ui, &solvers, watched.contains(&true));
    }

    /// Picks a compared solver to lay over the chosen one, and says what the colours mean.
    fn overlay_ui(&mut self, ui: &mut egui::Ui, solvers: &[Contender], watched: bool) {
        if solvers.len() < 2 || self.race.is_none() {
            return;
        }
        if watched || self.race.as_ref().is_some_and(Race::is_running) {
            ui.weak(text::overlay_after_race());
            return;
        }
        // A rebuilt race has no overlay until it is laid again; lay it now so the legend stays put.
        self.sync_overlay();
        let mut choice = self.forms.overlay.filter(|&with| with < solvers.len());
        let first = &solvers[0];
        ui.horizontal(|ui| {
            ui.label(text::overlay());
            let choices: Vec<Option<usize>> = std::iter::once(None).chain((1..solvers.len()).map(Some)).collect();
            let title =
                |choice: &Option<usize>| choice.map_or(text::overlay_off().to_owned(), |with| solvers[with].title());
            look::drop_down(ui, egui::ComboBox::from_id_salt("overlay"), &mut choice, &choices, title)
                .0
                .on_hover_text(text::overlay_hint(first));
        });
        if choice != self.forms.overlay {
            self.solve_update(SolveMsg::Overlay(choice));
        }
        let Some(overlay) = self.race.as_ref().and_then(|race| race.overlay.as_ref()) else {
            return;
        };
        let scheme = &self.style.scheme;
        let second = &solvers[overlay.with];
        let rows = [
            (scheme.color_visiting, text::only(first)),
            (scheme.color_path, text::only(second)),
            (scheme.color_visiting_peak, text::both().to_owned()),
        ];
        // Count first, so a long solver name is what gets cut short.
        for ((color, name), count) in rows.into_iter().zip(overlay.counts) {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                ui.painter().rect_filled(rect, 2.0, canvas::color(color));
                ui.add_sized([44.0, 14.0], egui::Label::new(text::number(&count.to_string())));
                ui.add(egui::Label::new(&name).truncate()).on_hover_text(name);
            });
        }
    }

    /// Every measure of the compared solvers and of the maze.
    pub(super) fn statistics_ui(&mut self, ui: &mut egui::Ui) {
        let watched = self.watched();
        let race = self.race.as_ref().filter(|race| !race.instant);
        let Some(session) = &mut self.session else { return };
        let stats = session.maze_stats();
        if session.view.compared.is_empty() {
            ui.weak(text::statistics_need_ends());
        } else {
            comparison_table(ui, session, stats, &watched, race);
        }
        let Some(stats) = stats else { return };
        let solution = session.view.report.as_ref().map(|report| report.solution);
        about_maze(ui, stats, solution);
    }

    fn solve_actions(&mut self, ui: &mut egui::Ui) {
        if self.game.is_some() {
            self.play_actions(ui, look::action_height(ui));
            return;
        }
        let ready = self
            .session
            .as_ref()
            .is_some_and(|s| !s.draft() && !s.is_running() && s.selection().endpoints().is_some());
        let (mut solve, mut watch) = (false, false);
        // One row of thirds, as while playing, so the maze keeps its size from tab to tab.
        ui.horizontal(|ui| {
            let scheme = self.style.scheme.clone();
            let names = [text::solve(), text::watch(), text::play()];
            let [first, second, third] = look::button_row(ui, names, look::action_height(ui));
            let button = look::button(ui, &scheme, strong(text::solve()), true, ready, first);
            solve = button
                .on_hover_text(text::solve_hint())
                .on_disabled_reason(text::needs_ends())
                .clicked();
            let button = look::button(ui, &scheme, text::watch(), false, ready, second);
            watch = button
                .on_hover_text(text::watch_solve_hint())
                .on_disabled_reason(text::needs_ends())
                .clicked();
            self.play_button(ui, third);
        });
        if solve {
            self.solve_update(SolveMsg::Solve);
        }
        if watch {
            self.solve_update(SolveMsg::Watch);
        }
    }

    /// The cell under a click, for the Start and Goal tools.
    pub(super) fn pick_end(&mut self, cell: (usize, usize), goal: bool) {
        // The cells belong to the build being watched.
        if self.build_watched() {
            return;
        }
        let options = self.forms.solve.options();
        let Some(session) = &mut self.session else { return };
        let ends = session.selection().endpoints();
        if self.tab == Tab::Build && session.draft() {
            session.pick_for_generation(cell, goal);
        } else if self.route_asked {
            session.pick_for_solving(cell, goal, options);
        } else {
            session.pick_end(cell, goal);
        }
        if self.tab == Tab::Solve && session.selection().endpoints() != ends {
            self.race = None;
            self.show_comparison();
        }
    }

    pub(super) fn picked(&self, goal: bool) -> Option<Node> {
        let selection = &self.session.as_ref()?.selection();
        if goal { selection.destination } else { selection.source() }
    }
}

/// The code of the maze about to be made; only a plain grid has one: an outline or drawn walls are not in it.
fn code_of(create: &CreateForm, session: &Session) -> Option<String> {
    let blank = match &create.outline {
        Some(outline) => crate::engine::outline::outlined_blank(create.shape, create.rows, create.cols, outline)
            .ok()
            .map(|(blank, _)| blank),
        None => crate::engine::stacked_blank(
            create.shape,
            create.rows,
            create.cols,
            create.wrap_here(),
            create.floors_here(),
            1.0,
        )
        .ok()
        .map(|mut blank| {
            create.symmetry_here().trim(&mut blank);
            blank
        }),
    };
    let plain = maze_code::holds(create) && blank.is_some_and(|blank| session.canvas.maze().data == blank.data);
    plain.then(|| {
        let starts: Vec<_> = session.selection().sources.iter().map(|node| (node.row, node.col)).collect();
        let goal = session.selection().destination.map(|node| (node.row, node.col));
        maze_code::encode(create, &starts, goal)
    })
}

/// Something the user does on Build, sent to [`App::build_update`].
#[derive(Debug, Clone, PartialEq)]
pub(super) enum BuildMsg {
    /// The maze settings, as edited.
    Form(super::forms::CreateForm),
    Generate {
        watch: bool,
    },
}

/// What a Build message leaves for the maze.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum BuildThen {
    Nothing,
    /// The shape or size changed: a new grid shows.
    Resize,
    Generate {
        watch: bool,
    },
}

impl super::Forms {
    /// Takes a Build message into the forms. No egui and no maze: tested alone.
    pub(super) fn build_update(&mut self, msg: BuildMsg) -> BuildThen {
        match msg {
            BuildMsg::Form(form) => {
                let size = |form: &super::forms::CreateForm| (form.shape, form.rows, form.cols);
                let resized = size(&form) != size(&self.create);
                self.create = form;
                if resized { BuildThen::Resize } else { BuildThen::Nothing }
            }
            BuildMsg::Generate { watch } => BuildThen::Generate { watch },
        }
    }
}

/// The maze settings drawn from the form, edited on a copy: the copy comes back if the user changed it.
fn build_view(
    ui: &mut egui::Ui,
    form: &super::forms::CreateForm,
    locked: bool,
    area: egui::Vec2,
    maze: Option<(&crate::maze::Maze, usize)>,
) -> Vec<BuildMsg> {
    let mut create = form.clone();
    let drawn = ui.add_enabled_ui(!locked, |ui| {
        look::heading(ui, text::maze());
        create.shape_ui(ui, area);
        ui.add_space(GROUP_GAP);
        look::heading(ui, text::group_method());
        pickers::generator(ui, &mut create.generator, maze);
        // The generator's own settings sit under it, as Solve shows the solver's heuristic.
        let row = create.generator.row();
        if row.heuristic || row.direction || row.mix.is_some() {
            ui.indent("build method", |ui| {
                create.heuristic_ui(ui);
                create.method_extras_ui(ui);
            });
        }
        create.seed_ui(ui);
        ui.add_space(GROUP_GAP);
        if group_heading(ui, text::routes_and_loops(), create.routes_loops_changed()) {
            create.reset_routes_loops();
        }
        create.routes_loops_ui(ui);
        ui.add_space(GROUP_GAP);
        if group_heading(ui, text::ground(), create.ground_changed()) {
            create.reset_ground();
        }
        create.ground_ui(ui);
    });
    if locked {
        // A disabled block does not sense the pointer, so the reason hovers over its whole area.
        ui.interact(drawn.response.rect, egui::Id::unique("build locked"), egui::Sense::hover())
            .on_hover_text(text::locked());
    }
    if create == *form { vec![] } else { vec![BuildMsg::Form(create)] }
}

/// Something the user does on Solve, sent to [`App::solve_update`].
#[derive(Debug, Clone, PartialEq)]
pub(super) enum SolveMsg {
    /// The chosen solver and its settings, as edited.
    Form(super::forms::SolveForm),
    /// A compared solver, or its heuristic, as edited.
    Contender(usize, Contender),
    StopComparing(usize),
    CompareAnother,
    /// The compared solver laid over the chosen one, or none.
    Overlay(Option<usize>),
    Solve,
    Watch,
    Statistics,
}

/// What a Solve message leaves for the maze.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum SolveThen {
    Nothing,
    /// The solvers changed: the shown route and numbers are worked out again.
    Resolve,
    Overlay,
    ShowRoute,
    Watch,
    Statistics,
}

impl super::Forms {
    /// Takes a Solve message into the forms by their rules. No egui and no maze: tested alone.
    pub(super) fn solve_update(&mut self, msg: SolveMsg) -> SolveThen {
        match msg {
            SolveMsg::Form(form) => {
                self.solve = form;
                SolveThen::Resolve
            }
            SolveMsg::Contender(index, contender) => match self.compare.get_mut(index) {
                Some(kept) => {
                    *kept = contender;
                    SolveThen::Resolve
                }
                None => SolveThen::Nothing,
            },
            SolveMsg::StopComparing(index) if index < self.compare.len() => {
                self.compare.remove(index);
                // Lanes after the removed one move up; the overlay keeps its solver or goes.
                self.overlay = match self.overlay {
                    Some(with) if with == index + 1 => None,
                    Some(with) if with > index + 1 => Some(with - 1),
                    kept => kept,
                };
                SolveThen::Resolve
            }
            SolveMsg::StopComparing(_) => SolveThen::Nothing,
            SolveMsg::CompareAnother if self.compare.len() + 1 < MAX_LANES => {
                let chosen = self.solve.contender();
                let used =
                    |solver: &SolverKind| chosen.solver == *solver || self.compare.iter().any(|c| c.solver == *solver);
                let next = SolverKind::value_variants().iter().find(|s| !used(s));
                let heuristic = self.solve.heuristic.clone();
                self.compare.extend(next.map(|&solver| Contender { solver, heuristic }));
                SolveThen::Resolve
            }
            SolveMsg::CompareAnother => SolveThen::Nothing,
            SolveMsg::Overlay(with) => {
                self.overlay = with;
                SolveThen::Overlay
            }
            SolveMsg::Solve => SolveThen::ShowRoute,
            SolveMsg::Watch => SolveThen::Watch,
            SolveMsg::Statistics => SolveThen::Statistics,
        }
    }
}

/// The solver pickers and settings drawn from the forms: only what the user changed comes back.
fn solve_view(
    ui: &mut egui::Ui,
    form: &super::forms::SolveForm,
    compare: &[Contender],
    scheme: &crate::cli::ColorScheme,
    shape: Option<(crate::maze::UnitShape, crate::maze::Wrap, bool)>,
) -> Vec<SolveMsg> {
    let mut msgs = vec![];
    let mut edited = form.clone();
    let mut changed = edited.solver_ui(ui, shape);
    for (index, contender) in compare.iter().enumerate() {
        let mut contender = contender.clone();
        let mut edit = false;
        ui.horizontal(|ui| {
            let picker = egui::ComboBox::from_id_salt(("compare", index));
            edit |= pickers::solver(ui, picker, &mut contender.solver);
            let stop = look::button(ui, scheme, "×", false, true, egui::vec2(28.0, look::control_height(ui)));
            if stop.on_hover_text(text::stop_comparing_hint()).clicked() {
                msgs.push(SolveMsg::StopComparing(index));
            }
        });
        if contender.solver.row().heuristic {
            ui.indent(("compare heuristic", index), |ui| {
                edit |= heuristic_ui(ui, ("compare heuristic", index), &mut contender.heuristic, shape);
            });
        }
        if edit {
            msgs.push(SolveMsg::Contender(index, contender));
        }
    }
    let room = compare.len() + 1 < MAX_LANES;
    if side_button(ui, scheme, text::compare_another(), room).clicked() {
        msgs.push(SolveMsg::CompareAnother);
    }
    changed |= edited.settings_ui(ui, compare);
    if changed {
        // The form goes first, so a stop or a new solver below applies to the edited one.
        msgs.insert(0, SolveMsg::Form(edited));
    }
    msgs
}

fn length(report: &SolveReport) -> String {
    match report.path.len() {
        0 => text::no_route().to_owned(),
        cells => text::number(&cells.to_string()),
    }
}

fn milliseconds(report: &SolveReport) -> String {
    text::number(&format!("{:.2}", report.elapsed.as_secs_f64() * 1000.0))
}

/// The space above the first field of a tab, in points.
const FORM_TOP: f32 = 3.0;

/// A group's heading, with a **Defaults** link at the right when `changed`. Returns whether it was clicked.
fn group_heading(ui: &mut egui::Ui, title: &str, changed: bool) -> bool {
    ui.horizontal(|ui| {
        look::heading(ui, title);
        changed
            && ui
                .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let name = egui::WidgetText::from(egui::RichText::new(text::defaults()).small());
                    let font = egui::TextStyle::Small;
                    let wide = name.clone().into_galley(ui, None, f32::INFINITY, font).size().x;
                    // Small type, but room enough around it to hit.
                    ui.add_sized([wide.max(24.0), 24.0], egui::Link::new(name))
                        .on_hover_text(text::defaults_hint())
                        .clicked()
                })
                .inner
    })
    .inner
}

/// Space between headed groups, as in the View panel.
const GROUP_GAP: f32 = 6.0;

/// The name on a tab's main button.
fn strong(name: &str) -> egui::RichText {
    egui::RichText::new(name).strong()
}

/// A plain button of the side panel, raised like the tools.
fn side_button(ui: &mut egui::Ui, scheme: &crate::cli::ColorScheme, name: &str, enabled: bool) -> egui::Response {
    look::button(ui, scheme, name, false, enabled, egui::vec2(0.0, look::control_height(ui).max(28.0)))
}

/// The solvers compared side by side, a column each; what a watched run found is held back while it is watched.
fn comparison_table(
    ui: &mut egui::Ui,
    session: &super::session::Session,
    stats: Option<crate::engine::MazeStats>,
    watched: &[bool],
    race: Option<&Race>,
) {
    let open = stats.map_or(0, |stats| stats.open);
    let terrain = session.canvas.maze().has_terrain();
    // The scroll area asks only for its least width, so it is given the table's width from the last
    // frame; the window keeps it on screen, and it scrolls only past that.
    let width_id = egui::Id::unique("statistics width");
    let wanted = ui.data(|data| data.get_temp::<f32>(width_id)).unwrap_or(0.0);
    egui::ScrollArea::horizontal()
        .id_salt("statistics")
        .min_scrolled_width(wanted)
        .show(ui, |ui| {
            let table = egui::Grid::new("statistics table").striped(true).show(ui, |ui| {
                ui.strong("");
                for (solver, _) in &session.view.compared {
                    ui.strong(solver.title());
                }
                ui.end_row();
                // What a run found is held back while it is watched; what the maze holds is not.
                let mut row = |name: &str, run: bool, value: &dyn Fn(usize, &SolveReport) -> String| {
                    ui.label(name);
                    for (index, (_, report)) in session.view.compared.iter().enumerate() {
                        if run && watched.get(index) == Some(&true) {
                            ui.weak(WATCHED).on_hover_text(text::watched_result_hint());
                        } else {
                            ui.label(text::number(&value(index, report)));
                        }
                    }
                    ui.end_row();
                };
                let percent = |part, whole| format!("{:.1}%", 100.0 * ratio(part, whole));
                let found = |report: &SolveReport, value: String| match report.path.len() {
                    0 => "-".to_owned(),
                    _ => value,
                };
                if let Some(race) = race {
                    row(text::stat_place(), false, &|i, _| {
                        let place = race.lanes.get(i).and_then(|lane| lane.place);
                        place.map_or("-".to_owned(), |p| p.to_string())
                    });
                }
                row(text::stat_path(), true, &|_, r| length(r));
                row(text::stat_shortest(), false, &|_, r| r.shortest.to_string());
                row(text::stat_longer(), true, &|_, r| {
                    let extra = r.path.len().saturating_sub(r.shortest);
                    found(r, percent(extra, r.shortest))
                });
                row(text::stat_visited(), true, &|_, r| r.visited.to_string());
                row(text::stat_share_visited(), true, &|_, r| percent(r.visited, open));
                row(text::stat_path_per_visited(), true, &|_, r| found(r, percent(r.path.len(), r.visited)));
                row(text::stat_turns(), true, &|_, r| found(r, r.route.turns.to_string()));
                row(text::stat_branches_passed(), true, &|_, r| found(r, r.route.branches.to_string()));
                if terrain {
                    row(text::stat_cost(), true, &|_, r| r.cost.map_or("-".to_owned(), |(cost, _)| cost.to_string()));
                    row(text::stat_cheapest(), false, &|_, r| {
                        r.cost.map_or("-".to_owned(), |(_, best)| best.to_string())
                    });
                }
                row(text::stat_time(), true, &|_, r| milliseconds(r));
                if session.view.compared.iter().any(|(_, r)| r.prepared.is_some()) {
                    // Part of the time above, done before the first step and not shown in a watched run.
                    row(text::stat_heuristic_time(), false, &|_, r| {
                        r.prepared
                            .map_or("-".to_owned(), |time| format!("{:.2}", time.as_secs_f64() * 1000.0))
                    });
                }
            });
            let width = table.response.rect.width();
            if width > wanted {
                // Wider than last frame, as when results arrive: draw again at the new width.
                ui.ctx().request_repaint();
            }
            ui.data_mut(|data| data.insert_temp(width_id, width));
        });
}

/// What the maze holds, and what its shortest route is like once one is found.
fn about_maze(ui: &mut egui::Ui, stats: crate::engine::MazeStats, solution: Option<crate::engine::RouteStats>) {
    ui.separator();
    ui.strong(text::about_maze());
    egui::Grid::new("about").striped(true).show(ui, |ui| {
        let mut row = |name: &str, value: String| {
            ui.label(name);
            ui.label(text::number(&value));
            ui.end_row();
        };
        row(text::about_open(), stats.open.to_string());
        row(text::about_dead_ends(), stats.dead_ends.to_string());
        row(text::about_junctions(), stats.junctions.to_string());
        row(text::about_loops(), stats.loops.to_string());
        row(text::about_corridor(), format!("{:.1}", stats.corridor_length()));
        if let Some(solution) = solution.filter(|solution| solution.cells > 0) {
            row(text::about_route_share(), format!("{:.1}%", 100.0 * ratio(solution.cells, stats.open)));
            row(text::about_turns(), solution.turns.to_string());
            row(text::about_branches(), solution.branches.to_string());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::Forms;
    use super::super::forms::{CreateForm, SolveForm};
    use super::*;

    fn forms() -> Forms {
        Forms {
            create: CreateForm::default(),
            solve: SolveForm::default(),
            compare: vec![],
            overlay: None,
            speed: 100.0,
            shown_grid: None,
        }
    }

    #[test]
    fn a_new_shape_or_size_asks_for_a_new_grid_and_other_settings_do_not() {
        let mut forms = forms();
        let mut edited = forms.create.clone();
        edited.seed += 1;
        assert_eq!(forms.build_update(BuildMsg::Form(edited.clone())), BuildThen::Nothing);
        assert_eq!(forms.create, edited);
        edited.rows += 2;
        assert_eq!(forms.build_update(BuildMsg::Form(edited)), BuildThen::Resize);
        assert_eq!(forms.build_update(BuildMsg::Generate { watch: true }), BuildThen::Generate { watch: true });
    }

    #[test]
    fn compared_solvers_come_and_go_by_the_rules_without_a_window() {
        let mut forms = forms();
        let chosen = forms.solve.solver;
        for _ in 1..MAX_LANES {
            assert_eq!(forms.solve_update(SolveMsg::CompareAnother), SolveThen::Resolve);
        }
        assert_eq!(forms.compare.len(), MAX_LANES - 1);
        assert!(forms.compare.iter().all(|c| c.solver != chosen), "each compared solver is another");
        assert_eq!(forms.solve_update(SolveMsg::CompareAnother), SolveThen::Nothing, "no lane left");

        forms.overlay = Some(3);
        forms.solve_update(SolveMsg::StopComparing(0));
        assert_eq!(forms.overlay, Some(2), "lanes after the removed one move up");
        forms.solve_update(SolveMsg::StopComparing(1));
        assert_eq!(forms.overlay, None, "the overlaid solver went");
        assert_eq!(forms.solve_update(SolveMsg::StopComparing(99)), SolveThen::Nothing);

        let mut edited = forms.compare[0].clone();
        edited.solver = chosen;
        assert_eq!(forms.solve_update(SolveMsg::Contender(0, edited.clone())), SolveThen::Resolve);
        assert_eq!(forms.compare[0], edited);
        assert_eq!(forms.solve_update(SolveMsg::Overlay(Some(1))), SolveThen::Overlay);
        assert_eq!(forms.solve_update(SolveMsg::Watch), SolveThen::Watch);
    }
}
