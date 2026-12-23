//! Snake: drop food on a made maze and watch a snake go for the closest, by the solver picked.

use super::canvas::Glide;
use super::text::{self, Digits};
use super::{App, Tab, look, pickers};
use crate::cli::ArgHeuristic;
use crate::engine::{MAX_FOOD, Mark, Refusal, Snake, SolveOptions, SolverKind};
use crate::maze::{Maze, Node};
use eframe::egui;
use std::collections::VecDeque;

/// How long the snake may grow when never set, and the range it may be set in.
pub(super) const DEFAULT_LENGTH: u16 = 3;
const LENGTHS: std::ops::RangeInclusive<u16> = 3..=200;
/// The most steps one frame takes.
const MAX_CATCH_UP: f64 = 500.0;
/// The most steps Back can undo.
const MOST_KEPT: usize = 2000;
/// Seconds between random food, when never changed, and the range they may be set in.
const EVERY: f32 = 2.0;
const EVERY_RANGE: std::ops::RangeInclusive<f32> = 0.5..=30.0;

/// Where the snake is in its game: waiting for Start, going, or stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    /// A new snake: food may be dropped, but it waits for Start.
    Ready,
    Running,
    /// Still, and no more food may be dropped until Start.
    Stopped,
}

/// The snake, its food and how it is shown.
pub(super) struct SnakeTab {
    pub(super) run: Option<Run>,
    pub(super) solver: SolverKind,
    /// Used only by solvers that take a heuristic.
    pub(super) heuristic: ArgHeuristic,
    pub(super) next_path: bool,
    pub(super) all_paths: bool,
    /// Steps a second, set by the playback row's slider while on Snake.
    pub(super) speed: f32,
    /// Whether food keeps dropping at random, every `every` seconds while fewer than `keep` are down.
    pub(super) auto: bool,
    pub(super) every: f32,
    pub(super) keep: usize,
    /// When, on the app's clock, food last dropped at random; none while not dropping.
    dropped_at: Option<f64>,
    pub(super) state: State,
    /// Whether the snake stands still, for stepping by hand.
    pub(super) paused: bool,
    /// The snake before each step, the latest last, for Back.
    history: VecDeque<Snake>,
    /// Whether the snake's marks are on the canvas.
    shown: bool,
    /// The cells the snake's marks were last put on, to take off before the next.
    painted: Vec<Node>,
}

impl Default for SnakeTab {
    fn default() -> Self {
        Self {
            run: None,
            solver: SolverKind::Bfs,
            heuristic: ArgHeuristic::Auto,
            next_path: true,
            all_paths: false,
            speed: 5.0,
            auto: false,
            every: EVERY,
            keep: 5,
            dropped_at: None,
            state: State::Ready,
            paused: false,
            history: VecDeque::new(),
            shown: false,
            painted: vec![],
        }
    }
}

/// A snake on one maze.
pub(super) struct Run {
    pub(super) snake: Snake,
    /// The maze as it was when the snake was put on it; a new snake once it changes.
    cells: Vec<Vec<i8>>,
    /// When, on the app's clock, the last step was owed from; none while idle or away.
    since: Option<f64>,
    /// The body before the last timed step, the head first, for gliding from it; empty while still.
    before: Vec<Node>,
}

/// Something the user does on Snake. Every button, key, menu entry, click and setting comes through
/// [`App::snake_update`], so the rules live in one place.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum SnakeMsg {
    Solver(SolverKind),
    Heuristic(ArgHeuristic),
    Length(u16),
    Paths {
        next: bool,
        all: bool,
    },
    Auto(bool),
    Every(f32),
    Keep(usize),
    Speed(f32),
    Start,
    Stop,
    Pause,
    Step,
    Back,
    Reset,
    /// Food on the cell at this row and column.
    DropAt(usize, usize),
    DropRandom,
    ClearFood,
}

impl SnakeMsg {
    /// Food on the cell at `(row, col)`.
    pub(super) fn drop_at((row, col): (usize, usize)) -> Self {
        Self::DropAt(row, col)
    }
}

/// What a message leaves to do on the maze, once the tab's own data has taken it in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Then {
    Nothing,
    Repaint,
    Retarget,
    Resize(u16),
    Step,
    Back,
    Reset,
    DropAt(usize, usize),
    DropRandom,
    ClearFood,
}

impl SnakeTab {
    /// Whether food may be dropped now: on a new snake or a started one, not a stopped one.
    pub(super) fn takes_food(&self) -> bool {
        self.run.is_some() && self.state != State::Stopped
    }

