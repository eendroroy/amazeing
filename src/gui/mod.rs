//! The `eframe` front end: open, create and solve mazes.

pub(crate) mod canvas;
mod capture;
#[cfg(test)]
mod compat;
pub(crate) mod effects;
mod files;
mod forms;
#[cfg(test)]
mod frames;
#[cfg(test)]
mod fuzz;
mod history;
mod hit_grid;
mod keys;
mod launch;
mod lighting;
mod look;
pub(crate) mod maze_code;
mod menus;
mod panels;
mod pickers;
mod play;
mod playback;
mod presets;
mod race;
mod race_view;
mod reasons;
mod recorder;
mod recording;
mod requests;
mod session;
mod settings;
mod share_link;
mod snake;
mod status;
mod storage;
mod text;
pub(crate) mod themes;
mod view_panel;
mod viewport;

use crate::animation;
use crate::cli::ColorScheme;
use crate::file::{load_maze_from_file, write_bytes};
use crate::maze::Maze;
use crate::svg::to_svg;
use eframe::egui;
use files::{maze_files, starting_folder};
use forms::{CreateForm, SolveForm};
pub(crate) use launch::Launch;
// A browser has no command line to ask for a view.
#[cfg_attr(target_arch = "wasm32", allow(unused_imports))]
pub(crate) use launch::{Build as BuildLaunch, Solve as SolveLaunch};
use lighting::{Effects, Light};
use menus::{Tool, Window};
use presets::Look;
use race::Race;
use session::Session;
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use text::Digits;

/// The most solvers the window compares at once.
pub(crate) const MAX_COMPARED: usize = race::MAX_LANES;

pub(crate) struct Options {
    pub(crate) maze: Option<(PathBuf, Maze)>,
    /// The scheme given on the command line.
    pub(crate) scheme: Option<ColorScheme>,
    /// The view to show first.
    pub(crate) launch: Launch,
}

/// Runs `work` off the interface thread; a browser has only that one.
fn in_background(work: impl FnOnce() + Send + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(work);
    #[cfg(target_arch = "wasm32")]
    work();
}

/// Shows the app in the page's canvas.
#[cfg(target_arch = "wasm32")]
pub(crate) async fn run_web(canvas: eframe::web_sys::HtmlCanvasElement) -> Result<(), wasm_bindgen::JsValue> {
    let launch = crate::web::hash()
        .and_then(|hash| share_link::code_in(&hash))
        .map_or(Launch::Open, Launch::Code);
    let options = Options {
        maze: None,
        scheme: None,
        launch,
    };
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|cc| {
                set_fonts(&cc.egui_ctx);
                Ok(Box::new(App::new(options, settings::load_stored())))
            }),
        )
        .await
}

/// The usual fonts, then those that came with the languages, so that the text of any of them can be drawn.
fn set_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    text::add_fonts(&mut fonts);
    ctx.set_fonts(fonts);
}

/// The theme's accent as `0xRRGGBB`, as the window takes it: for pictures drawn outside the window.
pub(crate) fn accent_hex(scheme: &crate::cli::ColorScheme) -> u32 {
    let accent = look::accent(scheme);
    u32::from_be_bytes([0, accent.r(), accent.g(), accent.b()])
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run(options: Options) -> Result<(), String> {
    let stored = settings::path();
    let settings = stored.as_deref().map(settings::load).unwrap_or_default();
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Amazeing")
            .with_app_id("amazeing")
            .with_inner_size(settings.window().unwrap_or([1200.0, 800.0]))
            .with_icon(Arc::new(icon())),
        multisampling: 4,
        ..Default::default()
    };
    eframe::run_native(
        "amazeing",
        native,
        Box::new(move |cc| {
            set_fonts(&cc.egui_ctx);
            let mut app = App::new(options, settings);
            app.settings_file = stored;
            Ok(Box::new(app))
        }),
    )
    .map_err(|error| error.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("icon/icon_64x64.png"))
        .expect("the bundled icon is a PNG")
        .to_rgba8();
    egui::IconData {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    }
}

/// Height of the strip naming the solver above each race lane.
const LANE_TITLE_HEIGHT: f32 = 24.0;

/// How many columns of race lanes show each lane's maze largest in `area`, given the maze's size
/// `world`. Each lane loses a title strip and a margin. The usual grid (two to a row, three above four
/// lanes) is kept unless another is clearly better, so the lanes do not jump about on small changes.
fn lane_columns(lanes: usize, area: egui::Vec2, world: egui::Vec2) -> usize {
    let lanes = lanes.max(1);
    let usual = if lanes > 4 { 3 } else { 2 }.min(lanes);
    let scale = |columns: usize| {
        let rows = lanes.div_ceil(columns);
        let cell = egui::vec2(area.x / columns as f32 - 4.0, area.y / rows as f32 - 4.0 - LANE_TITLE_HEIGHT);
        (cell.x / world.x.max(1e-3)).min(cell.y / world.y.max(1e-3)).max(0.0)
    };
    let best = (1..=lanes).max_by(|a, b| scale(*a).total_cmp(&scale(*b))).unwrap_or(usual);
    if scale(usual) >= scale(best) * LANE_GRID_STICKINESS {
        usual
    } else {
        best
    }
}

