//! Play: walk the maze from the start to the goal by keys, clicks or taps, against the clock.

use super::reasons::DisabledReason;
use super::text;
use super::{App, Tab, changing, look};
use crate::engine::{Changing, HINT_COST, Mark, Move, Play};
use crate::maze::living::{Change, Living, LivingRefusal};
use crate::maze::{Maze, Node, OPEN, Random};
use eframe::egui;

/// A game in progress, or just won.
pub(super) struct Game {
    pub(super) play: Play,
    /// The maze as it was when play began; play ends if it changes.
    cells: Vec<Vec<i8>>,
    /// On the app's clock, in seconds.
    started: f64,
    now: f64,
    finished: Option<f64>,
    pub(super) fog: bool,
    /// The cell a hint pointed to, shown until the next step.
    hint: Option<Node>,
    /// The maze code the best results are kept under; none for a maze without one.
    code: Option<String>,
    /// Whether this win beat the kept best.
    record: bool,
    /// Why this maze cannot keep changing, if it cannot.
    refusal: Option<LivingRefusal>,
    /// Whether it changes now.
    keep_changing: bool,
    /// The changes, once asked for; kept when they stop, so that they can go on.
    changing: Option<Changing>,
    /// What the changes are drawn from.
    seed: u32,
    /// Steps left to the goal, once the maze has changed.
    left: Option<usize>,
}

/// Something the user does while playing, or to start: keys, clicks, swipes and buttons all come through
/// [`App::play_update`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum PlayMsg {
    /// A new game, or the same one again, at this time on the app's clock.
    Start(f64),
    Stop,
    Step(Move),
    /// A step to the cell at this row and column.
    StepAt(usize, usize),
    Hint,
    Fog,
    /// Lets the maze keep changing, or stops it.
    KeepChanging(bool),
    /// How many changes a second.
    Rate(f64),
}

/// What a message leaves for the window, once the game has taken it in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Then {
    Nothing,
    Repaint,
    /// The player moved: the floor shown follows them.
    Moved,
    /// The player reached the goal: the result may be kept.
    Won,
}

impl Game {
    pub(super) fn seconds(&self) -> f64 {
        self.finished.unwrap_or(self.now) - self.started
    }

    /// Takes a step, a hint or the fog in by the game's rules. No egui: tested on a maze alone.
    pub(super) fn update(&mut self, maze: &Maze, msg: PlayMsg) -> Then {
        let step = match msg {
            PlayMsg::Step(step) => step,
            PlayMsg::StepAt(row, col) => match maze.factory().at(row, col) {
                Some(node) => Move::To(maze.own(node)),
                None => return Then::Nothing,
            },
            PlayMsg::Hint => {
                return match self.play.hint(maze) {
                    Some(next) => {
                        self.hint = Some(next);
                        Then::Repaint
                    }
                    None => Then::Nothing,
                };
            }
            PlayMsg::Fog => {
                self.fog = !self.fog;
                return Then::Repaint;
            }
            PlayMsg::KeepChanging(on) => {
                self.keep_changing = on && self.refusal.is_none();
                if self.keep_changing && self.changing.is_none() {
                    self.changing = Changing::of(maze, self.play.halfway(maze), self.seed).ok();
                }
                return Then::Nothing;
            }
            PlayMsg::Start(_) | PlayMsg::Stop | PlayMsg::Rate(_) => return Then::Nothing,
        };
        if !self.play.play(maze, step) {
            return Then::Nothing;
        }
        self.hint = None;
        self.measure(maze);
        if self.play.won() {
            self.finished = Some(self.now);
            Then::Won
        } else {
            Then::Moved
        }
    }

    /// Whether the maze has changed since play began: no score or best counts then.
    fn changed(&self) -> bool {
        self.changing.as_ref().is_some_and(|changing| changing.changed)
    }

    /// Whether changes are still to come.
    fn is_changing(&self) -> bool {
        self.keep_changing && !self.play.won()
    }

    fn measure(&mut self, maze: &Maze) {
        if self.changed() {
            self.left = self.play.left(maze);
        }
    }