    /// Takes `msg` into the tab's data by the rules of the game, and says what is left to do on the maze.
    /// `started` is whether the snake counts as going ([`App::snake_started`]). No egui and no maze: tested alone.
    pub(super) fn update(&mut self, msg: SnakeMsg, started: bool) -> Then {
        let still = self.paused && started;
        match msg {
            SnakeMsg::Solver(solver) => {
                self.solver = solver;
                Then::Retarget
            }
            SnakeMsg::Heuristic(heuristic) => {
                self.heuristic = heuristic;
                Then::Retarget
            }
            SnakeMsg::Length(length) => Then::Resize(length),
            SnakeMsg::Paths { next, all } => {
                (self.next_path, self.all_paths) = (next, all);
                Then::Repaint
            }
            SnakeMsg::Auto(auto) => {
                self.auto = auto;
                if !auto {
                    self.dropped_at = None;
                }
                Then::Nothing
            }
            SnakeMsg::Every(every) => {
                self.every = every;
                Then::Nothing
            }
            SnakeMsg::Keep(keep) => {
                self.keep = keep;
                Then::Nothing
            }
            SnakeMsg::Speed(speed) => {
                self.speed = speed;
                Then::Nothing
            }
            SnakeMsg::Start => {
                if self.run.is_some() && self.state != State::Running {
                    self.state = State::Running;
                    self.paused = false;
                    self.dropped_at = None;
                }
                Then::Nothing
            }
            SnakeMsg::Stop => {
                if self.state == State::Running {
                    self.state = State::Stopped;
                    self.dropped_at = None;
                }
                Then::Nothing
            }
            SnakeMsg::Pause => {
                if started {
                    self.paused = !self.paused;
                }
                Then::Nothing
            }
            SnakeMsg::Step if still => Then::Step,
            SnakeMsg::Back if still && !self.history.is_empty() => Then::Back,
            SnakeMsg::Step | SnakeMsg::Back => Then::Nothing,
            SnakeMsg::Reset => Then::Reset,
            SnakeMsg::DropAt(row, col) if self.takes_food() => Then::DropAt(row, col),
            SnakeMsg::DropRandom if self.takes_food() => Then::DropRandom,
            SnakeMsg::DropAt(..) | SnakeMsg::DropRandom => Then::Nothing,
            SnakeMsg::ClearFood => Then::ClearFood,
        }
    }
}

impl App {
    /// Does what the user asked on Snake: the tab's rules first, then what they leave to do on the maze.
    pub(super) fn snake_update(&mut self, msg: SnakeMsg) {
        let started = self.snake_started();
        match self.snake.update(msg, started) {
            Then::Nothing => {}
            Then::Repaint => self.paint_snake(),
            Then::Retarget => self.retarget_snake(),
            Then::Resize(length) => {
                self.settings.snake_length = Some(length);
                if let Some(run) = &mut self.snake.run {
                    run.snake.set_max_len(usize::from(length));
                }
                self.paint_snake();
            }
            Then::Step => self.step_snake(),
            Then::Back => self.step_snake_back(),
            Then::Reset => self.reset_snake(),
            Then::DropAt(row, col) => self.drop_food_at(row, col),
            Then::DropRandom => self.drop_random_food(),
            Then::ClearFood => self.clear_snake_food(),
        }
    }

