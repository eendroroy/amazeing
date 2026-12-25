//! Mouse: a micromouse learns a maze of rooms, goes back to the start and runs the shortest route it found.

use super::canvas::{Glide, SeenSide};
use super::session::{FRAME_BUDGET, Session};
use super::text;
use super::walker::Walk;
use super::{App, Discard, Tab, look};
use crate::engine::{
    Before, CONTEST_SIZES, Explorer, Mark, Mouse, Part, Rooms, Rule, Tally, contest_maze, contest_rules,
};
use crate::maze::{Maze, Node, Random};
use crate::micromouse::{self, Pieces};
use eframe::egui;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use web_time::Instant;

/// Steps a second when never set: a full-size contest maze is learned in about half a minute.
const SPEED: f32 = 20.0;
/// The most steps one frame takes.
const MAX_CATCH_UP: f64 = 500.0;
/// The most steps Back can undo.
const MOST_KEPT: usize = 2000;
/// How tall the list of maps may grow, in points.
const MAPS_HEIGHT: f32 = 220.0;

/// Where the mouse is in its run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    /// On the start, waiting for Start.
    Ready,
    Running,
    /// Ended by Stop where it was.
    Stopped,
}

/// The mouse and how it is shown.
pub(super) struct MouseTab {
    pub(super) run: Option<Run>,
    /// Steps a second, set by the playback row's slider while on Mouse.
    pub(super) speed: f32,
    /// Whether walls it has not seen are drawn as not known.
    pub(super) only_known: bool,
    /// Whether the best route it knows shows.
    pub(super) best: bool,
    /// Whether the map's text shows instead of the maze.
    pub(super) text: bool,
    /// Rooms a side of a new contest maze.
    pub(super) size: usize,
    pub(super) explorer: Explorer,
    pub(super) state: State,
    /// Whether the mouse stands still, for stepping by hand.
    pub(super) paused: bool,
    /// What each step changed, the latest last, for Back.
    history: VecDeque<Before>,
    /// Whether the mouse's marks are on the canvas.
    shown: bool,
    /// The mark last put on each cell.
    painted: Vec<Option<Mark>>,
    maps: Maps,
}

impl Default for MouseTab {
    fn default() -> Self {
        Self {
            run: None,
            speed: SPEED,
            only_known: true,
            best: true,
            text: false,
            size: CONTEST_SIZES[0],
            explorer: Explorer::default(),
            state: State::Ready,
            paused: false,
            history: VecDeque::new(),
            shown: false,
            painted: vec![],
            maps: Maps::default(),
        }
    }
}

/// The micromouse maps of one folder and the folders in it.
#[derive(Default)]
struct Maps {
    folder: String,
    files: Vec<PathBuf>,
    filter: String,
    /// Whether the folder was listed since the app opened.
    listed: bool,
}

/// A mouse on one maze.
pub(super) struct Run {
    pub(super) rooms: Rooms,
    pub(super) mouse: Mouse,
    /// The text of the maze's map, cut up by cell.
    pieces: Option<Arc<Pieces>>,
    /// The moves of the maze's shortest route, if there is one.
    shortest: Option<u32>,
    /// The contest's rules, and whether the maze keeps each.
    rules: [(Rule, bool); 6],
    /// The maze as it was when the mouse was put on it; a new mouse once it changes.
    cells: Vec<Vec<i8>>,
    /// When, on the app's clock, the last step was owed from; none while still or away.
    since: Option<f64>,
    /// The room and heading before the last timed step, for gliding from them; none while still.
    before: Option<(usize, usize)>,
    /// The sides of rooms it first saw since it was last painted.
    learned: Vec<(usize, usize)>,
    /// The cells it came through since it was last painted, for the effects.
    passed: Vec<(usize, usize)>,
}

/// Something the user does on Mouse. Every button, key and setting comes through [`App::mouse_update`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum MouseMsg {
    Walk(Walk),
    Start,
    Stop,
    OnlyKnown(bool),
    Best(bool),
    /// The map's text rather than the maze.
    Text(bool),
    Size(usize),
    Explorer(Explorer),
}

/// What a message leaves to do on the maze.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Then {
    Nothing,
    Repaint,
    Step,
    Back,
    Reset,
    /// A new mouse that sets off at once.
    Restart,
}

impl MouseTab {
    /// The tab as it opens, on the map's text or the maze.
    pub(super) fn showing(text: bool) -> Self {
        Self { text, ..Self::default() }
    }

    /// Whether the mouse is on its way: started, and neither stopped nor finished.
    fn started(&self) -> bool {
        self.state == State::Running && self.run.as_ref().is_some_and(|run| !run.mouse.finished())
    }

    /// Takes `msg` into the tab's data, and says what is left to do on the maze. No egui and no maze: tested alone.
    fn update(&mut self, msg: MouseMsg) -> Then {
        let started = self.started();
        let still = started && self.paused;
        match msg {
            MouseMsg::Start if self.run.is_none() || started => Then::Nothing,
            MouseMsg::Start if self.state == State::Ready => {
                self.state = State::Running;
                self.paused = false;
                Then::Nothing
            }
            MouseMsg::Start => Then::Restart,
            MouseMsg::Stop => {
                if started {
                    self.state = State::Stopped;
                    self.paused = false;
                }
                Then::Nothing
            }
            MouseMsg::Walk(Walk::Pause) => {
                self.paused = started && !self.paused;
                Then::Nothing
            }
            MouseMsg::Walk(Walk::Step) if still => Then::Step,
            MouseMsg::Walk(Walk::Back) if still && !self.history.is_empty() => Then::Back,
            MouseMsg::Walk(Walk::Step | Walk::Back) => Then::Nothing,
            MouseMsg::Walk(Walk::Reset) => Then::Reset,
            MouseMsg::Walk(Walk::Speed(speed)) => {
                self.speed = speed;
                Then::Nothing
            }
            MouseMsg::OnlyKnown(only_known) => {
                self.only_known = only_known;
                Then::Repaint
            }
            MouseMsg::Best(best) => {
                self.best = best;
                Then::Repaint
            }
            MouseMsg::Text(text) => {
                self.text = text;
                Then::Nothing
            }
            MouseMsg::Size(size) => {
                self.size = size;
                Then::Nothing
            }
            MouseMsg::Explorer(explorer) if explorer == self.explorer => Then::Nothing,
            MouseMsg::Explorer(explorer) => {
                self.explorer = explorer;
                Then::Reset
            }
        }
    }
}

impl Run {
    fn new(maze: &Maze, explorer: Explorer) -> Option<Self> {
        let rooms = Rooms::of(maze)?;
        Some(Self {
            mouse: Mouse::new(&rooms, explorer),
            pieces: micromouse::pieces(maze).map(Arc::new),
            shortest: rooms.shortest(),
            rules: contest_rules(&rooms),
            rooms,
            cells: maze.data.clone(),
            since: None,
            before: None,
            learned: vec![],
            passed: vec![],
        })
    }

