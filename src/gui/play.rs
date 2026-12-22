//! Play: walk the maze from the start to the goal by keys, clicks or taps, against the clock.

use super::reasons::DisabledReason;
use super::text;
use super::{App, Tab, look};
use crate::engine::{HINT_COST, Mark, Move, Play};
use crate::maze::Node;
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
    pub(super) fn update(&mut self, maze: &crate::maze::Maze, msg: PlayMsg) -> Then {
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
            PlayMsg::Start(_) | PlayMsg::Stop => return Then::Nothing,
        };
        if !self.play.play(maze, step) {
            return Then::Nothing;
        }
        self.hint = None;
        if self.play.won() {
            self.finished = Some(self.now);
            Then::Won
        } else {
            Then::Moved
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
        let code = self.maze_code().map(str::to_owned);
        let Some(session) = &mut self.session else { return };
        let Some((start, goal)) = session.selection().endpoints() else { return };
        match Play::new(session.canvas.maze(), start, goal) {
            Ok(play) => {
                session.stop();
                self.game = Some(Game {
                    play,
                    cells: session.canvas.maze().data.clone(),
                    started: now,
                    now,
                    finished: None,
                    fog: false,
                    hint: None,
                    code,
                    record: false,
                });
                self.paint_play();
            }
            Err(error) => self.prompts.error = Some(error.to_string()),
        }
    }

    fn stop_play(&mut self) {
        if self.game.take().is_some()
            && let Some(session) = &mut self.session
        {
            session.stop();
        }
    }

    /// Ends play once the maze, its ends or the tab change under it; keeps the clock.
    pub(super) fn tick_play(&mut self, now: f64) {
        let Some(game) = &mut self.game else { return };
        let same = self.tab == Tab::Solve
            && self.race.is_none()
            && self.session.as_ref().is_some_and(|session| {
                !session.is_running()
                    && session.canvas.maze().data == game.cells
                    && session.selection().endpoints().map(|(_, goal)| goal) == Some(game.play.goal())
            });
        if !same {
            self.game = None;
            return;
        }
        game.now = now;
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
            _ => match (&mut self.game, &self.session) {
                (Some(game), Some(session)) => game.update(session.canvas.maze(), msg),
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
        let Some(game) = &mut self.game else { return };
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
        let maze = session.canvas.maze();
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
        marks.extend(game.play.visited().map(|node| (node, Mark::Path)));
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
            row(text::play_shortest(), play.optimal.to_string());
            row(text::play_hints(), play.hints.to_string());
            if play.moves > 0 {
                row(text::play_score(), format!("{:.0}%", 100.0 * play.score()));
            }
            if let Some(best) = game.code.as_ref().and_then(|code| self.settings.best.get(code)) {
                row(text::play_best_label(), text::play_best(100.0 * best.score, &super::status::clock(best.seconds)));
            }
        });
        if game.record {
            ui.strong(text::play_new_best());
        } else if game.code.is_none() {
            ui.weak(text::play_best_needs_code());
        }
        ui.add_space(6.0);
        let mut fog = game.fog;
        if ui
            .checkbox(&mut fog, text::play_fog())
            .on_hover_text(text::play_fog_hint())
            .changed()
        {
            self.play_update(PlayMsg::Fog);
        }
        ui.weak(text::play_keys(HINT_COST));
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
        let third = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
        let size = egui::vec2(third, height);
        if look::button(ui, scheme, text::play_hint(), false, true, size)
            .on_hover_text(text::play_hint_hint())
            .clicked()
        {
            msgs.push(PlayMsg::Hint);
        }
        if look::button(ui, scheme, text::play_again(), false, true, size)
            .on_hover_text(text::play_again_hint())
            .clicked()
        {
            msgs.push(PlayMsg::Start(ui.input(|i| i.time)));
        }
        if look::button(ui, scheme, text::play_stop(), true, true, size)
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
                .hint(app.session().canvas.maze())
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
}