    /// Why the Snake tab cannot open now, if it cannot.
    pub(super) fn snake_refusal(&self) -> Option<&'static str> {
        match &self.session {
            None => Some(text::play_needs_a_maze()),
            Some(session) if session.draft() => Some(text::play_needs_maze()),
            Some(_) if self.build_watched() => Some(text::play_needs_still()),
            Some(_) => None,
        }
    }

    fn snake_options(&self) -> SolveOptions {
        SolveOptions {
            solver: self.snake.solver,
            heuristic: self.snake.heuristic.kind(),
            all_paths: false,
            heatmap: None,
            show_landmarks: false,
            ..self.forms.solve.options()
        }
    }

    fn snake_length(&self) -> usize {
        usize::from(self.settings.snake_length.unwrap_or(DEFAULT_LENGTH))
    }

    /// Forgets the snake and all that goes with it, for a new maze; the settings stay.
    pub(super) fn forget_snake(&mut self) {
        let snake = &mut self.snake;
        snake.run = None;
        snake.history.clear();
        snake.state = State::Ready;
        snake.paused = false;
        snake.dropped_at = None;
        snake.shown = false;
        snake.painted.clear();
    }

    /// A new snake on the start, or on the first open cell.
    pub(super) fn reset_snake(&mut self) {
        let max_len = self.snake_length();
        let Some(session) = &self.session else { return };
        let maze = session.canvas.maze();
        let start = session
            .selection()
            .sources
            .first()
            .copied()
            .map(|node| maze.own(node))
            .filter(|&node| maze[node] == crate::maze::OPEN)
            .or_else(|| first_open(maze));
        self.snake.history.clear();
        self.snake.state = State::Ready;
        self.snake.paused = false;
        self.snake.dropped_at = None;
        self.snake.run = start.map(|start| Run {
            snake: Snake::new(start, max_len),
            cells: maze.data.clone(),
            since: None,
            before: vec![],
        });
        self.paint_snake();
    }

    /// On entering a tab: a snake ready on Snake, its marks gone elsewhere.
    pub(super) fn enter_snake_tab(&mut self) {
        if self.tab != Tab::Snake {
            if std::mem::take(&mut self.snake.shown)
                && let Some(session) = &mut self.session
            {
                session.stop();
            }
            return;
        }
        if let Some(session) = &mut self.session {
            session.stop();
        }
        self.snake.shown = false;
        let same = self
            .snake
            .run
            .as_ref()
            .zip(self.session.as_ref())
            .is_some_and(|(run, session)| run.cells == session.canvas.maze().data);
        if same {
            self.paint_snake();
        } else {
            self.reset_snake();
        }
    }

    /// Moves the snake by the time gone; pauses away from the tab and starts again on a changed maze.
    pub(super) fn tick_snake(&mut self, ctx: &egui::Context, now: f64) {
        if self.tab != Tab::Snake {
            if let Some(run) = &mut self.snake.run {
                run.since = None;
                run.before.clear();
            }
            self.snake.dropped_at = None;
            return;
        }
        // A run started from a menu here goes on; the snake waits for it.
        if self.session.as_ref().is_none_or(|session| session.is_running()) {
            return;
        }
        let changed = match (&self.snake.run, &self.session) {
            (Some(run), Some(session)) => run.cells != session.canvas.maze().data,
            // A new maze came while on the tab: a new snake, once it is a made maze.
            (None, Some(_)) => self.snake_refusal().is_none(),
            _ => false,
        };
        // Something else redrew the maze, as Reset in the playback row does: the snake comes back.
        let wiped = self
            .snake
            .run
            .as_ref()
            .zip(self.session.as_ref())
            .is_some_and(|(run, session)| session.canvas.mark_of(run.snake.head()) != Some(Mark::SnakeHead));
        if changed {
            self.reset_snake();
        } else if wiped {
            self.snake.shown = false;
            self.paint_snake();
        }
        if self.snake_going() {
            self.keep_dropping(ctx, now);
        }
        // The food the snake can reach ripples while it goes for it; its head lights the trail instead.
        let ripple = self.effects_shown().ripple && self.snake.state != State::Ready && !self.snake.paused;
        if let (true, Some(run), Some(session)) = (ripple, &self.snake.run, &mut self.session)
            && run.snake.moving()
        {
            let reachable: Vec<Node> = run
                .snake
                .foods()
                .iter()
                .copied()
                .filter(|food| !run.snake.stranded().contains(food))
                .collect();
            session.canvas.ripple_from(&reachable);
        }
        let options = self.snake_options();
        // The playback row's steps slider sets the pace, a cell a step.
        let speed = f64::from(self.snake.speed).max(f64::MIN_POSITIVE);
        let (Some(run), Some(session)) = (&mut self.snake.run, &self.session) else {
            return;
        };
        // A stopped snake walks on until it has eaten what it can reach.
        if !run.snake.moving() || self.snake.state == State::Ready || self.snake.paused {
            run.since = None;
            run.before.clear();
            return;
        }
        let since = *run.since.get_or_insert(now);
        let owed = ((now - since) * speed).floor();
        // After a long frame the snake moves on from now rather than racing to catch up.
        let due = owed.min(MAX_CATCH_UP);
        let mut moved = false;
        for _ in 0..due as usize {
            if let Some(next) = run.snake.stepped(session.canvas.maze(), &options) {
                let before = std::mem::replace(&mut run.snake, next);
                run.before = before.body().collect();
                keep(&mut self.snake.history, before);
                moved = true;
            }
        }
        run.since = Some(if owed > due { now } else { since + due / speed });
        if moved {
            self.paint_snake();
        }
        ctx.request_repaint();
    }

    /// The snake as drawn now: gliding from where it was before its last step, by how far the next step is owed.
    pub(super) fn snake_glide(&self, now: f64) -> Option<Glide> {
        let run = self.snake.run.as_ref().filter(|_| self.tab == Tab::Snake)?;
        let speed = f64::from(self.snake.speed).max(f64::MIN_POSITIVE);
        let along = run.since.map_or(1.0, |since| ((now - since) * speed).clamp(0.0, 1.0));
        Some(Glide {
            body: run.snake.body().collect(),
            before: run.before.clone(),
            along: along as f32,
            look: None,
        })
    }

    /// Food on the cell, if it may go there.
    fn drop_food_at(&mut self, row: usize, col: usize) {
        let options = self.snake_options();
        let (Some(run), Some(session)) = (&mut self.snake.run, &self.session) else {
            return;
        };
        let Some(cell) = session.canvas.node(row, col) else { return };
        match run.snake.drop_food(session.canvas.maze(), cell, &options) {
            Ok(()) => self.prompts.error = None,
            Err(Refusal::Full) => self.prompts.error = Some(text::snake_full(MAX_FOOD)),
            Err(Refusal::NotOpen | Refusal::Taken) => {}
        }
        self.paint_snake();
    }

    /// Whether the snake is started and not paused: it moves and food drops by itself.
    pub(super) fn snake_going(&self) -> bool {
        self.snake.state == State::Running && !self.snake.paused
    }

    /// Whether the snake counts as a run going, for the recorder: started, and once stopped until it has
    /// eaten the food it can reach.
    pub(super) fn snake_started(&self) -> bool {
        let Some(run) = self.snake.run.as_ref().filter(|_| self.tab == Tab::Snake) else {
            return false;
        };
        match self.snake.state {
            State::Ready => false,
            State::Running => true,
            State::Stopped => run.snake.moving(),
        }
    }

    /// One cell on.
    fn step_snake(&mut self) {
        let options = self.snake_options();
        let (Some(run), Some(session)) = (&mut self.snake.run, &self.session) else {
            return;
        };
        if let Some(next) = run.snake.stepped(session.canvas.maze(), &options) {
            let before = std::mem::replace(&mut run.snake, next);
            run.before.clear();
            keep(&mut self.snake.history, before);
            self.paint_snake();
        }
    }

    /// The snake as it was before its last step, its food too.
    fn step_snake_back(&mut self) {
        let Some(before) = self.snake.history.pop_back() else { return };
        if let Some(run) = &mut self.snake.run {
            run.snake = before;
            run.since = None;
            run.before.clear();
        }
        self.paint_snake();
    }

    /// Only while paused, as Step.
    pub(super) fn can_step_snake_back(&self) -> bool {
        self.snake.paused && self.snake_started() && !self.snake.history.is_empty()
    }

    /// Drops food on a random cell the snake can reach.
    fn drop_random_food(&mut self) {
        let options = self.snake_options();
        let (Some(run), Some(session)) = (&mut self.snake.run, &self.session) else {
            return;
        };
        match run.snake.drop_random(session.canvas.maze(), &options, rand::random()) {
            Ok(_) => self.prompts.error = None,
            Err(Refusal::Full) => self.prompts.error = Some(text::snake_full(MAX_FOOD)),
            Err(Refusal::NotOpen | Refusal::Taken) => {}
        }
        self.paint_snake();
    }

    /// With Keep dropping on, drops food each time the gap has passed while fewer than the most to keep are down.
    fn keep_dropping(&mut self, ctx: &egui::Context, now: f64) {
        if !self.snake.auto {
            self.snake.dropped_at = None;
            return;
        }
        let down = self.snake.run.as_ref().map_or(usize::MAX, |run| run.snake.foods().len());
        let last = *self.snake.dropped_at.get_or_insert(now);
        if down < self.snake.keep && now - last >= f64::from(self.snake.every) {
            self.snake.dropped_at = Some(now);
            self.snake_update(SnakeMsg::DropRandom);
        }
        ctx.request_repaint_after(std::time::Duration::from_secs_f32(0.1));
    }

    fn clear_snake_food(&mut self) {
        if let Some(run) = &mut self.snake.run {
            run.snake.clear_food();
        }
        self.paint_snake();
    }

    /// Heads afresh for the closest food, as after the solver changes.
    fn retarget_snake(&mut self) {
        let options = self.snake_options();
        if let (Some(run), Some(session)) = (&mut self.snake.run, &self.session) {
            run.snake.retarget(session.canvas.maze(), &options);
        }
        self.paint_snake();
    }

    /// Shows the paths, the food and the snake on the canvas.
    fn paint_snake(&mut self) {
        let options = self.snake_options();
        let (next_path, all_paths) = (self.snake.next_path, self.snake.all_paths);
        let (Some(run), Some(session)) = (&mut self.snake.run, &mut self.session) else {
            return;
        };
        if !self.snake.shown {
            session.stop();
            // The start and goal belong to Solve; here the snake and its food are shown alone.
            session.canvas.reset_colors();
            self.snake.shown = true;
        }
        let snake = &mut run.snake;
        let mut marks: Vec<(Node, Mark)> = vec![];
        // Every leg in the path's colour, fading by its place; nearer legs drawn last, over farther ones.
        let legs = if all_paths {
            snake.chain(session.canvas.maze(), &options)
        } else if next_path {
            vec![snake.route().to_vec()]
        } else {
            vec![]
        };
        for (rank, leg) in legs.iter().enumerate().rev() {
            let rank = u8::try_from(rank).unwrap_or(u8::MAX);
            marks.extend(leg.iter().map(|&node| (node, Mark::Leg(rank))));
        }
        marks.extend(
            snake
                .foods()
                .iter()
                .map(|food| (*food, Mark::Food(!snake.stranded().contains(food)))),
        );
        // Behind the head, the body fades from its own colour to the tail's.
        let last = snake.body().count().saturating_sub(2).max(1);
        marks.extend(snake.body().enumerate().skip(1).map(|(at, node)| {
            let level = u8::try_from((at - 1) * 255 / last).unwrap_or(u8::MAX);
            (node, Mark::SnakeBody(level))
        }));
        marks.push((snake.head(), Mark::SnakeHead));
        // Only the snake's own marks that are not put back come off, so the effects keep what they remember of
        // its walk and the head pops only where it is new.
        let gone: Vec<Node> = self
            .snake
            .painted
            .iter()
            .copied()
            .filter(|node| !marks.iter().any(|(kept, _)| kept == node))
            .collect();
        session.canvas.unmark(&gone);
        session.canvas.apply(&marks);
        self.snake.painted = marks.into_iter().map(|(node, _)| node).collect();
    }

    /// The form of the Snake tab.
    /// The Snake tab's settings and numbers.
    pub(super) fn snake_tab(&mut self, ui: &mut egui::Ui) {
        let shape = self
            .session
            .as_ref()
            .map(|s| (s.canvas.maze().unit_shape, s.canvas.maze().wrap(), s.canvas.maze().has_shortcuts()));
        let length = self.settings.snake_length.unwrap_or(DEFAULT_LENGTH);
        for msg in snake_view(ui, &self.snake, length, shape) {
            self.snake_update(msg);
        }
    }

    /// Start and Stop, in the actions row.
    pub(super) fn snake_actions(&mut self, ui: &mut egui::Ui, height: f32) {
        for msg in actions_view(ui, &self.snake, &self.style.scheme, height) {
            self.snake_update(msg);
        }
    }
}