    /// One step on, kept for Back.
    fn step(&mut self, history: &mut VecDeque<Before>) -> bool {
        let Some(before) = self.mouse.step(&self.rooms) else { return false };
        self.before = Some((before.at(), before.heading()));
        self.passed.extend(self.cells_to(before.at()));
        self.learned.extend(before.learned());
        if history.len() >= MOST_KEPT {
            history.pop_front();
        }
        history.push_back(before);
        true
    }

    /// One step back; the cells it leaves come back.
    fn back(&mut self, before: Before) -> Vec<(usize, usize)> {
        let left = self.cells_to(before.at());
        self.mouse.back(&self.rooms, before);
        left
    }

    /// The cells from the room `was`, less its own, to the one the mouse is in: the opening between, if they have one,
    /// and the room. None if it is there still.
    fn cells_to(&self, was: usize) -> Vec<(usize, usize)> {
        let (rooms, at) = (&self.rooms, self.mouse.at());
        if was == at {
            return vec![];
        }
        let side = (0..4).find(|&side| rooms.next(was, side) == Some(at));
        let between = side.and_then(|side| rooms.between(was, side));
        between.into_iter().chain([rooms.cell(at)]).collect()
    }

    /// The mark of each cell, row by row: what the mouse knows, where it has been, its best route and itself.
    fn marks(&self, only_known: bool, best: bool) -> Vec<Option<Mark>> {
        let (rooms, mouse) = (&self.rooms, &self.mouse);
        let cols = self.cells.first().map_or(0, Vec::len);
        let mut marks = vec![None; self.cells.len() * cols];
        let mut put = |cell: Option<(usize, usize)>, mark: Mark| {
            if let Some((row, col)) = cell {
                marks[row * cols + col] = Some(mark);
            }
        };
        for room in 0..rooms.len() {
            if mouse.visited(room) {
                put(Some(rooms.cell(room)), Mark::Traversed);
            }
            // Each side once, from the room left of it or above it.
            for side in [1, 2] {
                let Some(next) = rooms.next(room, side) else { continue };
                match mouse.known(room, side) {
                    None if only_known => put(rooms.between(room, side), Mark::Unseen),
                    Some(false) if mouse.visited(room) && mouse.visited(next) => {
                        put(rooms.between(room, side), Mark::Traversed);
                    }
                    _ => {}
                }
            }
        }
        if best {
            let route = mouse.best(rooms);
            for pair in route.windows(2) {
                let side = (0..4).find(|&side| rooms.next(pair[0], side) == Some(pair[1]));
                put(side.and_then(|side| rooms.between(pair[0], side)), Mark::Path);
                put(Some(rooms.cell(pair[1])), Mark::Path);
            }
        }
        put(Some(rooms.cell(rooms.start)), Mark::Source);
        for &goal in &rooms.goals {
            put(Some(rooms.cell(goal)), Mark::Destination);
        }
        put(Some(rooms.cell(mouse.at())), Mark::Mouse);
        marks
    }
}

impl App {
    /// Does what the user asked on Mouse: the tab's rules first, then what they leave to do on the maze.
    pub(super) fn mouse_update(&mut self, msg: MouseMsg) {
        match self.mouse.update(msg) {
            Then::Nothing => {}
            Then::Repaint => self.paint_mouse(),
            Then::Step => {
                if let Some(run) = &mut self.mouse.run {
                    run.step(&mut self.mouse.history);
                    (run.before, run.since) = (None, None);
                }
                self.paint_mouse();
            }
            Then::Back => {
                if let (Some(run), Some(before)) = (&mut self.mouse.run, self.mouse.history.pop_back()) {
                    let unseen: Vec<_> = (before.learned().iter())
                        .filter_map(|&(room, side)| run.rooms.between(room, side))
                        .collect();
                    let left = run.back(before);
                    (run.before, run.since) = (None, None);
                    if let Some(session) = &mut self.session {
                        let nodes = |cells: Vec<(usize, usize)>| -> Vec<Node> {
                            let nodes = cells.into_iter().filter_map(|(row, col)| session.canvas.node(row, col));
                            nodes.collect()
                        };
                        let (left, unseen) = (nodes(left), nodes(unseen));
                        session.canvas.unpass(&left);
                        session.canvas.unsee(Some(&unseen));
                    }
                }
                self.paint_mouse();
            }
            Then::Reset => self.reset_mouse(),
            Then::Restart => {
                self.reset_mouse();
                self.mouse.state = State::Running;
            }
        }
    }