/// How close to the best grid the usual one must come to be kept.
const LANE_GRID_STICKINESS: f32 = 0.9;

/// Starting width of the side panel; it can be dragged wider.
const SIDE_WIDTH: f32 = 220.0;
/// Below this width, in points, the side panel becomes a sheet along the bottom, as on a phone.
const NARROW: f32 = 700.0;
/// How tall a phone's playback row is, in points.
const PHONE_ROW: f32 = 36.0;
/// The smallest cell a phone's start grid has, in points, so a finger can pick one.
const PHONE_CELL: f32 = 12.0;
/// Below this height, a window up to [`LANDSCAPE_WIDTH`] wide is laid out as a phone on its side.
const SHORT: f32 = 500.0;
/// The widest window laid out as a phone on its side.
const LANDSCAPE_WIDTH: f32 = 1000.0;

/// How the window is laid out, from its size.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Layout {
    /// Side panels beside the maze.
    #[default]
    Desktop,
    /// A phone held upright: the maze across the width, the settings in a sheet along the bottom.
    Portrait,
    /// A phone on its side: one row along the top, the settings in a drawer at the side.
    Landscape,
}

impl Layout {
    pub(super) fn of(size: egui::Vec2) -> Self {
        if size.x < NARROW {
            Self::Portrait
        } else if size.y < SHORT && size.x < LANDSCAPE_WIDTH {
            Self::Landscape
        } else {
            Self::Desktop
        }
    }

    /// Whether this is a phone's layout, with bigger buttons and folded menus.
    pub(super) fn compact(self) -> bool {
        self != Self::Desktop
    }
}

/// A drawing size that keeps a GIF of `maze` around 800 pixels on its longer side.
fn gif_zoom(maze: &Maze) -> f32 {
    let ((width, height), _) = crate::geometry::cell_layout(maze.unit_shape, 1, 1, 1.0);
    let side = match maze.unit_shape {
        // These are not a cell's size times the number of cells.
        crate::maze::UnitShape::Circular
        | crate::maze::UnitShape::Voronoi(_)
        | crate::maze::UnitShape::Penrose
        | crate::maze::UnitShape::AmmannBeenker => {
            let (width, height) = crate::geometry::factory_for(maze.unit_shape, 1.0).wh_for(maze.rows(), maze.cols());
            width.max(height) as f32
        }
        _ => (width as usize * maze.cols()).max(height as usize * maze.rows()) as f32,
    };
    (800.0 / side).clamp(0.1, 1.0)
}

/// The hint at the end of the playback row: quiet, cut short when the row is, and whole on hover.
/// Too little room left on the row would leave only a few letters, so it goes on a line of its own.
fn hint_ui(ui: &mut egui::Ui, hint: Option<&str>) {
    let Some(hint) = hint else { return };
    if ui.available_size_before_wrap().x < HINT_LEAST_WIDTH {
        ui.end_row();
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add(egui::Label::new(egui::RichText::new(hint).weak()).truncate())
            .on_hover_text(hint);
    });
}

/// The least room, in points, the hint takes at the end of the playback row before it moves to a line
/// of its own.
const HINT_LEAST_WIDTH: f32 = 160.0;

/// About how much wider the speed slider is than its track, with its value and name.
const SPEED_LABELS_WIDTH: f32 = 210.0;

/// The animation speed. In a wrapping row it starts a new line when the rest of this one is too
/// short, since a row only wraps a widget that does not fit as a whole.
fn speed_slider(ui: &mut egui::Ui, speed: &mut f32, compact: bool) {
    let needed = ui.spacing().slider_width + SPEED_LABELS_WIDTH;
    if ui.layout().main_wrap && ui.available_size_before_wrap().x < needed {
        ui.end_row();
    }
    let slider = egui::Slider::new(speed, 1.0..=20_000.0).digits().logarithmic(true).integer();
    if compact {
        // The track takes what the buttons leave, beside its value while there is room for both.
        let room = ui.available_width();
        let valued = room >= SPEED_VALUE_WIDTH + 60.0;
        let track = if valued { room - SPEED_VALUE_WIDTH } else { room - 8.0 };
        ui.spacing_mut().slider_width = track.max(24.0);
        ui.add(slider.show_value(valued)).on_hover_text(text::speed_hint());
    } else {
        ui.add(slider.text(text::speed()));
    }
}

/// About how wide the speed slider's value is, beside its track on a phone.
const SPEED_VALUE_WIDTH: f32 = 64.0;

/// How long a phone's status row shows a new hint, in seconds.
const HINT_SECONDS: f64 = 4.0;

fn race_fit(race: Option<&mut Race>) {
    if let Some(race) = race {
        race.lanes.iter_mut().for_each(|lane| lane.canvas.fit());
        if let Some(overlay) = &mut race.overlay {
            overlay.canvas.fit();
        }
    }
}

/// How far the passages dim toward the background on Snake.
const SNAKE_DIM: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tab {
    Build,
    Solve,
    Snake,
}