/// The Snake tab drawn from its data: only what the user did comes back.
fn snake_view(
    ui: &mut egui::Ui,
    tab: &SnakeTab,
    mut length: u16,
    shape: Option<(crate::maze::UnitShape, crate::maze::Wrap, bool)>,
) -> Vec<SnakeMsg> {
    let mut msgs = vec![];
    ui.label(text::snake_how());
    ui.add_space(6.0);
    let mut solver = tab.solver;
    if pickers::solver(ui, egui::ComboBox::from_label(text::solver()), &mut solver) {
        msgs.push(SnakeMsg::Solver(solver));
    }
    if solver.row().heuristic {
        let mut heuristic = tab.heuristic.clone();
        ui.indent("snake heuristic", |ui| {
            if super::forms::heuristic_ui(ui, "snake heuristic", &mut heuristic, shape) {
                msgs.push(SnakeMsg::Heuristic(heuristic));
            }
        });
    }
    let slider = egui::Slider::new(&mut length, LENGTHS).digits().text(text::snake_length());
    if ui.add(slider).on_hover_text(text::snake_length_hint()).changed() {
        msgs.push(SnakeMsg::Length(length));
    }
    ui.add_space(6.0);
    let (mut next, mut all) = (tab.next_path, tab.all_paths);
    let next_changed = ui.checkbox(&mut next, text::snake_next_path()).changed();
    let all_changed = ui
        .checkbox(&mut all, text::snake_all_paths())
        .on_hover_text(text::snake_all_paths_hint())
        .changed();
    if next_changed || all_changed {
        msgs.push(SnakeMsg::Paths { next, all });
    }
    ui.add_space(6.0);
    let mut auto = tab.auto;
    if ui
        .checkbox(&mut auto, text::snake_auto())
        .on_hover_text(text::snake_auto_hint())
        .changed()
    {
        msgs.push(SnakeMsg::Auto(auto));
    }
    ui.add_enabled_ui(tab.auto, |ui| {
        let (mut every, mut keep) = (tab.every, tab.keep);
        let slider = egui::Slider::new(&mut every, EVERY_RANGE)
            .digits()
            .step_by(0.5)
            .text(text::snake_every());
        if ui.add(slider).on_hover_text(text::snake_every_hint()).changed() {
            msgs.push(SnakeMsg::Every(every));
        }
        let slider = egui::Slider::new(&mut keep, 1..=MAX_FOOD).digits().text(text::snake_keep());
        if ui.add(slider).on_hover_text(text::snake_keep_hint()).changed() {
            msgs.push(SnakeMsg::Keep(keep));
        }
    });
    ui.add_space(6.0);
    let Some(run) = &tab.run else { return msgs };
    let snake = &run.snake;
    egui::Grid::new("snake stats").num_columns(2).show(ui, |ui| {
        let mut row = |name: &str, value: String| {
            ui.label(name);
            ui.label(text::number(&value));
            ui.end_row();
        };
        row(text::snake_food(), format!("{}/{MAX_FOOD}", snake.foods().len()));
        row(text::snake_eaten(), snake.eaten.to_string());
        row(text::snake_steps(), snake.steps.to_string());
        row(text::snake_long(), snake.body().count().to_string());
    });
    if !snake.stranded().is_empty() {
        ui.weak(text::snake_stranded(snake.stranded().len()));
    }
    msgs
}