    /// Why there is no mouse on the maze shown, if there cannot be one.
    pub(super) fn mouse_refusal(&self) -> Option<&'static str> {
        match &self.session {
            Some(_) if self.build_watched() => Some(text::play_needs_still()),
            Some(session) if !session.draft() && self.fits_micromouse() => None,
            _ => Some(text::mouse_needs_rooms()),
        }
    }

    /// Whether the canvas is blank: on Mouse, until there is a maze there the mouse can run. The maze of the other
    /// tabs is kept, and shows again there.
    pub(super) fn mouse_waits(&self) -> bool {
        self.tab == Tab::Mouse
            && self.mouse_refusal().is_some()
            && !self.session.as_ref().is_some_and(Session::is_running)
    }

    /// The maze on the canvas, if one is drawn there.
    pub(super) fn on_canvas(&self) -> Option<&Session> {
        self.session.as_ref().filter(|_| !self.mouse_waits())
    }

    /// Whether the mouse counts as a run going, for the recorder.
    pub(super) fn mouse_started(&self) -> bool {
        self.tab == Tab::Mouse && self.mouse.started()
    }

    /// The cell the mouse is on.
    pub(super) fn mouse_node(&self) -> Option<Node> {
        let run = self.mouse.run.as_ref()?;
        let (row, col) = run.rooms.cell(run.mouse.at());
        self.session.as_ref()?.canvas.node(row, col)
    }

    /// The text to show instead of the maze: on Mouse, once asked for.
    pub(super) fn mouse_text(&self) -> Option<Arc<Pieces>> {
        let shown = self.tab == Tab::Mouse && self.mouse.text;
        self.mouse.run.as_ref().filter(|_| shown)?.pieces.clone()
    }

    /// Only while paused, as Step.
    pub(super) fn can_step_mouse_back(&self) -> bool {
        self.mouse.paused && self.mouse_started() && !self.mouse.history.is_empty()
    }

    /// Forgets the mouse and all that goes with it, for a new maze; the settings stay.
    pub(super) fn forget_mouse(&mut self) {
        let mouse = &mut self.mouse;
        mouse.run = None;
        mouse.history.clear();
        mouse.state = State::Ready;
        mouse.paused = false;
        mouse.shown = false;
        mouse.painted.clear();
    }

    /// A new mouse on the start, if it can run the maze shown.
    fn reset_mouse(&mut self) {
        let runs = self.mouse_refusal().is_none();
        self.mouse.history.clear();
        self.mouse.state = State::Ready;
        self.mouse.paused = false;
        self.mouse.run = self
            .session
            .as_ref()
            .filter(|_| runs)
            .and_then(|session| Run::new(session.canvas.maze(), self.mouse.explorer));
        if let Some(session) = &mut self.session {
            session.canvas.unsee(None);
        }
        self.paint_mouse();
    }

    /// Takes the mouse's marks off when another tab is entered.
    pub(super) fn leave_mouse_tab(&mut self) {
        if self.tab != Tab::Mouse
            && std::mem::take(&mut self.mouse.shown)
            && let Some(session) = &mut self.session
        {
            session.stop();
        }
    }

    /// On entering Mouse: a mouse ready on the maze, where it was if the maze is the same.
    pub(super) fn enter_mouse_tab(&mut self) {
        if self.tab != Tab::Mouse {
            return;
        }
        self.list_maps_once();
        let Some(session) = &mut self.session else { return };
        session.stop();
        self.mouse.shown = false;
        let maze = session.canvas.maze();
        if self.mouse.run.as_ref().is_some_and(|run| run.cells == maze.data) {
            self.paint_mouse();
        } else {
            self.reset_mouse();
        }
    }

    /// Moves the mouse by the time gone; it waits away from the tab and starts again on a changed maze.
    pub(super) fn tick_mouse(&mut self, ctx: &egui::Context, now: f64) {
        if self.tab != Tab::Mouse {
            if let Some(run) = &mut self.mouse.run {
                (run.since, run.before) = (None, None);
            }
            return;
        }
        // A run started from a menu here goes on; the mouse waits for it.
        let Some(session) = self.session.as_ref().filter(|session| !session.is_running()) else {
            return;
        };
        let changed = match &self.mouse.run {
            Some(run) => run.cells != session.canvas.maze().data,
            None => self.mouse_refusal().is_none(),
        };
        // Something else redrew the maze, as a new theme or an export does: the mouse comes back.
        let wiped = self
            .mouse_node()
            .is_some_and(|node| session.canvas.mark_of(node) != Some(Mark::Mouse));
        if changed {
            self.reset_mouse();
        } else if wiped {
            self.mouse.shown = false;
            self.paint_mouse();
        }
        let going = self.mouse.started() && !self.mouse.paused;
        let speed = f64::from(self.mouse.speed).max(f64::MIN_POSITIVE);
        let Some(run) = &mut self.mouse.run else { return };
        if !going {
            (run.since, run.before) = (None, None);
            return;
        }
        let since = *run.since.get_or_insert(now);
        let owed = ((now - since) * speed).floor();
        // After a long frame, or on a maze too large to keep up, it goes on from now rather than racing to catch up.
        let (began, mut taken) = (Instant::now(), 0.0);
        while taken < owed.min(MAX_CATCH_UP) && began.elapsed() < FRAME_BUDGET && run.step(&mut self.mouse.history) {
            taken += 1.0;
        }
        run.since = Some(if owed > taken { now } else { since + taken / speed });
        if taken > 0.0 {
            self.paint_mouse();
        }
        ctx.request_repaint();
    }

    /// The mouse as drawn now: turning, or gliding over the two cells to the next room, by how far the next step is
    /// owed.
    pub(super) fn mouse_glide(&self, now: f64) -> Option<Glide> {
        let run = self.mouse.run.as_ref().filter(|_| self.tab == Tab::Mouse)?;
        let canvas = &self.session.as_ref()?.canvas;
        let node = |(row, col): (usize, usize)| canvas.node(row, col);
        let speed = f64::from(self.mouse.speed).max(f64::MIN_POSITIVE);
        let along = run.since.map_or(1.0, |since| ((now - since) * speed).clamp(0.0, 1.0)) as f32;
        let (room, heading) = (run.mouse.at(), run.mouse.heading());
        let (was, faced) = run.before.unwrap_or((room, heading));
        let look = Some(facing(faced, heading, along));
        let here = node(run.rooms.cell(room))?;
        // Past the opening between the two rooms halfway through the step.
        let halfway = (0..4)
            .find(|&side| was != room && run.rooms.next(was, side) == Some(room))
            .and_then(|side| node(run.rooms.between(was, side)?));
        let (body, before, along) = match halfway {
            None => (here, None, 1.0),
            Some(halfway) if along < 0.5 => (halfway, node(run.rooms.cell(was)), along * 2.0),
            Some(halfway) => (here, Some(halfway), along * 2.0 - 1.0),
        };
        Some(Glide {
            body: vec![body],
            before: before.into_iter().collect(),
            along,
            look,
        })
    }

    /// Shows what the mouse knows, where it has been, its best route and itself.
    fn paint_mouse(&mut self) {
        let (Some(run), Some(session)) = (&mut self.mouse.run, &mut self.session) else {
            return;
        };
        if !self.mouse.shown {
            session.stop();
            // Its own start and goal show, not those picked on Solve.
            session.canvas.reset_colors();
            self.mouse.shown = true;
            self.mouse.painted.clear();
        }
        let marks = run.marks(self.mouse.only_known, self.mouse.best);
        let cols = session.canvas.maze().cols();
        self.mouse.painted.resize(marks.len(), None);
        // Only what changed, so the effects keep what they remember of its walk.
        let changed = || {
            marks
                .iter()
                .zip(&self.mouse.painted)
                .enumerate()
                .filter(|(_, (new, old))| new != old)
        };
        let node = |index: usize| session.canvas.node(index / cols, index % cols);
        let gone: Vec<Node> = changed()
            .filter(|(_, (new, _))| new.is_none())
            .filter_map(|(index, _)| node(index))
            .collect();
        let put: Vec<(Node, Mark)> = changed()
            .filter_map(|(index, (new, _))| Some((node(index)?, (*new)?)))
            .collect();
        let passed: Vec<Node> = run
            .passed
            .drain(..)
            .filter_map(|(row, col)| session.canvas.node(row, col))
            .collect();
        let learned: Vec<SeenSide> = std::mem::take(&mut run.learned)
            .into_iter()
            .filter_map(|(room, side)| {
                let node = |(row, col): (usize, usize)| session.canvas.node(row, col);
                Some(SeenSide {
                    cell: node(run.rooms.between(room, side)?)?,
                    from: node(run.rooms.cell(room))?,
                    wall: run.mouse.known(room, side)?,
                })
            })
            .collect();
        session.canvas.see(learned);
        session.canvas.unmark(&gone);
        session.canvas.apply(&put);
        session.canvas.pass(&passed);
        self.mouse.painted = marks;
    }

    /// Makes a maze by the contest's rules and shows it here.
    pub(super) fn show_contest_maze(&mut self, size: usize, seed: u32) {
        let Some(maze) = contest_maze(size, seed) else { return };
        let name = format!("contest_{size}x{size}_{seed}.{}", micromouse::EXTENSION);
        let name = Path::new(&self.library.folder).join(name).display().to_string();
        self.show_session(Session::made(maze, &self.style.scheme), name);
    }

    /// The Mouse tab's settings, maps and numbers.
    pub(super) fn mouse_tab(&mut self, ui: &mut egui::Ui) {
        ui.label(text::mouse_how());
        ui.add_space(6.0);
        self.mouse_maze_ui(ui);
        let mut msgs = vec![];
        if let Some(run) = &self.mouse.run {
            ui.add_space(6.0);
            msgs.extend(explorer_picker(ui, self.mouse.explorer).map(MouseMsg::Explorer));
            ui.add_space(6.0);
            run_view(ui, run, self.mouse.state);
            ui.add_space(6.0);
            let locked = self.view_locked().then(text::locked_recording);
            let names = [text::mouse_as_maze(), text::mouse_as_text()];
            let chosen = usize::from(self.mouse.text);
            if let Some(index) =
                look::segmented_or(ui, &self.style.scheme, &names, chosen, &[locked; 2], look::SEGMENT_WIDTH)
            {
                msgs.push(MouseMsg::Text(index == 1));
            }
            ui.add_space(6.0);
            let (mut only_known, mut best) = (self.mouse.only_known, self.mouse.best);
            if ui
                .checkbox(&mut only_known, text::mouse_only_known())
                .on_hover_text(text::mouse_only_known_hint())
                .changed()
            {
                msgs.push(MouseMsg::OnlyKnown(only_known));
            }
            if ui
                .checkbox(&mut best, text::mouse_best())
                .on_hover_text(text::mouse_best_hint())
                .changed()
            {
                msgs.push(MouseMsg::Best(best));
            }
            ui.add_space(6.0);
            rules_view(ui, &run.rules);
        }
        for msg in msgs {
            self.mouse_update(msg);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            ui.add_space(6.0);
            self.maps_ui(ui);
        }
    }

    /// The maze's size, or why the mouse cannot run it, and the ways to another.
    fn mouse_maze_ui(&mut self, ui: &mut egui::Ui) {
        match (&self.mouse.run, self.mouse_refusal()) {
            (Some(run), None) => {
                ui.strong(text::mouse_rooms(run.rooms.height, run.rooms.width));
            }
            (_, refusal) => {
                ui.colored_label(ui.visuals().warn_fg_color, refusal.unwrap_or(text::mouse_needs_rooms()));
            }
        }
        ui.horizontal_wrapped(|ui| {
            let name = |size: usize| text::number(&format!("{size} × {size}"));
            egui::ComboBox::from_id_salt("contest size")
                .width(80.0)
                .selected_text(name(self.mouse.size))
                .show_ui(ui, |ui| {
                    for size in CONTEST_SIZES {
                        if ui.selectable_label(self.mouse.size == size, name(size)).clicked() {
                            self.mouse_update(MouseMsg::Size(size));
                        }
                    }
                });
            if ui
                .button(text::mouse_new_maze())
                .on_hover_text(text::mouse_new_maze_hint())
                .clicked()
            {
                let seed = Random::fresh_seed();
                self.request_unless_replaceable(ui.ctx(), Discard::Contest { size: self.mouse.size, seed });
            }
            #[cfg(not(target_arch = "wasm32"))]
            if ui.button(text::mouse_open_map()).clicked() {
                self.open_map_dialog(ui.ctx());
            }
        });
    }

    /// Start and Stop, in the actions row.
    pub(super) fn mouse_actions(&mut self, ui: &mut egui::Ui, height: f32) {
        let started = self.mouse.started();
        let can_start = self.mouse.run.is_some() && !started;
        let mut msg = None;
        ui.horizontal(|ui| {
            let [first, second] = look::button_row(ui, [text::snake_start(), text::snake_stop()], height);
            if look::button(ui, &self.style.scheme, text::snake_start(), true, can_start, first)
                .on_hover_text(text::mouse_start_hint())
                .clicked()
            {
                msg = Some(MouseMsg::Start);
            }
            if look::button(ui, &self.style.scheme, text::snake_stop(), false, started, second)
                .on_hover_text(text::mouse_stop_hint())
                .clicked()
            {
                msg = Some(MouseMsg::Stop);
            }
        });
        if let Some(msg) = msg {
            self.mouse_update(msg);
        }
    }
}