    /// Moves the clock on, and gives the changes due by then at `rate` a second.
    fn pass(&mut self, now: f64, rate: f64) -> Vec<Change> {
        let seconds = now - self.now;
        self.now = now;
        match &mut self.changing {
            Some(changing) if self.keep_changing && !self.play.won() => changing.pass(&self.play.kept(), seconds, rate),
            _ => vec![],
        }
    }
}

/// The best walk of one maze, kept between runs.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Best {
    pub(super) seconds: f32,
    pub(super) score: f32,
}

impl Best {
    /// Better than `other`: a higher score, then less time.
    fn beats(&self, other: &Best) -> bool {
        (self.score, -self.seconds) > (other.score, -other.seconds)
    }
}

/// The direction of the arrow and WASD keys held, as an angle (y down), if any.
fn direction(input: &egui::InputState) -> Option<f32> {
    use egui::Key::*;
    let pressed = |keys: [egui::Key; 2]| keys.iter().any(|&key| input.key_pressed(key));
    let down = |keys: [egui::Key; 2]| keys.iter().any(|&key| input.key_down(key));
    let ways = [
        ([ArrowRight, D], (1.0, 0.0)),
        ([ArrowDown, S], (0.0, 1.0)),
        ([ArrowLeft, A], (-1.0, 0.0)),
        ([ArrowUp, W], (0.0, -1.0)),
    ];
    if !ways.iter().any(|(keys, _)| pressed(*keys)) {
        return None;
    }
    // A key pressed with another held goes between them, for shapes with slanted neighbours.
    let (x, y) = ways
        .iter()
        .filter(|(keys, _)| down(*keys) || pressed(*keys))
        .fold((0.0f32, 0.0f32), |sum, (_, way)| (sum.0 + way.0, sum.1 + way.1));
    (x != 0.0 || y != 0.0).then(|| y.atan2(x))
}