/// Something that would throw away unsaved changes, waiting for the user to agree.
#[derive(Debug, Clone)]
enum Discard {
    Load(PathBuf),
    /// A built-in sample, by file name.
    Sample(&'static str),
    /// Shows a blank grid of the shape and size on Build.
    Resize,
    /// Makes a maze, watched if true.
    Generate(bool),
    /// Makes the maze a maze code describes.
    Code(maze_code::MazeCode),
    Close,
}

/// Name and contents of a file read by the browser.
#[cfg(target_arch = "wasm32")]
type Dropped = (PathBuf, Vec<u8>);

/// What the side panels ask for before building, solving or playing.
struct Forms {
    create: CreateForm,
    solve: SolveForm,
    /// Solvers compared with the chosen one, each with its heuristic.
    compare: Vec<forms::Contender>,
    /// The race lane laid over the chosen solver's, once the race has ended.
    overlay: Option<usize>,
    /// Animation speed in trace steps per second.
    speed: f32,
    /// The settings the shown grid was made from.
    shown_grid: Option<panels::GridKey>,
}

/// How the maze looks.
struct Style {
    /// The `--colors` scheme, offered alongside the built-in themes.
    custom: Option<ColorScheme>,
    theme: String,
    scheme: ColorScheme,
    effects: Effects,
    /// Which effect controls are enabled, and what they start as.
    effects_mode: lighting::EffectMode,
    /// How large and strong the effects are; 1 is as designed.
    effect_strength: f32,
    show_perimeter: bool,
    /// Bars marking passages across a wrapped grid's joined edges.
    seam_marks: bool,
    /// Keyboard focus came by the Tab key, so its ring shows; a click or touch hides it.
    keyboard_focus: bool,
    /// Passages drawn as cells and walls as lines between them.
    thin_walls: bool,
    walls_only: bool,
    /// How thick thin walls are, in pixels at zoom 1.
    wall_width: f32,
    /// On a narrow screen, whether the settings are folded away under the tabs.
    folded: bool,
    /// Whether the view panel shows beside the canvas on a wide screen.
    view_open: bool,
    /// On a narrow screen, whether the sheet shows the view settings instead of a tab.
    sheet_view: bool,
    /// On a phone, whether the settings show the video's, which the Video chip opens.
    sheet_video: bool,
    /// Whether the view settings' Theme section is open.
    themes_open: bool,
    /// Whether the Theme section should scroll the chosen theme into view at its next frame.
    scroll_to_theme: bool,
    /// The one theme group open in the Theme section, if any.
    theme_group: Option<themes::Category>,
    /// How the window was laid out at the last frame.
    layout: Layout,
    /// The drawing tool a phone's tool row shows while an end is picked instead.
    paint: menus::Tool,
    /// The hint a phone's status row shows, and when it last changed.
    hint: (String, f64),
    /// Whether the window was too narrow for side panels at the last frame.
    narrow: bool,
}

/// Maze files and presets on disk.
struct Library {
    folder: String,
    files: Vec<PathBuf>,
    save_as: String,
    /// An existing file that a second press of Save will overwrite.
    overwrite: Option<PathBuf>,
    presets: Vec<String>,
    preset_name: String,
    /// Name and contents of a file dropped on the page, once the browser has read it.
    #[cfg(target_arch = "wasm32")]
    dropped: (Sender<Dropped>, Receiver<Dropped>),
}

/// Questions and messages waiting for the user.
struct Prompts {
    confirm: Option<Discard>,
    close_confirmed: bool,
    notice: Option<String>,
    error: Option<String>,
}

/// PNG snapshots of the maze.
struct Snapshot {
    /// Where the maze is drawn.
    area: egui::Rect,
    /// Screen pixels per point at the last frame.
    pixels_per_point: f32,
    saved: (Sender<capture::Saved>, Receiver<capture::Saved>),
}

struct App {
    tab: Tab,
    session: Option<Session>,
    race: Option<Race>,
    /// A walk through the maze by the user, while playing.
    game: Option<play::Game>,
    /// The snake of the Snake tab, and how it is shown.
    snake: snake::SnakeTab,
    tool: Tool,
    window: Option<Window>,
    settings: settings::Settings,
    /// Where the settings are kept; none leaves them unsaved.
    settings_file: Option<PathBuf>,
    forms: Forms,
    style: Style,
    /// The run's clock, in seconds: it runs with the run, stands still while it is paused, and
    /// moves on by a step's time with each step. The trail keeps it.
    run_time: f32,
    /// The motion clock, in seconds: it always runs, so ripples, pop, the bands, the beacon and the
    /// fades finish or go on while a run is paused.
    motion_time: f32,
    /// When on the motion clock the run on screen was paused; none while it plays.
    paused_at: Option<f32>,
    /// How far the effects that end with the session's run show, as it starts and ends.
    fade: lighting::Fade,
    library: Library,
    prompts: Prompts,
    snapshot: Snapshot,
    recorder: recorder::Recorder,
    /// The blank grid shown at start, waiting for the canvas's size to be laid out to fill it.
    fill_at_start: Option<panels::GridKey>,
    /// The canvas in the frame before, while the start grid waits for it to settle.
    start_area: Option<egui::Rect>,
    code_box: maze_code::CodeBox,
    /// Whether the route was asked for, with Solve or Watch, since the Solve tab was entered.
    route_asked: bool,
}

impl App {
    fn new(options: Options, settings: settings::Settings) -> Self {
        let recorder = recorder::Recorder::new(settings.video);
        let mut folder = starting_folder(options.maze.as_ref().map(|(path, _)| path.as_path()));
        // A maze or colours named on the command line take precedence over what was remembered.
        if options.maze.is_none()
            && let Some(last) = settings.folder.as_ref().map(PathBuf::from).filter(|last| last.is_dir())
        {
            folder = last;
        }
        let language = settings.language.as_deref().unwrap_or(text::ENGLISH);
        if !text::set_language(language) {
            text::set_language(text::ENGLISH);
        }
        let theme_wanted = settings.theme.clone().filter(|_| options.scheme.is_none());
        let view_open = settings.view_panel.unwrap_or(false);
        let themes_open = settings.themes_open.unwrap_or(true);
        let theme = if options.scheme.is_some() { themes::CUSTOM } else { themes::DEFAULT };
        let scheme = options.scheme.clone().unwrap_or_default();
        let mut app = Self {
            tab: Tab::Build,
            session: None,
            race: None,
            game: None,
            snake: snake::SnakeTab::default(),
            tool: Tool::Start,
            window: None,
            settings,
            settings_file: None,
            forms: Forms {
                create: CreateForm::default(),
                solve: SolveForm::default(),
                compare: vec![],
                overlay: None,
                speed: 100.0,
                shown_grid: None,
            },
            style: Style {
                custom: options.scheme,
                theme: theme.to_owned(),
                scheme,
                effects: Effects {
                    calm: launch_effects() == lighting::EffectMode::Calm,
                    ..Effects::default()
                },
                effects_mode: launch_effects(),
                effect_strength: 1.0,
                show_perimeter: false,
                seam_marks: true,
                keyboard_focus: false,
                thin_walls: false,
                walls_only: false,
                wall_width: crate::geometry::walls::WALL_WIDTH,
                // A phone's settings start folded, so the maze gets the screen.
                folded: true,
                view_open,
                sheet_view: false,
                sheet_video: false,
                themes_open,
                scroll_to_theme: true,
                theme_group: themes::category(theme),
                layout: Layout::Desktop,
                paint: menus::Tool::Wall,
                hint: (String::new(), f64::NEG_INFINITY),
                narrow: false,
            },
            run_time: 0.0,
            motion_time: 0.0,
            paused_at: None,
            fade: lighting::Fade::default(),
            library: Library {
                folder: folder.display().to_string(),
                files: vec![],
                save_as: String::new(),
                overwrite: None,
                presets: presets::folder().map(|f| presets::list(&f)).unwrap_or_default(),
                preset_name: String::new(),
                #[cfg(target_arch = "wasm32")]
                dropped: channel(),
            },
            prompts: Prompts {
                confirm: None,
                close_confirmed: false,
                notice: None,
                error: None,
            },
            snapshot: Snapshot {
                area: egui::Rect::NOTHING,
                pixels_per_point: 1.0,
                saved: channel(),
            },
            recorder,
            fill_at_start: None,
            start_area: None,
            code_box: Default::default(),
            route_asked: false,
        };
        app.list_files();
        if let Some(theme) = theme_wanted {
            app.set_theme(&theme);
        }
        if let Some((path, maze)) = options.maze {
            app.show(path, maze);
        } else {
            app.new_grid();
            if matches!(options.launch, Launch::Open) {
                app.fill_at_start = app.forms.shown_grid.clone();
            }
        }
        app.launch(options.launch);
        app
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn take_dropped_file(&mut self, ctx: &egui::Context) {
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().map(|file| file.path().to_owned())) {
            self.request(ctx, Discard::Load(path));
        }
    }