/// The maps of a folder: a browser has none, so there they are dropped on the page.
impl App {
    /// Lists the maps the first time the tab opens: of the folder last listed, else the contest mazes kept with the
    /// source, else the library's folder.
    fn list_maps_once(&mut self) {
        if std::mem::replace(&mut self.mouse.maps.listed, true) {
            return;
        }
        let last = self.settings.map_folder.clone().filter(|last| Path::new(last).is_dir());
        self.mouse.maps.folder = last.unwrap_or_else(|| super::files::map_folder(&self.library.folder));
        self.list_maps();
    }

    fn list_maps(&mut self) {
        let maps = &mut self.mouse.maps;
        match super::files::map_files(Path::new(&maps.folder)) {
            Ok(files) => maps.files = files,
            Err(error) => {
                maps.files.clear();
                self.prompts.error = Some(error.to_string());
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn open_map_dialog(&mut self, ctx: &egui::Context) {
        let dialog = rfd::FileDialog::new()
            .add_filter(text::filter_micromouse(), &[micromouse::EXTENSION])
            .set_directory(&self.mouse.maps.folder);
        if let Some(path) = dialog.pick_file() {
            self.request(ctx, Discard::Load(path));
        }
    }

    /// Asks which folder's maps to list; the list stays when none is picked.
    #[cfg(not(target_arch = "wasm32"))]
    fn pick_map_folder(&mut self) {
        let dialog = rfd::FileDialog::new().set_directory(&self.mouse.maps.folder);
        if let Some(folder) = dialog.pick_folder() {
            self.list_maps_of(&folder);
        }
    }

    /// Lists the maps of `folder`, from now on too.
    #[cfg(not(target_arch = "wasm32"))]
    fn list_maps_of(&mut self, folder: &Path) {
        self.prompts.error = None;
        self.mouse.maps.folder = folder.display().to_string();
        self.settings.map_folder = Some(self.mouse.maps.folder.clone());
        self.list_maps();
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn maps_ui(&mut self, ui: &mut egui::Ui) {
        ui.strong(text::mouse_maps());
        ui.horizontal(|ui| {
            ui.label(text::folder());
            let folder = &self.mouse.maps.folder;
            let button = egui::Button::new(folder_name(folder)).truncate();
            if ui
                .add(button)
                .on_hover_text(format!("{}\n{folder}", text::mouse_folder_hint()))
                .clicked()
            {
                self.pick_map_folder();
            }
        });
        let maps = &mut self.mouse.maps;
        ui.add(egui::TextEdit::singleline(&mut maps.filter).hint_text(text::mouse_filter()));
        let shown = matching(maps);
        if shown.is_empty() {
            ui.weak(text::mouse_no_maps());
        }
        let current = self.session.as_ref().and_then(|session| session.path());
        let mut chosen = None;
        let row = ui.text_style_height(&egui::TextStyle::Button) + 2.0 * ui.spacing().button_padding.y;
        egui::ScrollArea::vertical()
            .id_salt("maps")
            .max_height(MAPS_HEIGHT)
            .auto_shrink([false, true])
            .show_rows(ui, row, shown.len(), |ui, rows| {
                for (name, path) in &shown[rows] {
                    let label = egui::Button::selectable(current == Some(*path), name).truncate();
                    if ui.add(label).clicked() {
                        chosen = Some(path.to_path_buf());
                    }
                }
            });
        if let Some(path) = chosen {
            self.request(ui.ctx(), Discard::Load(path));
        }
    }
}

/// A folder's own name, or the whole path of one without, as `.` or a disk's root.
#[cfg(not(target_arch = "wasm32"))]
fn folder_name(folder: &str) -> String {
    let name = Path::new(folder).file_name();
    name.map_or_else(|| folder.to_owned(), |name| name.to_string_lossy().into_owned())
}

/// The maps whose name within the folder holds the filter, whatever the case.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn matching(maps: &Maps) -> Vec<(String, &Path)> {
    let filter = maps.filter.trim().to_lowercase();
    (maps.files.iter())
        .map(|path| {
            let within = path.strip_prefix(&maps.folder).unwrap_or(path).with_extension("");
            (within.display().to_string(), path.as_path())
        })
        .filter(|(name, _)| name.to_lowercase().contains(&filter))
        .collect()
}

/// Which way the mouse looks on its way from one heading to the next, the short way round.
fn facing(from: usize, to: usize, along: f32) -> egui::Vec2 {
    let quarters = match (to + 4 - from) % 4 {
        3 => -1.0,
        turned => turned as f32,
    };
    // Heading 0 is up, and a quarter turn clockwise is right.
    egui::Vec2::angled((from as f32 - 1.0 + quarters * along) * std::f32::consts::FRAC_PI_2)
}

/// What a way of exploring is called, and what it does: as the solver it goes like, if there is one.
fn explorer_texts(explorer: Explorer) -> (String, &'static str) {
    match explorer.solver() {
        Some(kind) => (kind.title(), kind.row().about),
        None => (text::mouse_auto().to_owned(), text::mouse_auto_hint()),
    }
}

/// The ways of exploring; the one picked comes back.
fn explorer_picker(ui: &mut egui::Ui, explorer: Explorer) -> Option<Explorer> {
    let mut picked = None;
    // Above the list, as beside the longest name it would wrap.
    let label = ui.label(text::mouse_explore());
    let list = egui::ComboBox::from_id_salt("explore with")
        .selected_text(explorer_texts(explorer).0)
        .show_ui(ui, |ui| {
            for choice in Explorer::ALL {
                let (name, about) = explorer_texts(choice);
                let label = ui.selectable_label(choice == explorer, name);
                if label.on_hover_text(about).clicked() {
                    picked = Some(choice);
                }
            }
        });
    list.response.labelled_by(label.id);
    picked
}

/// What the mouse is doing, how much it has seen and what each part of the run took.
fn run_view(ui: &mut egui::Ui, run: &Run, state: State) {
    let mouse = &run.mouse;
    let tired;
    ui.strong(match (state, mouse.part()) {
        (State::Ready, _) => text::mouse_ready(),
        (State::Stopped, _) => text::mouse_stopped(),
        (_, Part::Exploring) => text::mouse_exploring(),
        (_, Part::Returning) => text::mouse_returning(),
        (_, Part::Fast) => text::mouse_fast(),
        (_, Part::Done) => text::mouse_done(),
        (_, Part::NoWay) => text::mouse_no_way(),
        (_, Part::Circling) => text::mouse_circling(),
        (_, Part::Tired) => {
            tired = text::mouse_tired(mouse.tallies()[0].moves);
            &tired
        }
    });
    let seen = (0..run.rooms.len()).filter(|&room| mouse.visited(room)).count();
    ui.label(text::mouse_seen(seen, run.rooms.len()));
    egui::Grid::new("mouse runs").num_columns(3).show(ui, |ui| {
        ui.label("");
        ui.label(text::play_moves());
        ui.label(text::mouse_turns());
        ui.end_row();
        let names = [text::mouse_exploring(), text::mouse_returning(), text::mouse_fast()];
        for (name, Tally { moves, turns }) in names.into_iter().zip(mouse.tallies()) {
            ui.label(name);
            ui.label(text::number(&moves.to_string()));
            ui.label(text::number(&turns.to_string()));
            ui.end_row();
        }
        // Not before the end, as it would tell what the mouse has yet to find.
        if let (Part::Done, Some(shortest)) = (mouse.part(), run.shortest) {
            ui.label(text::play_shortest());
            ui.label(text::number(&shortest.to_string()));
            ui.end_row();
        }
    });
}

/// The contest's rules, folded away under how many of them the maze keeps.
fn rules_view(ui: &mut egui::Ui, rules: &[(Rule, bool)]) {
    let kept = rules.iter().filter(|(_, kept)| *kept).count();
    let id = ui.make_persistent_id("contest rules");
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false);
    let title = egui::RichText::new(text::mouse_rules(kept, rules.len()));
    let header = ui.horizontal(|ui| {
        state.show_toggle_button(ui, egui::collapsing_header::paint_default_icon);
        ui.add(egui::Label::new(title).truncate().sense(egui::Sense::click()))
    });
    if header.inner.clicked() {
        state.toggle(ui);
    }
    state.show_body_unindented(ui, |ui| {
        for &(rule, mut kept) in rules {
            let name = match rule {
                Rule::AllReached => text::rule_all_reached(),
                Rule::StartWalled => text::rule_start_walled(),
                Rule::OneWayIn => text::rule_one_way_in(),
                Rule::HollowGoal => text::rule_hollow_goal(),
                Rule::WallAtCorners => text::rule_wall_at_corners(),
                Rule::NotByWall => text::rule_not_by_wall(),
            };
            ui.add_enabled(false, egui::Checkbox::new(&mut kept, name));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::{Launch, Options, settings};
    use super::*;
    use crate::maze::{BLOCK, OPEN};

    /// An app on Mouse with a contest maze.
    fn ready() -> App {
        let options = Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        };
        let mut app = App::new(options, settings::Settings::default());
        app.new_grid();
        app.tab = Tab::Mouse;
        app.enter_tab();
        app.show_contest_maze(16, 4);
        app
    }

    fn marked(app: &App, mark: Mark) -> usize {
        let marks = app.session().canvas.marks();
        marks.iter().filter(|m| **m == Some(mark)).count()
    }

    fn part(app: &App) -> Part {
        app.mouse.run.as_ref().unwrap().mouse.part()
    }

    #[test]
    fn a_made_contest_maze_is_run_to_the_goal() {
        let ctx = egui::Context::default();
        let mut app = ready();
        assert_eq!(app.tab, Tab::Mouse, "the new maze stays on Mouse");
        assert_eq!(
            app.library.save_as,
            Path::new(&app.library.folder).join("contest_16x16_4.txt").display().to_string()
        );
        assert!(app.session().unsaved() && app.session().path().is_none());
        assert_eq!((marked(&app, Mark::Mouse), marked(&app, Mark::Destination)), (1, 4));
        assert!(marked(&app, Mark::Unseen) > 400, "it knows its own room only");
        let cells = app.session().canvas.maze().data.clone();
        app.tick_mouse(&ctx, 0.0);
        app.tick_mouse(&ctx, 5.0);
        assert_eq!(app.mouse.run.as_ref().unwrap().mouse.tallies()[0], Tally::default(), "it waits for Start");

        app.mouse_update(MouseMsg::Start);
        assert!(app.walker_started() && !app.frozen());
        let mut now = 5.0;
        let mut parts = vec![];
        while app.mouse_started() {
            now += 0.5;
            app.tick_mouse(&ctx, now);
            if parts.last() != Some(&part(&app)) {
                parts.push(part(&app));
            }
            assert!(now < 1000.0, "it never ends");
        }
        assert_eq!(parts.last(), Some(&Part::Done));
        assert!(parts.starts_with(&[Part::Exploring]), "{parts:?}");
        assert_eq!(app.session().canvas.maze().data, cells, "the maze is left alone");
        assert!(marked(&app, Mark::Path) > 0 && marked(&app, Mark::Traversed) > 0);

        // Again from the start, knowing nothing.
        app.mouse_update(MouseMsg::Start);
        assert!(app.mouse_started() && part(&app) == Part::Exploring);
        app.mouse_update(MouseMsg::Stop);
        assert!(!app.mouse_started());
        assert_eq!(app.mouse.state, State::Stopped);
    }

    #[test]
    fn another_way_of_exploring_starts_a_new_mouse() {
        let ctx = egui::Context::default();
        let mut app = ready();
        let end = |app: &mut App| {
            app.mouse_update(MouseMsg::Start);
            let mut now = 0.0;
            while app.mouse_started() {
                app.tick_mouse(&ctx, now);
                now += 0.5;
                assert!(now < 3000.0, "it never ends");
            }
            part(app)
        };
        app.mouse_update(MouseMsg::Start);
        app.walk(Walk::Pause);
        app.walk(Walk::Step);
        assert_eq!(app.mouse.explorer, Explorer::Auto);
        app.mouse_update(MouseMsg::Explorer(Explorer::Auto));
        assert!(app.mouse_started(), "the same again changes nothing");
        for (explorer, last) in [
            (Explorer::FloodFill, Part::Done),
            (Explorer::Tremaux, Part::Done),
            (Explorer::RightHand, Part::Circling),
            (Explorer::LeftHand, Part::Circling),
            (Explorer::Random, Part::Done),
        ] {
            app.mouse_update(MouseMsg::Explorer(explorer));
            assert!(!app.mouse_started() && app.mouse.state == State::Ready, "it waits for Start");
            assert_eq!(app.mouse.run.as_ref().unwrap().mouse.tallies(), [Tally::default(); 3]);
            assert_eq!(end(&mut app), last, "{explorer:?}");
        }
        app.show_contest_maze(16, 5);
        assert_eq!(app.mouse.explorer, Explorer::Random, "a new maze keeps the way picked");
        assert_eq!(app.mouse.state, State::Ready);
    }

    /// Runs the mouse for `seconds` at 60 frames a second, with every effect it can have; `now` goes on.
    fn play(app: &mut App, now: &mut f64, seconds: f64) {
        let ctx = egui::Context::default();
        for _ in 0..(seconds * 60.0) as usize {
            *now += 1.0 / 60.0;
            app.session_mut().canvas.set_clocks(*now as f32, *now as f32);
            app.tick_mouse(&ctx, *now);
        }
    }

    #[test]
    fn it_leaves_a_whole_trail_and_ripples_from_where_it_is_at_any_speed() {
        for speed in [5.0, 20.0, 200.0, 2000.0] {
            let mut app = ready();
            app.mouse.speed = speed;
            app.mouse_update(MouseMsg::Start);
            let mut now = 0.0;
            play(&mut app, &mut now, 1.5);
            let canvas = &app.session().canvas;
            assert!(!canvas.pulse_centres().is_empty(), "it ripples at {speed}");
            let run = app.mouse.run.as_ref().unwrap();
            let node = |(row, col)| canvas.node(row, col).unwrap();
            let centres: Vec<_> = (0..run.rooms.len())
                .map(|room| canvas.centre_of(node(run.rooms.cell(room))))
                .collect();
            assert!(canvas.pulse_centres().iter().all(|at| centres.contains(at)), "from the rooms it comes to");
            // Every room it was in, but the start it never came to, and every opening it went through.
            for room in (0..run.rooms.len()).filter(|&room| run.mouse.visited(room) && room != run.rooms.start) {
                assert!(canvas.reached_at(node(run.rooms.cell(room))).is_some(), "room {room} at {speed}");
                let through = (0..4).filter(|&side| run.mouse.known(room, side) == Some(false));
                let trails = through.filter_map(|side| run.rooms.between(room, side));
                assert!(
                    trails.into_iter().any(|cell| canvas.reached_at(node(cell)).is_some()),
                    "into {room} at {speed}"
                );
            }
        }
    }

    #[test]
    fn a_step_back_takes_its_trail_along() {
        let mut app = ready();
        app.mouse_update(MouseMsg::Start);
        play(&mut app, &mut 0.0, 1.0);
        app.walk(Walk::Pause);
        // On to a step that is a move.
        let at = |app: &App| app.mouse.run.as_ref().unwrap().mouse.at();
        let was = at(&app);
        while at(&app) == was {
            app.walk(Walk::Step);
        }
        let run = app.mouse.run.as_ref().unwrap();
        let canvas = &app.session().canvas;
        let left: Vec<Node> = run
            .cells_to(was)
            .into_iter()
            .filter_map(|(row, col)| canvas.node(row, col))
            .collect();
        assert_eq!(left.len(), 2, "the opening and the room");
        assert!(left.iter().all(|&cell| canvas.reached_at(cell).is_some()));
        app.walk(Walk::Back);
        assert_eq!(at(&app), was);
        assert_eq!(app.session().canvas.reached_at(left[0]), None);
    }

    #[test]
    fn each_side_it_comes_to_know_is_told_once_at_any_speed() {
        for speed in [20.0, 200.0, 2000.0] {
            let mut app = ready();
            app.mouse.speed = speed;
            let from_the_start = {
                let run = app.mouse.run.as_ref().unwrap();
                run.mouse.clone()
            };
            assert!(app.session().canvas.sides_seen().is_empty(), "what it knows as it is put down is not news");
            app.mouse_update(MouseMsg::Start);
            let mut now = 0.0;
            while app.mouse_started() {
                play(&mut app, &mut now, 1.0);
                assert!(now < 3000.0, "it never ends");
            }
            let (run, canvas) = (app.mouse.run.as_ref().unwrap(), &app.session().canvas);
            let sides = canvas.sides_seen();
            let news = (0..run.rooms.len())
                .flat_map(|room| [(room, 1), (room, 2)])
                .filter(|&(room, side)| run.rooms.next(room, side).is_some())
                .filter(|&(room, side)| from_the_start.known(room, side).is_none())
                .filter_map(|(room, side)| Some((run.rooms.between(room, side)?, run.mouse.known(room, side)?)));
            let mut news: Vec<_> = news.map(|((row, col), wall)| (row, col, wall)).collect();
            let mut told: Vec<_> = sides.iter().map(|side| (side.cell.row, side.cell.col, side.wall)).collect();
            news.sort_unstable();
            told.sort_unstable();
            assert_eq!(told, news, "at {speed}");
            for side in &sides {
                let away = side.cell.row.abs_diff(side.from.row) + side.cell.col.abs_diff(side.from.col);
                assert_eq!(away, 1, "{side:?} is of the room it is seen from");
            }
        }
    }

    #[test]
    fn a_turn_keeps_the_sides_told_and_a_step_back_or_a_new_mouse_takes_them_back() {
        let mut app = ready();
        app.mouse_update(MouseMsg::Start);
        app.walk(Walk::Pause);
        let at = |app: &App| app.mouse.run.as_ref().unwrap().mouse.at();
        let told = |app: &App| app.session().canvas.sides_seen();
        let (mut turns, mut again) = (0, 0);
        for _ in 0..200 {
            let (was, before) = (at(&app), told(&app));
            app.walk(Walk::Step);
            let after = told(&app);
            assert_eq!(after[..before.len()], before, "what is told stays told");
            turns += usize::from(at(&app) == was && after == before);
            again += usize::from(at(&app) != was && after == before);
            app.walk(Walk::Back);
            assert_eq!(told(&app), before);
            app.walk(Walk::Step);
            assert_eq!(told(&app), after, "the same step tells the same");
        }
        assert!(turns > 0, "it turns on the spot");
        assert!(again > 0, "rooms it knows tell nothing");
        app.walk(Walk::Reset);
        assert!(told(&app).is_empty());
    }

    #[test]
    fn mazes_that_look_the_same_so_far_are_told_the_same() {
        let run = |cells: Option<Vec<Vec<i8>>>, steps: usize| {
            let mut app = ready();
            if let Some(cells) = cells {
                let mut maze = app.session().canvas.maze().clone();
                maze.data = cells;
                app.session_mut().canvas.set_maze(maze);
                app.forget_mouse();
                app.tick_mouse(&egui::Context::default(), 0.0);
            }
            app.mouse_update(MouseMsg::OnlyKnown(true));
            app.mouse_update(MouseMsg::Start);
            app.walk(Walk::Pause);
            (0..steps).for_each(|_| app.walk(Walk::Step));
            app
        };
        let first = run(None, 120);
        let (known, canvas) = (first.mouse.run.as_ref().unwrap(), &first.session().canvas);
        // Every side it has not seen, the other way about.
        let mut cells = canvas.maze().data.clone();
        for (room, side) in (0..known.rooms.len()).flat_map(|room| [(room, 1), (room, 2)]) {
            if let (None, Some((row, col))) = (known.mouse.known(room, side), known.rooms.between(room, side)) {
                cells[row][col] = if cells[row][col] == BLOCK { OPEN } else { BLOCK };
            }
        }
        assert_ne!(cells, canvas.maze().data);
        let second = run(Some(cells), 120);
        assert_eq!(second.session().canvas.sides_seen(), canvas.sides_seen());
        assert!(second.session().canvas.marks() == canvas.marks(), "nothing else tells them apart either");
    }

    #[test]
    fn it_steps_on_and_back_only_while_paused() {
        let mut app = ready();
        app.walk(Walk::Step);
        app.mouse_update(MouseMsg::Start);
        app.walk(Walk::Step);
        assert!(app.mouse.history.is_empty(), "a mouse on its way is not stepped");
        app.walk(Walk::Pause);
        assert!(app.frozen() && !app.can_step_walker_back());
        let marks = app.session().canvas.marks().to_vec();
        for _ in 0..40 {
            app.walk(Walk::Step);
        }
        assert_ne!(app.session().canvas.marks(), marks);
        for _ in 0..40 {
            assert!(app.can_step_walker_back());
            app.walk(Walk::Back);
        }
        assert_eq!(app.session().canvas.marks(), marks, "back where it was, knowing no more");
        app.walk(Walk::Back);
        app.walk(Walk::Pause);
        assert!(!app.frozen());
        app.walk(Walk::Reset);
        assert_eq!(app.mouse.state, State::Ready);
    }

    #[test]
    fn what_it_does_not_know_and_its_best_route_show_as_chosen() {
        let mut app = ready();
        app.mouse_update(MouseMsg::OnlyKnown(false));
        assert_eq!(marked(&app, Mark::Unseen), 0);
        app.mouse_update(MouseMsg::OnlyKnown(true));
        app.mouse_update(MouseMsg::Start);
        app.walk(Walk::Pause);
        while !matches!(part(&app), Part::Returning) {
            app.walk(Walk::Step);
        }
        assert!(marked(&app, Mark::Path) > 0);
        app.mouse_update(MouseMsg::Best(false));
        assert_eq!(marked(&app, Mark::Path), 0);
        // A new theme redraws the maze without marks; the mouse and all it knows come back.
        app.session_mut().canvas.reset_colors();
        app.tick_mouse(&egui::Context::default(), 1.0);
        assert_eq!(marked(&app, Mark::Mouse), 1);
        assert!(marked(&app, Mark::Unseen) > 0);
    }

    #[test]
    fn the_mouse_waits_away_from_its_tab_and_leaves_no_marks_there() {
        let ctx = egui::Context::default();
        let mut app = ready();
        app.mouse_update(MouseMsg::Start);
        app.tick_mouse(&ctx, 0.0);
        app.tick_mouse(&ctx, 1.0);
        let taken = app.mouse.history.len();
        assert!(taken > 10, "{taken}");
        for tab in [Tab::Solve, Tab::Snake] {
            app.tab = tab;
            app.enter_tab();
            app.tick_mouse(&ctx, 50.0);
            assert_eq!(marked(&app, Mark::Unseen), 0);
            assert!(!app.mouse_started());
        }
        app.tab = Tab::Mouse;
        app.enter_tab();
        app.tick_mouse(&ctx, 51.0);
        assert_eq!(app.mouse.history.len(), taken, "it goes on where it was");
        assert_eq!((marked(&app, Mark::Mouse), marked(&app, Mark::SnakeBody(255))), (1, 0));
        // A new maze forgets it.
        app.show_contest_maze(16, 5);
        assert!(app.mouse.history.is_empty() && !app.mouse_started());
    }

    #[test]
    fn a_maze_the_mouse_cannot_run_says_why_and_opens_on_solve() {
        let mut app = ready();
        let round = Maze::new(crate::maze::UnitShape::Hexagon, 5, 5, crate::maze::OPEN);
        app.show(PathBuf::from("round.maze"), round);
        assert_eq!(app.tab, Tab::Solve);
        app.tab = Tab::Mouse;
        app.enter_tab();
        assert!(app.mouse.run.is_none());
        assert_eq!(app.mouse_refusal(), Some(text::mouse_needs_rooms()));
        app.mouse_update(MouseMsg::Start);
        assert!(!app.mouse_started() && app.mouse_glide(0.0).is_none());
        // A map opened here stays here, with the mouse on its start.
        let map = contest_maze(16, 9).unwrap();
        app.show(PathBuf::from("contest.txt"), map);
        assert_eq!(app.tab, Tab::Mouse);
        assert_eq!(app.mouse_node().map(|node| (node.row, node.col)), Some((31, 1)));
        assert!(!app.session().unsaved());
    }

    #[test]
    fn it_glides_through_the_opening_and_turns_the_short_way() {
        let ctx = egui::Context::default();
        let mut app = ready();
        app.walk(Walk::Speed(1.0));
        app.mouse_update(MouseMsg::Start);
        app.tick_mouse(&ctx, 0.0);
        app.tick_mouse(&ctx, 1.0);
        // Up from the start: the wall between is passed halfway.
        let quarter = app.mouse_glide(1.25).unwrap();
        assert_eq!((quarter.before[0].row, quarter.body[0].row, quarter.along), (31, 30, 0.5));
        let later = app.mouse_glide(1.75).unwrap();
        assert_eq!((later.before[0].row, later.body[0].row, later.along), (30, 29, 0.5));
        let close = |to: egui::Vec2, (x, y): (f32, f32)| assert!((to - egui::vec2(x, y)).length() < 1e-3, "{to:?}");
        close(later.look.unwrap(), (0.0, -1.0));
        close(facing(0, 3, 0.0), (0.0, -1.0));
        close(facing(0, 3, 1.0), (-1.0, 0.0));
        let half = std::f32::consts::FRAC_1_SQRT_2;
        close(facing(0, 3, 0.5), (-half, -half));
        close(facing(3, 0, 0.5), (-half, -half));
        close(facing(1, 2, 1.0), (0.0, 1.0));
    }

    #[test]
    fn start_begins_a_recording_that_holds_the_mouse_and_goes_on_to_the_end_of_the_run() {
        use super::super::recorder::Phase;
        let ctx = egui::Context::default();
        let mut app = ready();
        app.recorder.on = true;
        app.record(&ctx);
        assert_eq!(app.recorder.phase(), Phase::Idle, "nothing before Start");
        app.mouse_update(MouseMsg::Start);
        app.record(&ctx);
        assert!(matches!(app.recorder.phase(), Phase::LeadIn(_)));
        assert!(app.mouse.paused, "the lead-in holds the mouse");
        // As if the lead-in were over.
        app.mouse.paused = false;
        let mut now = 0.0;
        while app.mouse_started() {
            assert!(app.recorder.is_recording());
            now += 5.0;
            app.tick_mouse(&ctx, now);
            assert!(now < 1000.0, "it never ends");
        }
        assert_eq!(part(&app), Part::Done);
        app.abort_recording();
    }

    #[test]
    fn a_picked_folder_is_listed_and_remembered() {
        let folder = std::env::temp_dir().join(format!("amazeing-pick-maps-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("a.txt"), "+---+").unwrap();
        let mut app = ready();
        app.list_maps_of(&folder);
        assert_eq!(app.mouse.maps.files, [folder.join("a.txt")]);
        assert_eq!(app.settings.map_folder, Some(folder.display().to_string()));
        std::fs::remove_dir_all(&folder).unwrap();
        app.list_maps_of(&folder);
        assert!(app.mouse.maps.files.is_empty() && app.prompts.error.is_some(), "a folder that went says so");
        assert_eq!((folder_name("contrib/mms"), folder_name(".")), ("mms".to_owned(), ".".to_owned()));
    }

    #[test]
    fn maps_are_filtered_by_name_and_folder() {
        let maps = Maps {
            folder: "maps".to_owned(),
            files: ["maps/classic/APEC-2010.txt", "maps/classic/japan.txt", "maps/apec.txt"]
                .map(PathBuf::from)
                .to_vec(),
            filter: " apec ".to_owned(),
            listed: true,
        };
        let names: Vec<String> = matching(&maps).into_iter().map(|(name, _)| name).collect();
        let classic = Path::new("classic").join("APEC-2010").display().to_string();
        assert_eq!(names, [classic, "apec".to_owned()]);
    }

    #[test]
    fn its_settings_fit_the_side_panel() {
        const CONTENT_WIDTH: f32 = super::super::SIDE_WIDTH - 16.0;
        let mut app = ready();
        app.mouse.maps.files = vec![PathBuf::from("a-rather-long-name-of-a-contest-and-its-year-2010-final.txt")];
        let mut width = 0.0;
        egui::__run_test_ui(|ui| {
            look::dress(ui.ctx(), &app.style.scheme, false);
            ui.set_style(ui.ctx().global_style());
            let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CONTENT_WIDTH, 2000.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                app.mouse_tab(ui);
                width = ui.min_rect().width();
            });
        });
        assert!(width <= CONTENT_WIDTH + 0.5, "{width} wide");
    }
}