/// Start and Stop drawn from the tab's data.
fn actions_view(ui: &mut egui::Ui, tab: &SnakeTab, scheme: &crate::cli::ColorScheme, height: f32) -> Vec<SnakeMsg> {
    let can_start = tab.run.is_some() && tab.state != State::Running;
    let can_stop = tab.state == State::Running;
    let mut msgs = vec![];
    ui.horizontal(|ui| {
        let half = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        let size = egui::vec2(half, height);
        if look::button(ui, scheme, text::snake_start(), true, can_start, size)
            .on_hover_text(text::snake_start_hint())
            .clicked()
        {
            msgs.push(SnakeMsg::Start);
        }
        if look::button(ui, scheme, text::snake_stop(), false, can_stop, size)
            .on_hover_text(text::snake_stop_hint())
            .clicked()
        {
            msgs.push(SnakeMsg::Stop);
        }
    });
    msgs
}

fn first_open(maze: &Maze) -> Option<Node> {
    (0..maze.rows())
        .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
        .find(|&(row, col)| maze.data[row][col] == crate::maze::OPEN)
        .and_then(|(row, col)| maze.factory().at(row, col))
}

/// Keeps `before` for Back, forgetting the oldest past the most kept.
fn keep(history: &mut VecDeque<Snake>, before: Snake) {
    if history.len() >= MOST_KEPT {
        history.pop_front();
    }
    history.push_back(before);
}

#[cfg(test)]
mod tests {
    use super::super::{Launch, Options, settings};
    use super::*;
    use crate::maze::UnitShape;

    /// The tab's data with a snake on one cell, as the rules see it: no window and no maze.
    fn tab_with_snake() -> SnakeTab {
        let start = crate::maze::NodeFactory::new(3, 3).at(1, 1).unwrap();
        SnakeTab {
            run: Some(Run {
                snake: Snake::new(start, 3),
                cells: vec![],
                since: None,
                before: vec![],
            }),
            ..SnakeTab::default()
        }
    }