    /// A browser reads files in its own time, and shows them without asking about unsaved changes.
    #[cfg(target_arch = "wasm32")]
    fn take_dropped_file(&mut self, ctx: &egui::Context) {
        if let Some(file) = ctx.input(|i| i.raw.dropped_files.first().cloned()) {
            let (sender, context) = (self.library.dropped.0.clone(), ctx.clone());
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(bytes) = file.bytes_async().await {
                    let _ = sender.send((file.path().to_owned(), bytes));
                    context.request_repaint();
                }
            });
        }
        if let Ok((path, bytes)) = self.library.dropped.1.try_recv() {
            if self.build_watched() {
                self.prompts.error = Some(text::locked().to_owned());
                return;
            }
            if self.session.as_ref().is_some_and(|session| session.unsaved) {
                self.prompts.error = Some(text::save_before_drop().to_owned());
                return;
            }
            match crate::file::parse_maze(&String::from_utf8_lossy(&bytes)) {
                Ok(maze) => self.show(path, maze),
                Err(error) => self.prompts.error = Some(text::invalid_maze_file(&path, &error)),
            }
        }
    }

    /// The effects to show this frame, and where their light is. While a run is watched every
    /// chosen effect follows its newest cell, Reveal, Frontier and Beacon only in a solve; once it has ended only Flow
    /// goes on, along the route found, for as long as the route shows.
    fn lighting(&self) -> (lighting::EffectOptions, Option<Light>) {
        let (time, motion, breath) = (self.run_time, self.motion_time, self.breath());
        let strength = self.style.effect_strength;
        let chosen = self.effects_shown();
        let Some(session) = &self.session else {
            return (Effects::default().options(strength), None);
        };
        let finale = session.view.finale.filter(|finale| chosen.ripple && finale.running(motion));
        let light = |cell, fade| Light {
            cell,
            time,
            motion,
            accent: look::accent(&self.style.scheme),
            trail: (self.tab == Tab::Snake).then(|| canvas::color(self.style.scheme.color_snake_body)),
            background: canvas::color(self.style.scheme.color_bg),
            finale,
            fade,
            breath,
        };
        // On Snake the light goes with the head.
        if self.tab == Tab::Snake
            && !session.is_running()
            && let Some(run) = &self.snake.run
        {
            let effects = chosen.for_snake();
            if !effects.any() {
                return (Effects::default().options(strength), None);
            }
            return (effects.options(strength), Some(light(run.snake.head(), self.fade.level)));
        }
        if session.is_running()
            && chosen.any()
            && let Some(cell) = session.focus()
        {
            let effects = if session.is_solving() { chosen } else { chosen.for_build() };
            return (effects.options(strength), Some(light(cell, self.fade.level)));
        }
        // A run just ended: its effects go around its last newest cell, while the band along the
        // route and the ripples go on in their own time.
        if chosen.any()
            && let Some(cell) = self.fade.fading()
        {
            let mut effects = if self.fade.solving { chosen } else { chosen.for_build() };
            if !session.canvas.is_marked() {
                effects = effects.without_reveal();
            }
            return (effects.options(strength), Some(light(cell, self.fade.level)));
        }
        let after = chosen.after_the_run();
        let route_end = session.flow_route().last().copied();
        let flowing = after.along.flow && route_end.is_some();
        let flooding = after.along.flow && session.canvas.is_flooding();
        let cell = route_end.or_else(|| session.canvas.node(0, 0));
        match cell {
            // The band along the route runs for as long as the route shows; a build's flood lasts
            // while its cells settle.
            Some(cell) if flowing || flooding || finale.is_some() => (after.options(strength), Some(light(cell, 1.0))),
            _ => (Effects::default().options(strength), None),
        }
    }

    /// The bottom bar's controls, and where the status row goes: on a phone the playback and status
    /// rows; otherwise the main buttons at the left end, as wide as the side panel, beside them.
    fn bottom_bar(&mut self, ui: &mut egui::Ui, layout: Layout) -> egui::Rect {
        if layout.compact() {
            return self.bottom_rows(ui);
        }
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(SIDE_WIDTH - 16.0, 2.0 * ui.spacing().interact_size.y),
                egui::Layout::top_down(egui::Align::Min).with_main_align(egui::Align::Center),
                |ui| self.tab_actions(ui),
            );
            ui.separator();
            ui.vertical(|ui| self.bottom_rows(ui)).inner
        })
        .inner
    }

    /// The effects drawn.
    fn effects_shown(&self) -> Effects {
        self.style.effects.shown()
    }

    fn current_settings(&self) -> settings::Settings {
        let mut settings = self.settings.clone();
        settings.folder = Some(self.library.folder.clone());
        settings.view_panel = Some(self.style.view_open);
        settings.themes_open = Some(self.style.themes_open);
        settings.video = self.recorder.settings;
        if self.style.theme != themes::CUSTOM {
            settings.theme = Some(self.style.theme.clone());
        }
        settings
    }
}

