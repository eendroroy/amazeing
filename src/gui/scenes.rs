//! Four scenes to compare the effects on: the same maze, run, pace, theme and view every time, drawn without a window.
//!
//! `cargo test -q --lib scene_report -- --ignored` saves strips of frames in `target/scenes`. `SCENE_DIR` names another
//! folder, `SCENE_THEMES` and `SCENE_CELLS` the themes and cell widths in pixels, and `SCENE_LOOKS` the effects: `all`,
//! `calm`, `none`, or effect names joined by `+`, each look apart by a comma. `SCENE_WALLS` draws them `thin`, or `only` them.

use super::canvas::sight::{Easel, Frame};
use super::lighting::{EffectMode, Effects};
use super::mouse::MouseMsg;
use super::snake::SnakeMsg;
use super::walker::Walk;
use super::*;
use crate::cli::ArgEffect;
use crate::engine::{GeneratorKind, SolverKind};
use crate::maze::UnitShape;
use clap::ValueEnum;

/// Frames a second of the scenes.
const RATE: f64 = 40.0;
/// Frames in a strip, how many of them side by side, and how many are played from one to the next.
const STRIP: (usize, usize, usize) = (8, 4, 3);
/// The width and height of every picture, in cells: a maze of 17 by 17 with the gaps between its cells.
const WINDOW: f32 = 21.0;

/// An app a while into a run, and the clock it lives by.
pub(super) struct Scene {
    pub(super) name: &'static str,
    pub(super) app: App,
    ctx: egui::Context,
    pub(super) now: f64,
}

impl Scene {
    fn new(name: &'static str, app: App) -> Self {
        Self {
            name,
            app,
            ctx: egui::Context::default(),
            now: 0.0,
        }
    }

    /// Lets the app live through one frame, as it does in its window.
    pub(super) fn frame(&mut self) {
        self.now += 1.0 / RATE;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0))),
            time: Some(self.now),
            predicted_dt: 1.0 / RATE as f32,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| {
            self.app.tick_games(ui);
            self.app.advance_run(ui);
        });
        output.textures_delta.clear();
    }

    pub(super) fn play(&mut self, seconds: f64) {
        for _ in 0..(seconds * RATE).round() as usize {
            self.frame();
        }
    }

    /// Plays on until `done`.
    pub(super) fn until(&mut self, done: impl Fn(&App) -> bool) {
        for _ in 0..100_000 {
            if done(&self.app) {
                return;
            }
            self.frame();
        }
        panic!("{}: the moment never comes", self.name);
    }

    /// The picture now, its cells `cell` pixels wide.
    pub(super) fn picture(&mut self, cell: f32) -> Frame {
        let view = self.app.canvas_view();
        let glide = self.app.walker_glide(self.now);
        let size = egui::Vec2::splat(WINDOW * cell);
        let canvas = &mut self.app.session_mut().canvas;
        canvas.set_glide(glide);
        let middle = canvas.maze().factory().at(8, 8).expect("a cell of the maze");
        canvas.look_at(middle, cell, size);
        canvas.picture(&mut Easel::new(1.0), size, self.now, &view)
    }

    /// The pictures of a strip.
    fn strip(&mut self, cell: f32) -> Frame {
        let frames: Vec<Frame> = (0..STRIP.0)
            .map(|_| {
                for _ in 0..STRIP.2 {
                    self.frame();
                }
                self.picture(cell)
            })
            .collect();
        Frame::sheet(&frames, STRIP.1)
    }
}

/// An app with these effects in this theme.
pub(super) fn dressed(effects: Effects, theme: &str) -> App {
    let options = Options {
        maze: None,
        scheme: Some(themes::bundled(theme).expect("a bundled theme")),
        launch: Launch::Open,
    };
    let mut app = App::new(options, settings::Settings::default());
    app.style.effects = effects;
    app.style.effects_mode = EffectMode::of(&effects);
    let walls = std::env::var("SCENE_WALLS").unwrap_or_default();
    (app.style.thin_walls, app.style.walls_only) = (walls == "thin", walls == "only");
    app
}

/// Sets the grid up as `side` cells square, always the same.
fn grid(app: &mut App, generator: GeneratorKind, side: usize) {
    let create = &mut app.forms.create;
    (create.shape, create.rows, create.cols) = (UnitShape::Square, side, side);
    (create.generator, create.seed, create.keep_seed) = (generator, 4, true);
    app.new_grid();
    app.pick_end((0, 0), false);
}

/// A watched build that goes back and branches.
pub(super) fn build(mut app: App) -> Scene {
    grid(&mut app, GeneratorKind::Dfs, 17);
    app.forms.speed = 12.0;
    app.generate_maze(true);
    Scene::new("build", app)
}

/// A watched solve that leaves branches behind on its way.
pub(super) fn solve(mut app: App, solver: SolverKind) -> Scene {
    grid(&mut app, GeneratorKind::Dfs, 17);
    app.pick_end((16, 16), true);
    app.generate_maze(false);
    app.tab = Tab::Solve;
    app.enter_tab();
    app.forms.solve.solver = solver;
    app.forms.speed = 24.0;
    app.watch_solve();
    Scene::new("solve", app)
}