impl App {
    /// Why play cannot start now, if it cannot.
    pub(super) fn play_refusal(&self) -> Option<&'static str> {
        let session = self.session.as_ref()?;
        if session.draft() {
            Some(text::play_needs_maze())
        } else if session.is_running() || self.build_watched() {
            Some(text::play_needs_still())
        } else if session.selection().endpoints().is_none() {
            Some(text::play_needs_ends())
        } else {
            None
        }
    }

    fn start_play(&mut self, now: f64) {
        if self.play_refusal().is_some() {
            return;
        }
        self.race = None;
        self.route_asked = false;
        let keep_changing = self.game.as_ref().is_some_and(|game| game.keep_changing);
        let code = self.maze_code().map(str::to_owned);
        let Some(session) = &mut self.session else { return };
        let Some((start, goal)) = session.selection().endpoints() else { return };
        session.canvas.take_back();
        match Play::new(session.canvas.maze(), start, goal) {
            Ok(play) => {
                session.stop();
                let mut game = Game {
                    play,
                    cells: session.canvas.maze().data.clone(),
                    started: now,
                    now,
                    finished: None,
                    fog: false,
                    hint: None,
                    code,
                    record: false,
                    refusal: Living::of(session.canvas.maze(), start).err(),
                    keep_changing: false,
                    changing: None,
                    seed: Random::fresh_seed(),
                    left: None,
                };
                game.update(session.canvas.maze(), PlayMsg::KeepChanging(keep_changing));
                self.game = Some(game);
                self.paint_play();
            }
            Err(error) => self.prompts.error = Some(error.to_string()),
        }
    }

    fn stop_play(&mut self) {
        if self.game.take().is_some()
            && let Some(session) = &mut self.session
        {
            session.canvas.take_back();
            session.stop();
        }
    }

    /// Ends play once the maze, its ends or the tab change under it; keeps the clock, and changes the maze shown.
    pub(super) fn tick_play(&mut self, now: f64) {
        let Some(game) = &mut self.game else { return };
        let same = self.tab == Tab::Solve
            && self.race.is_none()
            && self.session.as_ref().is_some_and(|session| {
                !session.is_running()
                    && session.canvas.is_lent() == game.changed()
                    && session.canvas.maze().data == game.cells
                    && session.selection().endpoints().map(|(_, goal)| goal) == Some(game.play.goal())
            });
        let Some(session) = self.session.as_mut().filter(|_| same) else {
            self.game = None;
            if let Some(session) = &mut self.session {
                session.canvas.take_back();
            }
            return;
        };
        let changes = game.pass(now, self.change_rate);
        if changes.is_empty() {
            return;
        }
        session.canvas.change_copy(&changes);
        let maze = session.canvas.shown_maze();
        game.measure(maze);
        // A hint asked for before stays good, at no cost.
        let hint = game.hint.and_then(|_| game.play.next_on_route(maze));
        if game.fog || hint != game.hint {
            game.hint = hint;
            self.paint_play();
        } else {
            // A passage the player took and that opens again shows the trail again, and the hint shows even if its cell
            // closed and opened in between.
            let opened = changes.iter().map(|change| change.opened);
            let trail = opened.filter(|&node| game.play.been_to(node) && maze[node] == OPEN);
            let marks: Vec<(Node, Mark)> = trail
                .map(|node| (node, Mark::Path))
                .chain(hint.map(|node| (node, Mark::BestPath)))
                .collect();
            session.canvas.apply(&marks);
        }
    }

    /// How long the window may wait before it draws a game again: none without one.
    pub(super) fn play_wait(&self) -> Option<std::time::Duration> {
        let game = self.game.as_ref().filter(|game| !game.play.won())?;
        // The clock shows whole seconds.
        let clock = std::time::Duration::from_millis(250);
        Some(if game.is_changing() { changing::wait(self.change_rate) } else { clock })
    }

    /// The keys of play; all others wait until play stops.
    pub(super) fn play_keys(&mut self, ui: &egui::Ui) {
        let pressed = |key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
        if pressed(egui::Key::Escape) {
            self.play_update(PlayMsg::Stop);
            return;
        }
        let mut msgs = vec![];
        if pressed(egui::Key::H) {
            msgs.push(PlayMsg::Hint);
        }
        if pressed(egui::Key::F) {
            msgs.push(PlayMsg::Fog);
        }
        if pressed(egui::Key::C)
            && let Some(game) = &self.game
        {
            msgs.push(PlayMsg::KeepChanging(!game.keep_changing));
        }
        if pressed(egui::Key::N) {
            msgs.push(PlayMsg::Start(ui.input(|i| i.time)));
        }
        if let Some(angle) = ui.input(direction) {
            msgs.push(PlayMsg::Step(Move::Toward(angle)));
        }
        if pressed(egui::Key::Enter) {
            msgs.push(PlayMsg::Step(Move::Climb));
        }
        for msg in msgs {
            self.play_update(msg);
        }
    }

    /// Does what the user asked while playing: the game's rules first, then what they leave for the window.
    pub(super) fn play_update(&mut self, msg: PlayMsg) {
        let then = match msg {
            PlayMsg::Start(now) => return self.start_play(now),
            PlayMsg::Stop => return self.stop_play(),
            PlayMsg::Rate(rate) => {
                self.change_rate = changing::within(rate);
                return;
            }
            _ => match (&mut self.game, &self.session) {
                (Some(game), Some(session)) => game.update(session.canvas.shown_maze(), msg),
                _ => return,
            },
        };
        if matches!(then, Then::Moved | Then::Won) {
            // One floor shown follows the player up and down the stairs.
            if let (Some(game), Some(session)) = (&self.game, &mut self.session)
                && session.canvas.floor().is_some()
            {
                let floor = session.canvas.maze().floor_of(game.play.position());
                session.canvas.show_floor(Some(floor));
            }
        }
        if then == Then::Won {
            self.keep_best();
        }
        if then != Then::Nothing {
            self.paint_play();
        }
    }

    /// Keeps a won game's result if it beats the best for its maze code.
    fn keep_best(&mut self) {
        let Some(game) = self.game.as_mut().filter(|game| !game.changed()) else {
            return;
        };
        let Some(code) = &game.code else { return };
        let result = Best {
            seconds: game.seconds() as f32,
            score: game.play.score() as f32,
        };
        let kept = self.settings.best.get(code);
        if kept.is_none_or(|kept| result.beats(kept)) {
            game.record = kept.is_some();
            self.settings.best.insert(code.clone(), result);
            // A browser never closes the app, so it keeps the result at once.
            #[cfg(target_arch = "wasm32")]
            if let Err(error) = super::settings::store(&self.current_settings()) {
                self.prompts.error = Some(error.to_string());
            }
        }
    }

    /// Shows the trail, the player, a hint and the fog on the canvas.
    fn paint_play(&mut self) {
        let (Some(game), Some(session)) = (&self.game, &mut self.session) else {
            return;
        };
        session.stop();
        let maze = session.canvas.shown_maze();
        let mut marks: Vec<(Node, Mark)> = vec![];
        if game.fog {
            let sight = game.play.in_sight(maze);
            marks.extend(
                (0..maze.rows())
                    .flat_map(|row| (0..maze.cols()).map(move |col| (row, col)))
                    .filter(|&(row, col)| !sight[row * maze.cols() + col])
                    .filter_map(|(row, col)| session.canvas.node(row, col))
                    .map(|node| (node, Mark::Block)),
            );
        }
        let trail = game.play.visited().filter(|&node| maze[node] == OPEN);
        marks.extend(trail.map(|node| (node, Mark::Path)));
        marks.extend(game.hint.map(|node| (node, Mark::BestPath)));
        marks.push((game.play.position(), Mark::Source));
        marks.push((game.play.goal(), Mark::Destination));
        session.canvas.apply(&marks);
    }

    /// The panel that stands in for the Solve form while playing.
    pub(super) fn play_panel(&mut self, ui: &mut egui::Ui) {
        let Some(game) = &self.game else { return };
        let play = &game.play;
        ui.label(if play.won() { text::play_reached() } else { text::play_how() });
        ui.add_space(6.0);
        egui::Grid::new("play stats").num_columns(2).show(ui, |ui| {
            let mut row = |name: &str, value: String| {
                ui.label(name);
                ui.label(text::number(&value));
                ui.end_row();
            };
            row(text::play_time(), super::status::clock(game.seconds() as f32));
            row(text::play_moves(), play.moves.to_string());
            match game.left.filter(|_| game.changed()) {
                Some(left) => row(text::play_left(), left.to_string()),
                None => row(text::play_shortest(), play.optimal.to_string()),
            }
            row(text::play_hints(), play.hints.to_string());
            if game.changed() {
                return;
            }
            if play.moves > 0 {
                row(text::play_score(), format!("{:.0}%", 100.0 * play.score()));
            }
            if let Some(best) = game.code.as_ref().and_then(|code| self.settings.best.get(code)) {
                row(text::play_best_label(), text::play_best(100.0 * best.score, &super::status::clock(best.seconds)));
            }
        });
        if game.changed() {
            ui.weak(text::play_changing_no_best());
        } else if game.record {
            ui.strong(text::play_new_best());
        } else if game.code.is_none() {
            ui.weak(text::play_best_needs_code());
        }
        ui.add_space(6.0);
        let mut msgs = vec![];
        let mut fog = game.fog;
        if ui
            .checkbox(&mut fog, text::play_fog())
            .on_hover_text(text::play_fog_hint())
            .changed()
        {
            msgs.push(PlayMsg::Fog);
        }
        let asked = changing::controls(ui, game.keep_changing, self.change_rate, game.refusal);
        msgs.extend(asked.on.map(PlayMsg::KeepChanging));
        msgs.extend(asked.rate.map(PlayMsg::Rate));
        ui.weak(text::play_keys(HINT_COST));
        for msg in msgs {
            self.play_update(msg);
        }
    }

    /// Hint, Again and Stop, in place of Solve, Watch and Play while playing.
    pub(super) fn play_actions(&mut self, ui: &mut egui::Ui, height: f32) {
        if self.game.is_none() {
            return;
        }
        for msg in actions_view(ui, &self.style.scheme, height) {
            self.play_update(msg);
        }
    }

    /// **Play**, beside Solve and Watch.
    pub(super) fn play_button(&mut self, ui: &mut egui::Ui, size: egui::Vec2) {
        let refusal = self.play_refusal();
        let enabled = self.session.is_some() && refusal.is_none();
        let button = look::button(ui, &self.style.scheme, text::play(), false, enabled, size)
            .on_hover_text(text::play_about())
            .on_disabled_reason(refusal.unwrap_or(text::play_needs_a_maze()));
        if button.clicked() {
            self.play_update(PlayMsg::Start(ui.input(|i| i.time)));
        }
    }
}