    #[test]
    fn start_stop_and_pause_follow_the_rules_without_a_window() {
        let mut tab = SnakeTab::default();
        assert_eq!(tab.update(SnakeMsg::Start, false), Then::Nothing);
        assert_eq!(tab.state, State::Ready, "no snake, no start");

        let mut tab = tab_with_snake();
        assert_eq!(tab.update(SnakeMsg::DropAt(0, 0), false), Then::DropAt(0, 0), "a ready snake takes food");
        assert_eq!(tab.update(SnakeMsg::Pause, false), Then::Nothing);
        assert!(!tab.paused, "only a started snake pauses");
        tab.update(SnakeMsg::Start, false);
        assert_eq!((tab.state, tab.paused), (State::Running, false));
        tab.update(SnakeMsg::Pause, true);
        assert!(tab.paused);
        assert_eq!(tab.update(SnakeMsg::Step, true), Then::Step);
        assert_eq!(tab.update(SnakeMsg::Back, true), Then::Nothing, "nothing to go back to");
        tab.update(SnakeMsg::Stop, true);
        assert_eq!(tab.state, State::Stopped);
        assert_eq!(tab.update(SnakeMsg::DropRandom, true), Then::Nothing, "a stopped snake takes no food");
        tab.update(SnakeMsg::Start, true);
        assert_eq!((tab.state, tab.paused), (State::Running, false), "start again unpauses");
    }

    #[test]
    fn settings_land_in_the_tab_and_say_what_the_maze_needs() {
        let mut tab = tab_with_snake();
        assert_eq!(tab.update(SnakeMsg::Solver(SolverKind::Dfs), false), Then::Retarget);
        assert_eq!(tab.solver, SolverKind::Dfs);
        assert_eq!(tab.update(SnakeMsg::Paths { next: false, all: true }, false), Then::Repaint);
        assert_eq!((tab.next_path, tab.all_paths), (false, true));
        assert_eq!(tab.update(SnakeMsg::Length(9), false), Then::Resize(9));
        tab.dropped_at = Some(1.0);
        tab.update(SnakeMsg::Auto(false), false);
        assert_eq!(tab.dropped_at, None, "turning dropping off forgets when food last fell");
    }