/// A snake that has its pick of `foods` pieces.
pub(super) fn snake(mut app: App, foods: usize) -> Scene {
    grid(&mut app, GeneratorKind::Dfs, 17);
    app.generate_maze(false);
    app.tab = Tab::Snake;
    app.enter_tab();
    app.snake_update(SnakeMsg::Paths { next: false, all: false });
    app.snake_update(SnakeMsg::Speed(4.0));
    let open: Vec<(usize, usize)> = {
        let maze = app.session().canvas.maze();
        let cells = (0..maze.rows()).flat_map(|row| (0..maze.cols()).map(move |col| (row, col)));
        cells.filter(|&(row, col)| maze.data[row][col] == crate::maze::OPEN).collect()
    };
    for turn in 1..=foods {
        let (row, col) = open[turn * 47 % open.len()];
        app.snake_update(SnakeMsg::DropAt(row, col));
    }
    app.snake_update(SnakeMsg::Start);
    Scene::new("snake", app)
}

/// A mouse on its way through a contest maze it does not know.
pub(super) fn mouse(mut app: App) -> Scene {
    app.new_grid();
    app.style.mouse_reveal = app.style.effects.along.reveal;
    app.tab = Tab::Mouse;
    app.enter_tab();
    app.show_contest_maze(8, 4);
    app.mouse_update(MouseMsg::OnlyKnown(true));
    app.mouse_update(MouseMsg::Walk(Walk::Speed(4.0)));
    app.mouse_update(MouseMsg::Start);
    Scene::new("mouse", app)
}

/// Every scene at each moment worth looking at.
fn moments(effects: Effects, theme: &str) -> Vec<(&'static str, Scene)> {
    let app = || dressed(effects, theme);
    let after = |mut scene: Scene, seconds: f64| {
        scene.play(seconds);
        scene
    };
    let found = |solver| {
        let mut scene = solve(app(), solver);
        scene.until(|app| !app.session().is_running());
        scene
    };
    vec![
        ("build", after(build(app()), 2.5)),
        ("solve depth-first", after(solve(app(), SolverKind::Dfs), 2.5)),
        ("solve breadth-first", after(solve(app(), SolverKind::Bfs), 2.5)),
        ("solve found", found(SolverKind::Dfs)),
        ("snake", after(snake(app(), 3), 2.0)),
        ("mouse", after(mouse(app()), 2.0)),
    ]
}

fn look_of(name: &str) -> Effects {
    let mode = |mode| Effects::of_mode(mode).expect("a quick pick");
    match name {
        "all" => mode(EffectMode::All),
        "calm" => mode(EffectMode::Calm),
        "none" => Effects::default(),
        names => {
            let names = names.split('+').map(|name| ArgEffect::from_str(name, true).expect("an effect"));
            Effects::from_names(&names.collect::<Vec<_>>())
        }
    }
}

#[test]
#[ignore = "pictures to look at, not a check"]
fn scene_report() {
    let set = |name: &str, usual: &str| std::env::var(name).unwrap_or_else(|_| usual.into());
    let folder = PathBuf::from(set("SCENE_DIR", "target/scenes"));
    std::fs::create_dir_all(&folder).unwrap();
    let usual = "none,calm,all,torch,ripple,trail,cell-transitions,pop,reveal,flow,frontier,backtrack,beacon";
    let looks = set("SCENE_LOOKS", usual);
    let (themes, cells) = (set("SCENE_THEMES", "twilight-aurora"), set("SCENE_CELLS", "20,5"));
    let looks: Vec<(&str, &str, &str)> = looks
        .split(',')
        .flat_map(|look| themes.split(',').map(move |theme| (look, theme)))
        .flat_map(|(look, theme)| cells.split(',').map(move |cell| (look, theme, cell)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let draw = || {
        while let Some(&(look, theme, cell)) = looks.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let width: f32 = cell.parse().expect("a width in pixels");
            for (name, mut scene) in moments(look_of(look), theme) {
                let file = format!("{}-{look}-{theme}-{cell}.png", name.replace(' ', "-"));
                scene.strip(width).save(&folder.join(file));
            }
        }
    };
    let threads = std::thread::available_parallelism().map_or(4, usize::from).div_ceil(2);
    std::thread::scope(|scope| (0..threads).for_each(|_| drop(scope.spawn(draw))));
}

/// The baseline is only worth comparing with if it comes out the same every time.
#[test]
fn a_scene_plays_the_same_every_time() {
    let effects = look_of("all");
    let twice = [0, 1].map(|_| moments(effects, "twilight-aurora"));
    let [first, again] = twice;
    for ((name, mut one), (_, mut other)) in first.into_iter().zip(again) {
        one.play(0.2);
        other.play(0.2);
        assert!(one.picture(6.0).pixels == other.picture(6.0).pixels, "{name}");
    }
}