impl eframe::App for App {
    fn on_exit(&mut self) {
        let settings = self.current_settings();
        if let Some(path) = &self.settings_file
            && let Err(error) = settings::save(path, &settings)
        {
            eprintln!("{error}");
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
    }
}

impl App {
    /// One frame of the whole window.
    fn frame(&mut self, ui: &mut egui::Ui) {
        self.fill_start_grid(ui.ctx());
        self.tick_play(ui.input(|i| i.time));
        self.tick_snake(ui.ctx(), ui.input(|i| i.time));
        if self.game.as_ref().is_some_and(|game| !game.play.won()) {
            // The clock shows whole seconds.
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        // A refusal made while a build was watched is stale once it ends.
        if self.prompts.error.as_deref() == Some(text::locked()) && !self.build_watched() {
            self.prompts.error = None;
        }
        // Panels follow the maze: light ones around a light scheme, dark ones otherwise.
        let theme = if self.style.scheme.is_light() {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        };
        if ui.ctx().theme() != theme {
            ui.ctx().set_theme(theme);
        }
        let screen = ui.max_rect();
        let layout = Layout::of(screen.size());
        let narrow = layout == Layout::Portrait;
        look::dress(ui.ctx(), &self.style.scheme, layout.compact());
        self.style.keyboard_focus = ui.input(|input| {
            input
                .events
                .iter()
                .fold(self.style.keyboard_focus, |by_keyboard, event| match event {
                    egui::Event::Key {
                        key: egui::Key::Tab,
                        pressed: true,
                        ..
                    } => true,
                    egui::Event::PointerButton { pressed: true, .. } | egui::Event::Touch { .. } => false,
                    _ => by_keyboard,
                })
        });
        look::ring_focus(ui.ctx(), &self.style.scheme, self.style.keyboard_focus);
        self.take_dropped_file(ui.ctx());
        if let Some(size) = ui.input(|i| i.viewport().inner_rect.map(|rect| rect.size())) {
            self.settings.set_window([size.x, size.y]);
        }
        self.snapshot.pixels_per_point = ui.ctx().pixels_per_point();
        // Closing while recording stops the recording first, so it can be saved.
        if ui.input(|i| i.viewport().close_requested()) && self.recorder.is_busy() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.stop_recording();
        }
        if ui.input(|i| i.viewport().close_requested())
            && !self.prompts.close_confirmed
            && self.session.as_ref().is_some_and(|session| session.unsaved)
        {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.prompts.confirm = Some(Discard::Close);
        }
        // A GIF being written has no input to wake the window with.
        if self.prompts.notice.as_deref() == Some(text::writing_gif()) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Ok(saved) = self.snapshot.saved.1.try_recv() {
            match saved {
                Ok(path) => self.prompts.notice = Some(text::saved(&path)),
                Err(error) => self.prompts.error = Some(error),
            }
        }
        if self.prompts.confirm.is_none() && !self.recorder.asking_abort {
            self.recording_keys(ui);
            self.shortcuts(ui);
        }
        // Before the run moves, so a run that has just started waits through the lead-in.
        self.record(ui.ctx());

        let options = self.forms.solve.options();
        let frozen = self.frozen();
        let shown = self.effects_shown();
        let glide = self.snake_glide(ui.input(|i| i.time));
        if let Some(session) = &mut self.session {
            // A long pause between frames must not turn into a burst of steps.
            let elapsed = ui.input(|i| i.stable_dt).min(0.1);
            let before = session.view.steps;
            if session.is_running() && !session.is_paused() {
                session.view.watched += elapsed;
            }
            session.canvas.set_clocks(self.run_time, self.motion_time);
            // The passages step back a little on Snake, so the snake and its food stand out.
            session.canvas.set_dim(if self.tab == Tab::Snake { SNAKE_DIM } else { 0.0 });
            // On Snake the snake glides between cells rather than jumping.
            let glide = glide.filter(|_| !session.is_running());
            session.canvas.set_glide(glide);
            session.tick(self.forms.speed * elapsed, options);
            if let Some(race) = &mut self.race {
                race.set_clocks(self.run_time, self.motion_time);
                race.tick(self.forms.speed * elapsed, &session.selection);
            }
            let advance = effect_advance(frozen, elapsed, session.view.steps.saturating_sub(before), self.forms.speed);
            self.run_time += advance;
            // What moves keeps going while the run is paused.
            self.motion_time += elapsed;
            if frozen {
                let since = self.motion_time - *self.paused_at.get_or_insert(self.motion_time);
                // For a while after pausing, the newest cell keeps pulsing.
                if since < lighting::PAUSED_PULSE_SECONDS && shown.any() {
                    let (ripple, pop) = (shown.ripple, shown.along.pop);
                    if let Some(cell) = session.focus().filter(|_| session.is_running()) {
                        session.canvas.pulse_at(cell, ripple, pop);
                    }
                    if let Some(race) = &mut self.race {
                        race.pulse_heads(ripple, pop);
                    }
                }
            } else {
                self.paused_at = None;
            }
            // On Snake the light follows the snake's head; there is no band along a route.
            let snake = self
                .snake
                .run
                .as_ref()
                .filter(|_| self.tab == Tab::Snake && !session.is_running());
            let focus = if let Some(run) = snake {
                session.canvas.set_flow(&[]);
                (run.snake.moving() && shown.any()).then_some(run.snake.head())
            } else {
                session.follow_route();
                session.canvas.advance_flow(elapsed, self.forms.speed);
                session.focus().filter(|_| session.is_running() && shown.any())
            };
            self.fade.follow(focus, session.is_solving() || snake.is_some(), elapsed);
            if let Some(race) = &mut self.race {
                race.follow_lights(shown.any(), elapsed);
            }
        }

        self.style.narrow = narrow;
        self.style.layout = layout;
        egui::Panel::top("menu").show(ui, |ui| self.menu_bar(ui));
        if narrow {
            // The tabs and the main buttons sit at the very bottom, under the thumb; the settings
            // open over the maze.
            egui::Panel::bottom("sheet").resizable(false).show(ui, |ui| self.sheet(ui));
        } else if layout == Layout::Landscape {
            // A drawer at the side holds the tabs, the settings and the main buttons.
            egui::Panel::left("drawer")
                .default_size(SIDE_WIDTH)
                .resizable(false)
                .show(ui, |ui| self.drawer(ui));
        } else {
            let mut open = self.style.view_open;
            egui::Panel::right("view")
                .default_size(view_panel::VIEW_WIDTH)
                .size_range(200.0..=360.0)
                .resizable(!self.view_locked())
                .show_collapsible(ui, &mut open, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink(false)
                        .show(ui, |ui| self.view_sections(ui));
                });
            // Dragging the panel's edge can close it, or open it again.
            if open != self.style.view_open && !self.view_locked() {
                self.toggle_view();
            }
        }
        // Added after the view panel and before the side panel, the tool row and the bottom bar
        // reach the window's left edge, with the side panel between them.
        // On a phone on its side the tools share the top row with the menu.
        if layout != Layout::Landscape {
            egui::Panel::top("tool row").resizable(false).show(ui, |ui| {
                // A narrow screen keeps the row for the tools and has the tabs in its sheet.
                if self.style.narrow {
                    ui.horizontal(|ui| self.tool_strip(ui));
                } else {
                    ui.horizontal(|ui| {
                        self.tab_row(ui, false);
                        // The tool groups at the right end, pushed over by their width in the frame before.
                        let id = egui::Id::unique("tool groups width");
                        let width: f32 = ui.ctx().data(|data| data.get_temp(id)).unwrap_or(0.0);
                        ui.add_space((ui.available_width() - width).max(0.0));
                        let left = ui.cursor().min.x;
                        self.tool_strip(ui);
                        let used = ui.min_rect().right() - left;
                        if (used - width).abs() > 0.5 {
                            ui.ctx().data_mut(|data| data.insert_temp(id, used));
                            ui.ctx().request_repaint();
                        }
                    });
                }
            });
        }