/// Hint, Again and Stop, drawn: only what was pressed comes back.
fn actions_view(ui: &mut egui::Ui, scheme: &crate::cli::ColorScheme, height: f32) -> Vec<PlayMsg> {
    let mut msgs = vec![];
    ui.horizontal(|ui| {
        let names = [text::play_hint(), text::play_again(), text::play_stop()];
        let [first, second, third] = look::button_row(ui, names, height);
        if look::button(ui, scheme, text::play_hint(), false, true, first)
            .on_hover_text(text::play_hint_hint())
            .clicked()
        {
            msgs.push(PlayMsg::Hint);
        }
        if look::button(ui, scheme, text::play_again(), false, true, second)
            .on_hover_text(text::play_again_hint())
            .clicked()
        {
            msgs.push(PlayMsg::Start(ui.input(|i| i.time)));
        }
        if look::button(ui, scheme, text::play_stop(), true, true, third)
            .on_hover_text(text::play_stop_hint())
            .clicked()
        {
            msgs.push(PlayMsg::Stop);
        }
    });
    msgs
}

#[cfg(test)]
mod tests {
    use super::super::{Launch, Options, settings};
    use super::*;
    use crate::maze::UnitShape;

    fn app() -> App {
        let options = Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        };
        App::new(options, settings::Settings::default())
    }

    /// A made square maze on Solve, ends picked far apart.
    fn ready() -> App {
        let mut app = app();
        (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 9, 9);
        (app.forms.create.seed, app.forms.create.keep_seed) = (4, true);
        app.new_grid();
        app.pick_end((0, 0), false);
        app.generate_maze(false);
        app.tab = Tab::Solve;
        app.enter_tab();
        app
    }

    #[test]
    fn the_game_takes_steps_hints_and_fog_by_its_rules_on_a_maze_alone() {
        let mut app = ready();
        app.play_update(PlayMsg::Start(0.0));
        let maze = app.session().canvas.maze().clone();
        let mut game = app.game.take().unwrap();
        let start = game.play.position();
        assert_eq!(game.update(&maze, PlayMsg::Fog), Then::Repaint);
        assert!(game.fog);
        assert_eq!(game.update(&maze, PlayMsg::StepAt(usize::MAX, 0)), Then::Nothing, "off the grid");
        assert_eq!(game.update(&maze, PlayMsg::Hint), Then::Repaint);
        let next = game.hint.unwrap();
        assert_eq!(game.play.hints, 1);
        assert_eq!(game.update(&maze, PlayMsg::StepAt(next.row, next.col)), Then::Moved);
        assert_eq!(game.hint, None, "a step clears the hint");
        assert_ne!(game.play.position(), start);
        while let Some(next) = game.play.next_on_route(&maze) {
            let then = game.update(&maze, PlayMsg::Step(Move::To(next)));
            assert_eq!(then == Then::Won, game.play.won());
        }
        assert!(game.finished.is_some());
        assert_eq!(game.update(&maze, PlayMsg::Hint), Then::Nothing, "no hint once won");
    }

    fn walk_by_hints(app: &mut App) {
        while app.game.as_ref().is_some_and(|game| !game.play.won()) {
            let next = app
                .game
                .as_ref()
                .unwrap()
                .play
                .clone()
                .hint(app.session().canvas.shown_maze())
                .unwrap();
            app.play_update(PlayMsg::StepAt(next.row, next.col));
        }
    }

    #[test]
    fn play_needs_a_made_maze_and_both_ends() {
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (7, 7);
        app.new_grid();
        assert_eq!(app.play_refusal(), Some("Make the maze first"));
        app.play_update(PlayMsg::Start(0.0));
        assert!(app.game.is_none());
        let app = ready();
        assert_eq!(app.play_refusal(), None);
    }

    #[test]
    fn walking_to_the_goal_wins_keeps_the_best_and_leaves_the_maze_alone() {
        let mut app = ready();
        let before = app.session().canvas.maze().data.clone();
        let ends = app.session().selection().endpoints();
        let unsaved = app.session().unsaved();
        let code = app.maze_code().unwrap().to_owned();
        app.play_update(PlayMsg::Start(10.0));
        assert!(app.game.is_some());
        app.tick_play(12.5);
        walk_by_hints(&mut app);
        let game = app.game.as_ref().unwrap();
        assert!(game.play.won());
        assert_eq!(game.seconds(), 2.5);
        assert_eq!(game.play.moves, game.play.optimal);
        let best = app.settings.best[&code];
        assert_eq!((best.seconds, best.score), (2.5, 1.0));
        assert!(app.current_settings().best.contains_key(&code), "kept between runs");

        let session = app.session();
        assert_eq!(session.canvas.maze().data, before);
        assert_eq!(session.selection().endpoints(), ends);
        assert_eq!(session.unsaved(), unsaved);

        // A slower walk is not kept.
        app.play_update(PlayMsg::Start(20.0));
        app.tick_play(30.0);
        walk_by_hints(&mut app);
        assert_eq!(app.settings.best[&code].seconds, 2.5);
        assert!(!app.game.as_ref().unwrap().record);
        app.play_update(PlayMsg::Stop);
        assert!(app.game.is_none());
        assert!(
            app.session
                .as_ref()
                .unwrap()
                .canvas
                .marks()
                .iter()
                .all(|mark| !matches!(mark, Some(Mark::Path)))
        );
    }

    #[test]
    fn hints_and_fog_mark_the_canvas() {
        let mut app = ready();
        app.play_update(PlayMsg::Start(0.0));
        app.play_update(PlayMsg::Hint);
        let marks = app.session().canvas.marks();
        assert_eq!(marks.iter().filter(|mark| **mark == Some(Mark::BestPath)).count(), 1);
        app.play_update(PlayMsg::Fog);
        let marks = app.session().canvas.marks();
        assert!(marks.contains(&Some(Mark::Block)), "unseen cells are hidden");
        assert_eq!(app.game.as_ref().unwrap().play.hints, 1);
    }

    #[test]
    fn play_ends_when_the_tab_or_the_maze_changes() {
        let mut app = ready();
        app.play_update(PlayMsg::Start(0.0));
        app.tab = Tab::Build;
        app.tick_play(1.0);
        assert!(app.game.is_none());

        let mut app = ready();
        app.play_update(PlayMsg::Start(0.0));
        let start = app.game.as_ref().unwrap().play.position();
        app.session
            .as_mut()
            .unwrap()
            .canvas
            .set_cell((start.row, start.col), crate::maze::BLOCK);
        app.tick_play(1.0);
        assert!(app.game.is_none());
    }

    #[test]
    fn a_better_score_beats_a_faster_time() {
        let slow_and_straight = Best { seconds: 30.0, score: 1.0 };
        let fast_and_lost = Best { seconds: 5.0, score: 0.5 };
        assert!(slow_and_straight.beats(&fast_and_lost));
        assert!(Best { seconds: 20.0, score: 1.0 }.beats(&slow_and_straight));
    }

    #[test]
    fn a_maze_sought_for_a_difficulty_is_rated_so_and_its_code_makes_it_again() {
        let mut app = app();
        (app.forms.create.shape, app.forms.create.rows, app.forms.create.cols) = (UnitShape::Square, 21, 21);
        app.forms.create.generator = crate::engine::GeneratorKind::Prim;
        app.forms.create.difficulty = Some(crate::engine::Level::Hard);
        app.new_grid();
        app.generate_maze(false);
        let rating = app.session_mut().maze_difficulty().expect("ends and a made maze");
        if app.prompts.notice.is_none() {
            assert_eq!(rating.level, crate::engine::Level::Hard);
        }
        let seed = app.session().seed.unwrap();
        assert_eq!(app.forms.create.seed, seed, "the found seed is the form's");
        let code = app.maze_code().unwrap().to_owned();
        assert!(code.contains(&format!("seed={seed}")), "{code}");

        // Kept seeds are used as they are.
        app.forms.create.keep_seed = true;
        app.forms.create.seed = 1;
        app.generate_maze(false);
        assert_eq!(app.session().seed, Some(1));
    }

    /// As [`ready`], with a maze on rooms that can keep changing.
    fn on_rooms() -> App {
        let mut app = ready();
        app.forms.create.generator = crate::engine::GeneratorKind::Wilson;
        app.generate_maze(false);
        app.tab = Tab::Solve;
        app.enter_tab();
        assert_eq!(app.play_refusal(), None);
        app
    }

    /// Plays from `now` for `seconds`, waiting where the player stands, a tenth of a second at a time.
    fn wait(app: &mut App, now: f64, seconds: f64) -> f64 {
        let ticks = (seconds * 10.0) as usize;
        for tick in 1..=ticks {
            app.tick_play(now + tick as f64 / 10.0);
        }
        now + seconds
    }

    fn shown(app: &App) -> Vec<Vec<i8>> {
        app.session().canvas.shown_maze().data.clone()
    }

    #[test]
    fn a_changing_maze_is_a_copy_and_the_users_own_comes_back_however_play_ends() {
        type End = fn(&mut App);
        let ends: [(&str, End); 4] = [
            ("stop", |app| app.play_update(PlayMsg::Stop)),
            ("win and stop", |app| {
                walk_by_hints(app);
                assert!(app.game.as_ref().unwrap().play.won());
                app.play_update(PlayMsg::Stop);
            }),
            ("another tab", |app| {
                app.tab = Tab::Build;
                app.tick_play(99.0);
            }),
            ("another goal", |app| {
                app.pick_end((8, 0), true);
                app.tick_play(99.0);
            }),
        ];
        for (name, end) in ends {
            let mut app = on_rooms();
            let own = app.session().canvas.maze().data.clone();
            let (unsaved, code) = (app.session().unsaved(), app.maze_code().unwrap().to_owned());
            app.play_update(PlayMsg::Start(0.0));
            app.play_update(PlayMsg::KeepChanging(true));
            wait(&mut app, 0.0, 10.0);
            assert!(app.game.is_some(), "{name}: play goes on while the maze changes");
            assert_ne!(shown(&app), own, "{name}");
            assert_eq!(app.session().canvas.maze().data, own, "{name}: saved and shared as it was");
            end(&mut app);
            assert!(app.game.is_none(), "{name}");
            assert_eq!(shown(&app), own, "{name}");
            assert_eq!((app.session().unsaved(), app.maze_code()), (unsaved, Some(code.as_str())), "{name}");
            assert!(app.settings.best.is_empty(), "{name}: no best for a maze that changed");
        }
    }

    #[test]
    fn a_new_maze_made_while_one_changes_stays() {
        let mut app = on_rooms();
        app.play_update(PlayMsg::Start(0.0));
        app.play_update(PlayMsg::KeepChanging(true));
        let now = wait(&mut app, 0.0, 5.0);
        app.forms.create.seed = 77;
        app.generate_maze(false);
        let made = app.session().canvas.maze().data.clone();
        assert_eq!(shown(&app), made);
        app.tick_play(now + 1.0);
        assert!(app.game.is_none());
        assert_eq!((shown(&app), &app.session().canvas.maze().data), (made.clone(), &made));
    }

    #[test]
    fn changes_stop_and_go_on_and_again_starts_from_the_users_maze() {
        let mut app = on_rooms();
        let own = app.session().canvas.maze().data.clone();
        app.play_update(PlayMsg::Start(0.0));
        let now = wait(&mut app, 0.0, 5.0);
        assert_eq!(shown(&app), own, "still until asked");
        app.play_update(PlayMsg::KeepChanging(true));
        let now = wait(&mut app, now, 5.0);
        app.play_update(PlayMsg::KeepChanging(false));
        let changed = shown(&app);
        let now = wait(&mut app, now, 5.0);
        assert_eq!(shown(&app), changed, "stopped, it stays as it is");
        app.play_update(PlayMsg::KeepChanging(true));
        let now = wait(&mut app, now, 5.0);
        assert_ne!(shown(&app), changed);

        app.play_update(PlayMsg::Rate(900.0));
        assert_eq!(app.change_rate, 30.0);
        app.play_update(PlayMsg::Start(now));
        let game = app.game.as_ref().unwrap();
        assert!(game.keep_changing && !game.changed(), "Again goes on changing, from the start");
        assert_eq!(shown(&app), own);
        assert_eq!(app.play_wait(), Some(std::time::Duration::from_secs_f64(1.0 / 30.0)));
    }

    #[test]
    fn a_hint_and_the_steps_left_follow_the_changes() {
        let mut app = on_rooms();
        app.play_update(PlayMsg::Start(0.0));
        app.play_update(PlayMsg::KeepChanging(true));
        app.play_update(PlayMsg::Hint);
        let mut hints = std::collections::HashSet::new();
        let mut now = 0.0;
        for turn in 0..400 {
            // From halfway on many changes come at once, so that the hinted cell closes and opens again.
            let (rate, seconds) = if turn < 200 { (5.0, 0.5) } else { (30.0, 1.0) };
            app.play_update(PlayMsg::Rate(rate));
            now = wait(&mut app, now, seconds);
            let (game, canvas) = (app.game.as_ref().unwrap(), &app.session().canvas);
            assert_eq!(game.hint, game.play.next_on_route(canvas.shown_maze()));
            assert_eq!(canvas.mark_of(game.hint.unwrap()), Some(Mark::BestPath));
            assert_eq!(game.left, game.play.left(canvas.shown_maze()));
            hints.insert(game.hint.map(|node| (node.row, node.col)));
        }
        assert!(hints.len() > 1, "the way on changed");
        assert_eq!(app.game.as_ref().unwrap().play.hints, 1, "only the first one counts");
    }

    #[test]
    fn a_trail_shows_only_where_it_is_open() {
        let mut app = on_rooms();
        app.play_update(PlayMsg::Start(0.0));
        for _ in 0..12 {
            let next = {
                let play = &app.game.as_ref().unwrap().play;
                play.next_on_route(app.session().canvas.shown_maze())
            };
            let Some(next) = next else { break };
            app.play_update(PlayMsg::StepAt(next.row, next.col));
        }
        app.play_update(PlayMsg::KeepChanging(true));
        for fog in [false, true] {
            if fog {
                app.play_update(PlayMsg::Fog);
            }
            let mut now = app.game.as_ref().unwrap().now;
            for _ in 0..100 {
                now = wait(&mut app, now, 0.5);
                let (game, canvas) = (app.game.as_ref().unwrap(), &app.session().canvas);
                let maze = canvas.shown_maze();
                for node in game.play.visited().filter(|&node| node != game.play.position()) {
                    let trail = canvas.mark_of(node) == Some(Mark::Path);
                    assert_eq!(trail, maze[node] == OPEN, "fog {fog}, {node:?}");
                }
            }
        }
    }

    #[test]
    fn a_maze_that_cannot_change_stays_still() {
        let mut app = ready();
        app.play_update(PlayMsg::Start(0.0));
        let refused = app.game.as_ref().unwrap().refusal;
        assert_eq!(refused, Some(LivingRefusal::NotRooms), "a `dfs` maze is not on rooms");
        app.play_update(PlayMsg::KeepChanging(true));
        let own = app.session().canvas.maze().data.clone();
        wait(&mut app, 0.0, 5.0);
        assert_eq!(shown(&app), own);
        assert!(!app.game.as_ref().unwrap().changed());
    }
}