    fn ready() -> App {
        let options = Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        };
        let mut app = App::new(options, settings::Settings::default());
        (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 9, 9);
        (app.forms.create.seed, app.forms.create.keep_seed) = (4, true);
        app.new_grid();
        app.pick_end((0, 0), false);
        app.generate_maze(false);
        app.tab = Tab::Snake;
        app.enter_tab();
        app.snake_update(SnakeMsg::Start);
        app
    }

    fn open_cells(app: &App) -> Vec<(usize, usize)> {
        let maze = app.session().canvas.maze();
        (0..maze.rows())
            .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
            .filter(|&(row, col)| maze.data[row][col] == crate::maze::OPEN)
            .collect()
    }

    #[test]
    fn the_snake_waits_on_the_start_and_eats_what_is_dropped() {
        let ctx = egui::Context::default();
        let mut app = ready();
        let run = app.snake.run.as_ref().expect("a snake on a made maze");
        let start = app.session().selection().sources[0];
        assert_eq!(run.snake.head(), start);
        let before = app.session().canvas.maze().data.clone();
        let far = *open_cells(&app).last().unwrap();
        app.snake_update(SnakeMsg::drop_at(far));
        assert!(app.snake.run.as_ref().unwrap().snake.moving());
        let mut now = 0.0;
        while app.snake.run.as_ref().unwrap().snake.moving() {
            now += 1.0;
            app.tick_snake(&ctx, now);
        }
        let snake = &app.snake.run.as_ref().unwrap().snake;
        assert_eq!(snake.eaten, 1);
        assert_eq!(app.session().canvas.maze().data, before, "the maze is left alone");
        assert_eq!(
            app.session()
                .canvas
                .marks()
                .iter()
                .filter(|m| **m == Some(Mark::SnakeHead))
                .count(),
            1
        );
    }

    #[test]
    fn the_eleventh_food_is_refused_and_leaving_pauses() {
        let ctx = egui::Context::default();
        let mut app = ready();
        let cells = open_cells(&app);
        for &cell in cells.iter().rev().take(MAX_FOOD + 1) {
            app.snake_update(SnakeMsg::drop_at(cell));
        }
        assert_eq!(app.snake.run.as_ref().unwrap().snake.foods().len(), MAX_FOOD);
        assert!(app.prompts.error.is_some());
        app.tab = Tab::Solve;
        app.enter_tab();
        app.tick_snake(&ctx, 50.0);
        assert_eq!(app.snake.run.as_ref().unwrap().snake.steps, 0, "paused away from the tab");
        let marks = app.session().canvas.marks();
        let gone = |mark: &Mark| matches!(mark, Mark::SnakeBody(_) | Mark::SnakeHead | Mark::Leg(_) | Mark::Food(_));
        assert!(marks.iter().flatten().all(|mark| !gone(mark)), "its marks gone");
        app.tab = Tab::Snake;
        app.enter_tab();
        assert_eq!(app.snake.run.as_ref().unwrap().snake.foods().len(), MAX_FOOD, "kept");
    }

    #[test]
    fn a_draft_has_no_snake_and_a_changed_maze_a_new_one() {
        let options = Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        };
        let mut app = App::new(options, settings::Settings::default());
        (app.forms.create.rows, app.forms.create.cols) = (7, 7);
        app.new_grid();
        assert!(app.snake_refusal().is_some());

        let ctx = egui::Context::default();
        let mut app = ready();
        app.snake_update(SnakeMsg::drop_at(*open_cells(&app).last().unwrap()));
        let start = app.snake.run.as_ref().unwrap().snake.head();
        let wall = (0..9)
            .flat_map(|row| (0..9).map(move |col| (row, col)))
            .find(|&(row, col)| app.session().canvas.maze().data[row][col] != crate::maze::OPEN)
            .unwrap();
        app.session_mut().canvas.set_cell(wall, crate::maze::OPEN);
        app.tick_snake(&ctx, 1.0);
        let snake = &app.snake.run.as_ref().unwrap().snake;
        assert!(snake.foods().is_empty() && snake.head() == start);
    }

    #[test]
    fn food_drops_at_random_by_button_and_by_itself_up_to_the_most_kept() {
        let ctx = egui::Context::default();
        let mut app = ready();
        assert_eq!((app.snake.speed, app.snake_length()), (5.0, 3), "the defaults");
        app.snake_update(SnakeMsg::DropRandom);
        assert_eq!(app.snake.run.as_ref().unwrap().snake.foods().len(), 1);
        app.snake_update(SnakeMsg::ClearFood);
        (app.snake.auto, app.snake.every, app.snake.keep) = (true, 1.0, 2);
        // A huge pace walks to each food the moment it drops, so stop the snake from eating.
        app.snake.speed = 1e-9;
        for second in 0..6 {
            app.tick_snake(&ctx, f64::from(second));
        }
        assert_eq!(app.snake.run.as_ref().unwrap().snake.foods().len(), 2, "no more than kept");
    }

    #[test]
    fn the_head_lights_the_effects_on_snake_and_some_are_left_out() {
        let mut app = ready();
        app.style.effects = crate::gui::lighting::Effects {
            torch: true,
            along: crate::gui::lighting::Along::every(true),
            ..Default::default()
        };
        let (effects, light) = app.lighting();
        let head = app.snake.run.as_ref().unwrap().snake.head();
        assert_eq!(light.map(|light| light.cell), Some(head));
        let along = effects.effects.along;
        assert_eq!(
            along,
            crate::gui::lighting::Along {
                trail: true,
                ..crate::gui::lighting::Along::every(false)
            }
        );
        assert!(effects.effects.torch);
    }

    #[test]
    fn ripples_start_from_the_food_and_not_the_head() {
        let ctx = egui::Context::default();
        let mut app = ready();
        app.style.effects = crate::gui::lighting::Effects {
            ripple: true,
            ..Default::default()
        };
        let far = *open_cells(&app).last().unwrap();
        app.snake_update(SnakeMsg::drop_at(far));
        let food = app.snake.run.as_ref().unwrap().snake.foods()[0];
        let mut now = 0.0;
        for _ in 0..3 {
            now += 0.25;
            let motion = app.session().canvas.motion() + 2.0;
            app.session_mut().canvas.set_clocks(0.0, motion);
            app.tick_snake(&ctx, now);
        }
        let canvas = &app.session().canvas;
        let pulses = canvas.pulse_centres();
        assert!(!pulses.is_empty(), "the food ripples");
        assert!(pulses.iter().all(|&at| at == canvas.centre_of(food)), "only the food does");
    }

    #[test]
    fn a_paused_snake_steps_by_hand_and_back() {
        let ctx = egui::Context::default();
        let mut app = ready();
        app.snake_update(SnakeMsg::drop_at(*open_cells(&app).last().unwrap()));
        app.snake_update(SnakeMsg::Pause);
        app.tick_snake(&ctx, 0.0);
        app.tick_snake(&ctx, 10.0);
        let head = |app: &App| app.snake.run.as_ref().unwrap().snake.head();
        let start = head(&app);
        assert_eq!(app.snake.run.as_ref().unwrap().snake.steps, 0, "paused");
        app.snake_update(SnakeMsg::Step);
        app.snake_update(SnakeMsg::Step);
        assert_eq!(app.snake.run.as_ref().unwrap().snake.steps, 2);
        assert!(app.can_step_snake_back());
        app.snake_update(SnakeMsg::Back);
        app.snake_update(SnakeMsg::Back);
        assert_eq!((head(&app), app.snake.run.as_ref().unwrap().snake.steps), (start, 0));
        assert!(!app.can_step_snake_back());
    }

    #[test]
    fn a_running_snake_cannot_step_back() {
        let mut app = ready();
        app.snake_update(SnakeMsg::drop_at(*open_cells(&app).last().unwrap()));
        app.snake_update(SnakeMsg::Pause);
        app.snake_update(SnakeMsg::Step);
        app.snake_update(SnakeMsg::Pause);
        assert!(!app.snake.paused && !app.can_step_snake_back(), "Back waits for a pause");
        let steps = app.snake.run.as_ref().unwrap().snake.steps;
        app.snake_update(SnakeMsg::Back);
        assert_eq!(app.snake.run.as_ref().unwrap().snake.steps, steps);
        app.snake_update(SnakeMsg::Pause);
        assert!(app.can_step_snake_back());
    }

    #[test]
    fn the_body_fades_from_its_own_colour_to_the_tail_colour() {
        let mut app = ready();
        app.snake_update(SnakeMsg::drop_at(*open_cells(&app).last().unwrap()));
        app.snake_update(SnakeMsg::Pause);
        for _ in 0..3 {
            app.snake_update(SnakeMsg::Step);
        }
        let marks = app.session().canvas.marks();
        let levels: Vec<u8> = marks
            .iter()
            .filter_map(|mark| match mark {
                Some(Mark::SnakeBody(level)) => Some(*level),
                _ => None,
            })
            .collect();
        assert_eq!(levels.iter().copied().min(), Some(0), "the neck is the body colour: {levels:?}");
        assert_eq!(levels.iter().copied().max(), Some(255), "the tip is the tail colour: {levels:?}");
    }

    #[test]
    fn dimming_darkens_only_unmarked_passages() {
        let mut app = ready();
        let open = open_cells(&app);
        let (row, col) = open[open.len() / 2];
        let index = row * app.session().canvas.maze().cols() + col;
        let head = app.snake.run.as_ref().unwrap().snake.head();
        let head = head.row * app.session().canvas.maze().cols() + head.col;
        let before = app.session().canvas.colours();
        app.session_mut().canvas.set_dim(0.2);
        let after = app.session().canvas.colours();
        let light = |c: egui::Color32| u32::from(c.r()) + u32::from(c.g()) + u32::from(c.b());
        assert!(light(after[index]) < light(before[index]), "a passage dims");
        assert_eq!(after[head], before[head], "the snake does not");
    }

    #[test]
    fn a_new_maze_starts_the_snake_afresh_even_with_the_same_cells() {
        let ctx = egui::Context::default();
        let mut app = ready();
        app.snake_update(SnakeMsg::drop_at(*open_cells(&app).last().unwrap()));
        app.snake_update(SnakeMsg::Pause);
        app.snake_update(SnakeMsg::Step);
        // The same seed makes the same cells again.
        app.generate_maze(false);
        assert!(app.snake.run.is_none() && !app.snake.paused && !app.can_step_snake_back());
        app.tab = Tab::Snake;
        app.tick_snake(&ctx, 0.0);
        let snake = &app.snake.run.as_ref().expect("a new snake").snake;
        assert_eq!((snake.steps, snake.foods().len()), (0, 0));
    }

    #[test]
    fn a_solver_with_a_heuristic_uses_the_snakes_own() {
        let mut app = ready();
        app.snake.solver = SolverKind::AStar;
        app.snake.heuristic = ArgHeuristic::Dijkstra;
        assert_eq!(app.snake_options().heuristic, ArgHeuristic::Dijkstra.kind());
    }

    #[test]
    fn the_snake_waits_for_start_and_after_stop_eats_what_is_down() {
        let ctx = egui::Context::default();
        let mut app = ready();
        app.reset_snake();
        assert_eq!(app.snake.state, State::Ready);
        let cells = open_cells(&app);
        app.snake_update(SnakeMsg::drop_at(*cells.last().unwrap()));
        app.snake_update(SnakeMsg::drop_at(cells[cells.len() / 2]));
        app.tick_snake(&ctx, 0.0);
        app.tick_snake(&ctx, 5.0);
        let snake = |app: &App| app.snake.run.as_ref().unwrap().snake.clone();
        assert_eq!((snake(&app).steps, snake(&app).foods().len()), (0, 2), "food waits, the snake too");
        assert!(!app.snake_started());
        app.snake_update(SnakeMsg::Start);
        assert!(app.snake_started(), "a run going, for the recorder");
        app.snake_update(SnakeMsg::Stop);
        app.snake_update(SnakeMsg::DropRandom);
        app.snake_update(SnakeMsg::drop_at(cells[0]));
        assert_eq!(snake(&app).foods().len(), 2, "no new food once stopped");
        assert!(app.snake_started(), "still going while food is down");
        let mut now = 1.0;
        while app.snake_started() {
            now += 1.0;
            app.tick_snake(&ctx, now);
            assert!(now < 10_000.0);
        }
        assert_eq!((snake(&app).eaten, snake(&app).foods().len()), (2, 0), "it ate all");
    }

    #[test]
    fn start_begins_a_recording_that_holds_the_snake_and_ends_once_stopped_and_fed() {
        use super::super::recorder::Phase;
        let ctx = egui::Context::default();
        let mut app = ready();
        app.reset_snake();
        app.recorder.on = true;
        app.record(&ctx);
        assert_eq!(app.recorder.phase(), Phase::Idle, "nothing before Start");
        app.snake_update(SnakeMsg::drop_at(*open_cells(&app).last().unwrap()));
        app.snake_update(SnakeMsg::Start);
        app.record(&ctx);
        assert!(matches!(app.recorder.phase(), Phase::LeadIn(_)));
        assert!(app.snake.paused, "the lead-in holds the snake");
        app.snake_update(SnakeMsg::Stop);
        app.record(&ctx);
        assert!(app.recorder.is_recording(), "the snake still has food to eat");
        // As if the lead-in were over.
        app.snake.paused = false;
        let mut now = 0.0;
        while app.snake_started() {
            now += 1.0;
            app.tick_snake(&ctx, now);
            let snake = &app.snake.run.as_ref().unwrap().snake;
            assert!(now < 1000.0, "{:?} {} {:?}", app.snake.state, app.snake.paused, snake.route().len());
        }
        assert!(!app.snake_started(), "fed and stopped: the run is over");
        app.abort_recording();
    }
}