        // The bottom bar's room is kept here, so that it reaches the window's left edge under the side
        // panel, but its controls are made after the side panel and the canvas, so the Tab key reaches
        // them in reading order: the tools, the side panel, the canvas, then the bar.
        let bar_height_id = egui::Id::unique("bottom bar height");
        let bar_height: f32 = ui
            .ctx()
            .data(|data| data.get_temp(bar_height_id))
            .unwrap_or(2.0 * ui.spacing().interact_size.y + ui.spacing().item_spacing.y);
        let mut bar = egui::Rect::NOTHING;
        egui::Panel::bottom("bottom")
            .resizable(false)
            .exact_size(bar_height + 2.0 * ui.spacing().window_margin.top as f32)
            .show(ui, |ui| bar = ui.max_rect());
        if layout == Layout::Desktop {
            egui::Panel::left("side")
                .default_size(SIDE_WIDTH)
                .resizable(!self.view_locked())
                .show(ui, |ui| self.side_panel(ui));
        }

        let (effects, light) = self.lighting();
        let view = canvas::View {
            perimeter: self.style.show_perimeter,
            seam_marks: self.style.seam_marks,
            thin_walls: self.style.thin_walls,
            walls_only: self.style.walls_only,
            draft: self.session.as_ref().is_some_and(|session| session.draft),
            wall_width: self.style.wall_width,
            painting: self.drags_cells(),
            locked: self.view_locked(),
            swipes: self.game.is_some() && self.style.layout.compact(),
            // The canvas keeps the video's margin only while the recorder is on.
            margin: self.recorder.on.then_some(self.recorder.settings.margin),
            effects,
            light,
            // The snake and its food stand in for the start and goal on Snake.
            pins: (self.tab != Tab::Snake)
                .then(|| self.session.as_ref().map(Session::pins))
                .flatten()
                .unwrap_or_default(),
        };
        let mut pointed = canvas::Pointed::default();
        let over = ui.available_rect_before_wrap();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| match &mut self.session {
                _ if self.race.is_some() => {
                    self.snapshot.area = ui.available_rect_before_wrap();
                    pointed = self.show_race(ui, &view);
                }
                Some(session) => {
                    self.snapshot.area = ui.available_rect_before_wrap();
                    pointed = session.canvas.show(ui, &view);
                }
                None => {
                    ui.painter()
                        .rect_filled(ui.max_rect(), 0.0, canvas::color(self.style.scheme.color_bg));
                    ui.centered_and_justified(|ui| ui.label(text::no_maze_yet()));
                }
            });
        let mut bar_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(bar)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        // The status row is filled after the canvas has reported the hovered cell.
        let status = Some(self.bottom_bar(&mut bar_ui, layout));
        let used = bar_ui.min_rect().height();
        if (used - bar_height).abs() > 0.5 {
            ui.ctx().data_mut(|data| data.insert_temp(bar_height_id, used));
            ui.ctx().request_repaint();
        }
        if narrow {
            self.sheet_settings(ui.ctx(), over);
        }

        for &angle in &pointed.swiped {
            self.play_swipe(angle);
        }
        if let Some(cell) = pointed.clicked
            && !view.painting
        {
            let shift = ui.input(|i| i.modifiers.shift);
            match self.tool {
                _ if self.tab == Tab::Snake => self.snake_click(cell),
                _ if self.game.is_some() => self.play_click(cell),
                Tool::Start => self.pick_end(cell, shift),
                Tool::Goal => self.pick_end(cell, true),
                _ => {}
            }
            ui.ctx().request_repaint();
        }

        // Holding F drags the source, or with Shift the destination, along with the pointer.
        if self.tab == Tab::Solve
            && self.game.is_none()
            && !ui.ctx().egui_wants_keyboard_input()
            && ui.input(|i| i.key_down(egui::Key::F))
            && let Some(cell) = pointed.hovered
        {
            let goal = ui.input(|i| i.modifiers.shift);
            if self.picked(goal).is_none_or(|node| (node.row, node.col) != cell) {
                self.pick_end(cell, goal);
                ui.ctx().request_repaint();
            }
        }

        if let Some(session) = &mut self.session
            && view.painting
        {
            let shift = ui.input(|i| i.modifiers.shift);
            if !pointed.painted.is_empty() {
                session.draw_by_hand();
            }
            for &(row, col) in &pointed.painted {
                let present = session.canvas.maze.data[row][col];
                if let Some((value, terrain)) = self.tool.paint(present, shift) {
                    session.paint((row, col), value, terrain);
                }
            }
            if pointed.stroke_cancelled {
                session.cancel_stroke();
            } else if pointed.stroke_ended {
                session.end_stroke();
            }
            if !pointed.painted.is_empty() {
                ui.ctx().request_repaint();
            }
        }

        self.recording_border(ui.ctx(), ui.visuals().panel_fill);
        self.windows(ui.ctx());
        self.confirm_dialog(ui.ctx());
        self.abort_dialog(ui.ctx());
        self.code_dialog(ui.ctx());

        if let Some(rect) = status {
            let stats = self.session.as_mut().and_then(Session::maze_stats);
            let difficulty = self.session.as_mut().and_then(Session::maze_difficulty);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                self.status_row(ui, pointed.hovered, stats, difficulty)
            });
        }
        if self.race.as_ref().is_some_and(|race| race.is_running() && !race.paused) {
            ui.ctx().request_repaint();
        }
        // While a run is paused the maze holds still: new frames only while something moves.
        let lit = view.light.is_some() || self.race.as_ref().is_some_and(Race::is_lit);
        let settling = self.session.as_ref().is_some_and(|session| session.canvas.is_settling());
        let moving = self.frozen() && self.moving(&view.effects);
        if (lit && (!self.frozen() || moving)) || settling || self.session.as_ref().is_some_and(Session::is_busy) {
            ui.ctx().request_repaint();
        }
    }
}

impl App {
    /// Whether something drawn moves on its own while a run is paused, with `effects`: a fade
    /// still coming in or going, the burst crossing, or what [`canvas::Canvas::is_moving`] counts.
    fn moving(&self, effects: &lighting::EffectOptions) -> bool {
        let motion = self.motion_time;
        let shown = effects.effects;
        let pulsing = (shown.torch || shown.ripple || shown.along.pop)
            && self.paused_at.is_some_and(|at| motion - at < lighting::PAUSED_PULSE_SECONDS);
        let fading = (0.0..1.0).contains(&self.fade.level) && self.fade.fading().is_some();
        let session = self.session.as_ref().is_some_and(|session| {
            session.canvas.is_moving(effects, motion) || session.view.finale.is_some_and(|f| f.running(motion))
        });
        pulsing || fading || session || self.race.as_ref().is_some_and(|race| race.is_moving(effects, motion))
    }

    /// How strongly the torch shows: it breathes for a while after a run is paused.
    fn breath(&self) -> f32 {
        self.paused_at.map_or(1.0, |at| lighting::paused_breath(self.motion_time - at))
    }

    /// Whether the run or the race on screen is paused, which stops the run's clock.
    fn frozen(&self) -> bool {
        let session = self
            .session
            .as_ref()
            .is_some_and(|session| session.is_running() && session.is_paused());
        let snake = self.snake_started() && self.snake.paused;
        session || snake || self.race.as_ref().is_some_and(|race| race.is_running() && race.paused)
    }
}

/// The effect mode at launch, with every effect still off: None, or Calm where the browser asks for
/// reduced motion, so that what the user switches on leaves out what moves.
fn launch_effects() -> lighting::EffectMode {
    if reduced_motion() {
        lighting::EffectMode::Calm
    } else {
        lighting::EffectMode::None
    }
}

/// Whether the browser asks for reduced motion (`prefers-reduced-motion: reduce`). eframe does not
/// pass the desktop's setting on, so the desktop app always answers no.
fn reduced_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
            .is_some_and(|query| query.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// How far the effects' clock moves this frame, in seconds: as long as the frame while a run goes
/// on or nothing runs, and while it is paused, a step's time for each step shown, at most a
/// frame's worth so that one slow step does not outlast the effects it starts.
fn effect_advance(frozen: bool, elapsed: f32, stepped: usize, speed: f32) -> f32 {
    if frozen { (stepped as f32 / speed.max(1.0)).min(0.1) } else { elapsed }
}

/// Tests reach the session through these: a test calls them only once a grid or maze is shown,
/// and fails at once, saying so, if none is.
#[cfg(test)]
impl App {
    fn session(&self) -> &Session {
        self.session
            .as_ref()
            .expect("a test shows a grid or maze before reading its session")
    }

    fn session_mut(&mut self) -> &mut Session {
        self.session
            .as_mut()
            .expect("a test shows a grid or maze before changing its session")
    }
}

#[cfg(test)]
mod tests;
