//! The `eframe` front end: open, create and solve mazes.

mod canvas;
mod capture;
pub(crate) mod effects;
mod fetch;
mod files;
mod forms;
#[cfg(test)]
mod frames;
mod history;
mod hit_grid;
mod launch;
mod lighting;
mod look;
mod map_form;
mod map_tune;
mod maze_code;
mod menus;
mod osm_form;
mod panels;
mod pickers;
mod presets;
mod race;
mod recorder;
mod recording;
mod session;
mod settings;
mod status;
mod themes;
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
    let options = Options {
        maze: None,
        scheme: None,
        launch: Launch::Open,
    };
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|_| Ok(Box::new(App::new(options, settings::load_stored())))),
        )
        .await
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
        Box::new(move |_| {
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
        crate::maze::UnitShape::Circular | crate::maze::UnitShape::Voronoi(_) | crate::maze::UnitShape::Penrose => {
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

/// The playback buttons' keys, which their tooltips give.
const KEY_PAUSE: &str = "Pause or resume (Space). Pausing holds the run; effects in motion finish or keep moving";
const KEY_BACK: &str = "Take back the latest step (,)";
const KEY_STEP: &str = "Advance a paused run by one step (.)";
const KEY_RESET: &str = "Stop and remove the run's traces (R)";

/// About how much wider the speed slider is than its track, with its value and name.
const SPEED_LABELS_WIDTH: f32 = 210.0;

/// The animation speed. In a wrapping row it starts a new line when the rest of this one is too
/// short, since a row only wraps a widget that does not fit as a whole.
fn speed_slider(ui: &mut egui::Ui, speed: &mut f32, compact: bool) {
    let needed = ui.spacing().slider_width + SPEED_LABELS_WIDTH;
    if ui.layout().main_wrap && ui.available_size_before_wrap().x < needed {
        ui.end_row();
    }
    let slider = egui::Slider::new(speed, 1.0..=20_000.0).logarithmic(true).integer();
    if compact {
        // The track takes what the buttons leave, beside its value while there is room for both.
        let room = ui.available_width();
        let valued = room >= SPEED_VALUE_WIDTH + 60.0;
        let track = if valued { room - SPEED_VALUE_WIDTH } else { room - 8.0 };
        ui.spacing_mut().slider_width = track.max(24.0);
        ui.add(slider.show_value(valued)).on_hover_text("Steps per second");
    } else {
        ui.add(slider.text("steps per second"));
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

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tab {
    Build,
    Solve,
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
    /// The settings Map last showed, or tried to: built, failed or declined.
    map_tried: Option<panels::GridKey>,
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
    /// Passages drawn as cells and walls as lines between them.
    thin_walls: bool,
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
        let theme_wanted = settings.theme.clone().filter(|_| options.scheme.is_none());
        let view_open = settings.view_panel.unwrap_or(false);
        let themes_open = settings.themes_open.unwrap_or(true);
        let theme = if options.scheme.is_some() { themes::CUSTOM } else { themes::DEFAULT };
        let scheme = options.scheme.clone().unwrap_or_default();
        let mut app = Self {
            tab: Tab::Build,
            session: None,
            race: None,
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
                map_tried: None,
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
                thin_walls: false,
                wall_width: crate::geometry::walls::WALL_WIDTH,
                // A phone's settings start folded, so the maze gets the screen.
                folded: true,
                view_open,
                sheet_view: false,
                sheet_video: false,
                themes_open,
                scroll_to_theme: true,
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
            if self.takes_map_picture(&path) {
                let read = std::fs::read(&path).map_err(|e| format!("could not read '{}': {e}", path.display()));
                self.take_map_picture(&path, read);
            } else {
                self.request(ctx, Discard::Load(path));
            }
        }
    }

    /// Whether a dropped file is a picture for the Map side of Build.
    fn takes_map_picture(&self, path: &Path) -> bool {
        let picture = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| ["png", "jpg", "jpeg", "webp"].contains(&extension.to_ascii_lowercase().as_str()));
        picture && self.tab == Tab::Build && self.forms.create.map.on && !self.build_watched()
    }

    /// Keeps Map's street maze in step with its picture and settings: whenever they differ from
    /// what was last shown or tried, it is made again, asking first if hand edits would be lost.
    /// Declining keeps the edited maze until the next change; a picture that cannot be read is not
    /// tried again until something changes. A run going on is let finish first.
    fn sync_map(&mut self, ctx: &egui::Context) {
        let map = &self.forms.create.map;
        // Leaving Map forgets a declined rebuild, so coming back always shows the map.
        if !map.on {
            self.forms.map_tried = None;
            return;
        }
        if !map.has_picture() || self.prompts.confirm.is_some() {
            return;
        }
        if self.session.as_ref().is_some_and(Session::is_running) {
            return;
        }
        let key = self.grid_key();
        // Shown already, or declined once.
        if self.forms.shown_grid.as_ref() == Some(&key) || self.forms.map_tried.as_ref() == Some(&key) {
            return;
        }
        self.forms.map_tried = Some(key);
        self.request_unless_replaceable(ctx, Discard::Resize);
    }

    /// Shows a dropped map picture, or why it could not be read.
    fn take_map_picture(&mut self, path: &Path, bytes: Result<Vec<u8>, String>) {
        let name = path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        match bytes.and_then(|bytes| self.forms.create.map.set_picture(&name, bytes)) {
            Ok(()) => {
                self.forms.create.fit_to_map(self.snapshot.area.size());
                self.prompts.error = None;
            }
            Err(error) => self.prompts.error = Some(error),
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
            if self.takes_map_picture(&path) {
                self.take_map_picture(&path, Ok(bytes));
                return;
            }
            if self.build_watched() {
                self.prompts.error = Some(panels::LOCKED.to_owned());
                return;
            }
            if self.session.as_ref().is_some_and(|session| session.unsaved) {
                self.prompts.error = Some("Save the current maze before dropping another.".to_owned());
                return;
            }
            match crate::file::parse_maze(&String::from_utf8_lossy(&bytes)) {
                Ok(maze) => self.show(path, maze),
                Err(error) => self.prompts.error = Some(format!("invalid maze file '{}': {error}", path.display())),
            }
        }
    }

    /// The effects to show this frame, and where their light is. While a run is watched every
    /// chosen effect follows its newest cell, Reveal, Frontier and Beacon only in a solve; once it has ended only Flow
    /// goes on, along the route found, for as long as the route shows.
    fn lighting(&self) -> (lighting::EffectOptions, Option<Light>) {
        let (time, motion, breath) = (self.run_time, self.motion_time, self.breath());
        let strength = self.style.effect_strength;
        let chosen = self.style.effects.shown();
        let Some(session) = &self.session else {
            return (Effects::default().options(strength), None);
        };
        let finale = session.view.finale.filter(|finale| chosen.ripple && finale.running(motion));
        let light = |cell, fade| Light {
            cell,
            time,
            motion,
            accent: look::accent(&self.style.scheme),
            background: canvas::color(self.style.scheme.color_bg),
            finale,
            fade,
            breath,
        };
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

    /// Asks for a maze file and opens it.
    #[cfg(not(target_arch = "wasm32"))]
    fn open_dialog(&mut self, ctx: &egui::Context) {
        let dialog = rfd::FileDialog::new()
            .add_filter("Maze", &["maze"])
            .set_directory(&self.library.folder);
        if let Some(path) = dialog.pick_file() {
            self.request(ctx, Discard::Load(path));
        }
    }

    /// Asks where to save the maze. The dialog itself confirms replacing a file.
    #[cfg(not(target_arch = "wasm32"))]
    fn save_dialog(&mut self) {
        let current = PathBuf::from(self.library.save_as.trim());
        let name = current
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let dialog = rfd::FileDialog::new()
            .add_filter("Maze", &["maze"])
            .set_directory(&self.library.folder)
            .set_file_name(name);
        if let Some(path) = dialog.save_file() {
            self.library.save_as = path.display().to_string();
            self.library.overwrite = Some(path);
            self.save();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn export_preset_dialog(&mut self) {
        let name = format!("{}.toml", self.library.preset_name.trim());
        let dialog = rfd::FileDialog::new().add_filter("Preset", &["toml"]).set_file_name(name);
        if let Some(path) = dialog.save_file() {
            let look = self.look();
            match presets::save_to(&path, &self.forms.create, &self.forms.solve, &look) {
                Ok(()) => self.prompts.notice = Some(format!("Exported {}", path.display())),
                Err(error) => self.prompts.error = Some(error),
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn import_preset_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter("Preset", &["toml"]).pick_file() {
            let read = presets::load_from(&path);
            self.apply_preset(read);
        }
    }

    fn list_files(&mut self) {
        match maze_files(Path::new(&self.library.folder)) {
            Ok(files) => {
                self.library.files = files;
                self.prompts.error = None;
            }
            Err(error) => {
                self.library.files.clear();
                self.prompts.error = Some(error);
            }
        }
    }

    fn show(&mut self, path: PathBuf, maze: Maze) {
        self.stop_recording();
        self.library.save_as = path.display().to_string();
        self.session = Some(Session::open(path, maze, &self.style.scheme));
        self.forms.shown_grid = None;
        self.race = None;
        self.library.overwrite = None;
        self.prompts.error = None;
        // An opened maze is there to be solved.
        self.tab = Tab::Solve;
        self.enter_tab();
    }

    /// Shows the maze at `path`; on failure the current one stays.
    fn load(&mut self, path: PathBuf) {
        match load_maze_from_file(&path) {
            Ok(maze) => self.show(path, maze),
            Err(error) => self.prompts.error = Some(error),
        }
    }

    /// Shows a built-in sample. Saving it asks where, starting in the listed folder.
    fn open_sample(&mut self, name: &str) {
        let Some(text) = crate::samples::text(Path::new(name)) else { return };
        match crate::file::parse_maze(text) {
            Ok(maze) => {
                self.show(PathBuf::from(name), maze);
                self.library.save_as = Path::new(&self.library.folder).join(name).display().to_string();
            }
            Err(error) => self.prompts.error = Some(format!("invalid sample '{name}': {error}")),
        }
    }

    /// Carries out `action`, first asking if it would lose unsaved changes.
    fn request(&mut self, ctx: &egui::Context, action: Discard) {
        if self.refused_while_watched(&action) {
            return;
        }
        if self.session.as_ref().is_some_and(|session| session.unsaved) {
            self.prompts.confirm = Some(action);
        } else {
            self.perform(ctx, action);
        }
    }

    /// Whether `action` would change the maze or its settings while a build is watched, saying so if it would.
    fn refused_while_watched(&mut self, action: &Discard) -> bool {
        let refused = self.build_watched() && !matches!(action, Discard::Close);
        if refused {
            self.prompts.error = Some(panels::LOCKED.to_owned());
        }
        refused
    }

    fn perform(&mut self, ctx: &egui::Context, action: Discard) {
        if self.refused_while_watched(&action) {
            return;
        }
        self.prompts.notice = None;
        match action {
            Discard::Load(path) => self.load(path),
            Discard::Sample(name) => self.open_sample(name),
            Discard::Resize => {
                self.new_grid();
            }
            Discard::Generate(animate) => self.generate_maze(animate),
            Discard::Code(code) => self.make_from_code(&code),
            Discard::Close => {
                self.prompts.close_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(action) = self.prompts.confirm.clone() else { return };
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("discard")).show(ctx, |ui| {
            ui.label("This maze has unsaved changes.");
            ui.horizontal(|ui| {
                if ui.button("Discard them").clicked() {
                    answer = Some(true);
                }
                if ui.button("Cancel").clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() {
            answer = answer.or(Some(false));
        }
        if let Some(discard) = answer {
            self.prompts.confirm = None;
            if discard {
                self.perform(ctx, action);
            }
        }
    }

    /// Whether `path` may be written; an existing other file needs a second request.
    fn may_write(&mut self, path: &Path, own: bool) -> bool {
        if path.exists() && !own && self.library.overwrite.as_deref() != Some(path) {
            self.prompts.error = Some(format!("'{}' exists. Press again to overwrite it.", path.display()));
            self.library.overwrite = Some(path.to_owned());
            return false;
        }
        self.library.overwrite = None;
        self.prompts.error = None;
        true
    }

    fn export_svg(&mut self) {
        let path = PathBuf::from(self.library.save_as.trim()).with_extension("svg");
        if self.session.is_none() || !self.may_write(&path, false) {
            return;
        }
        let Some(session) = &self.session else { return };
        let look = crate::svg::Look {
            zoom: 1.0,
            perimeter: self.style.show_perimeter,
            thin_walls: self.style.thin_walls,
            wall_width: self.style.wall_width,
        };
        let svg = to_svg(&session.canvas.maze, &self.style.scheme, look, session.route(), &session.view.heat);
        match write_bytes(&path, svg.as_bytes()) {
            Ok(()) => self.prompts.notice = Some(format!("Exported {}", path.display())),
            Err(error) => self.prompts.error = Some(format!("could not write '{}': {error}", path.display())),
        }
    }

    /// Writes the picked solve, or the race on screen, as an animated GIF next to the maze, on a
    /// background thread.
    fn export_gif(&mut self) {
        let path = PathBuf::from(self.library.save_as.trim()).with_extension("gif");
        let Some((maze, (source, destination))) = self
            .session
            .as_ref()
            .and_then(|s| Some((s.canvas.maze.clone(), s.selection.endpoints()?)))
        else {
            return;
        };
        if !self.may_write(&path, false) {
            return;
        }
        let (scheme, perimeter) = (self.style.scheme.clone(), self.style.show_perimeter);
        let (thin_walls, wall_width) = (self.style.thin_walls, self.style.wall_width);
        let lanes = self.race.as_ref().map(Race::lane_options);
        let (options, done) = (self.forms.solve.options(), self.snapshot.saved.0.clone());
        let effects = self.gif_effects();
        self.prompts.notice = Some("Writing the GIF…".to_owned());
        in_background(move || {
            let columns = animation::columns(lanes.as_ref().map_or(1, Vec::len));
            let style = animation::Style {
                scheme: &scheme,
                // Lanes side by side share the width one maze would have.
                zoom: (gif_zoom(&maze) / columns as f32).max(0.1),
                perimeter,
                thin_walls,
                wall_width,
                frames: 200,
                effects,
            };
            let written = match &lanes {
                Some(lanes) => animation::race_gif(&path, &maze, source, destination, lanes, &style),
                None => animation::solve_gif(&path, &maze, source, destination, &options, &style),
            };
            let _ = done.send(written.map(|()| path));
        });
    }

    /// Writes how the maze on screen was made as an animated GIF next to the maze, on a background
    /// thread, by making it again from the same grid, picks and seed.
    pub(super) fn export_generation_gif(&mut self) {
        let path = PathBuf::from(self.library.save_as.trim()).with_extension("gif");
        let Some((recipe, maze, selection)) = self
            .session
            .as_ref()
            .and_then(|s| Some((s.recipe.clone()?, s.canvas.maze.clone(), s.selection.clone())))
        else {
            return;
        };
        if !self.may_write(&path, false) {
            return;
        }
        let (scheme, perimeter) = (self.style.scheme.clone(), self.style.show_perimeter);
        let done = self.snapshot.saved.0.clone();
        self.prompts.notice = Some("Writing the GIF…".to_owned());
        in_background(move || {
            let style = animation::Style {
                scheme: &scheme,
                zoom: gif_zoom(&maze),
                perimeter,
                thin_walls: false,
                wall_width: 0.0,
                frames: 200,
                effects: animation::GifEffects::default(),
            };
            let ends = (selection.sources.as_slice(), selection.destination);
            let written =
                animation::generation_gif(&path, &recipe.blank, &recipe.selection, recipe.options, ends, &style);
            let _ = done.send(written.map(|()| path));
        });
    }

    /// The effects a GIF draws, from those chosen.
    fn gif_effects(&self) -> animation::GifEffects {
        let names = self.style.effects.names();
        animation::GifEffects::from_names(&names, self.style.effect_strength, &self.style.scheme)
    }

    fn save_image(&self, ctx: &egui::Context) {
        let Some(session) = &self.session else { return };
        let millis = web_time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_millis());
        let maze = &session.canvas.maze;
        let name = format!("maze_{millis}_{}_{}.png", maze.rows(), maze.cols());
        capture::save_png(ctx, self.snapshot.area, PathBuf::from(name), self.snapshot.saved.0.clone());
    }

    /// Lays the blank grid shown at start out to fill the canvas, as **Fill** does, once the
    /// canvas's size is known, unless something else is shown by then.
    fn fill_start_grid(&mut self, ctx: &egui::Context) {
        if self.fill_at_start.is_none() {
            return;
        }
        // The first frames may still be laying the panels out; wait for the canvas to settle,
        // drawing again until it has, since nothing else may ask for another frame.
        let area = self.snapshot.area;
        if !area.is_positive() || self.start_area.replace(area) != Some(area) {
            ctx.request_repaint();
            return;
        }
        let start = self.fill_at_start.take();
        // Still the untouched grid from the start.
        if self.forms.shown_grid != start || start != Some(self.grid_key()) || self.race.is_some() {
            return;
        }
        let create = &self.forms.create;
        let (mut rows, mut cols) = (create.rows, create.cols);
        // A phone starts with fewer, larger cells, big enough to tap.
        if self.style.layout.compact() {
            let most = (area.width() / PHONE_CELL) * (area.height() / PHONE_CELL);
            let shrink = (most / (rows * cols) as f32).sqrt().min(1.0);
            rows = ((rows as f32 * shrink).round() as usize).max(2);
            cols = ((cols as f32 * shrink).round() as usize).max(2);
        }
        if let Some((rows, cols)) = forms::filling(create.shape, rows, cols, area.size())
            && (rows, cols) != (create.rows, create.cols)
        {
            (self.forms.create.rows, self.forms.create.cols) = (rows, cols);
            self.new_grid();
        }
    }

    /// Shows a blank grid from the Build settings. Returns whether it could.
    fn new_grid(&mut self) -> bool {
        let (shape, rows, cols) = (self.forms.create.shape, self.forms.create.rows, self.forms.create.cols);
        let map = &self.forms.create.map;
        let from_map = map.on || map.outlines();
        let mask = if from_map { Ok(None) } else { self.forms.create.mask_image() };
        let session = match mask {
            _ if from_map => map
                .grid(shape, rows, cols)
                .map(|made| Session::mapped(made, map.streets(), &self.style.scheme)),
            Ok(None) => Ok(Session::blank(shape, rows, cols, &self.style.scheme)),
            Ok(Some(mask)) => Session::masked(shape, rows, cols, &mask, &self.style.scheme),
            Err(error) => Err(error),
        };
        let session = match session {
            Ok(session) => session,
            Err(error) => {
                self.prompts.error = Some(error);
                return false;
            }
        };
        let name = format!("maze_{rows}_{cols}_{shape}.maze");
        self.library.save_as = Path::new(&self.library.folder).join(name).display().to_string();
        self.session = Some(session);
        self.forms.shown_grid = Some(self.grid_key());
        self.race = None;
        self.library.overwrite = None;
        self.prompts.error = None;
        true
    }

    fn save(&mut self) {
        let path = PathBuf::from(self.library.save_as.trim());
        let own = self
            .session
            .as_ref()
            .is_some_and(|session| session.path.as_ref() == Some(&path));
        if self.session.is_none() || !self.may_write(&path, own) {
            return;
        }
        let Some(session) = &mut self.session else { return };
        match session.save(&path) {
            Ok(()) => {
                self.prompts.notice = Some(format!("Saved {}", path.display()));
                self.list_files();
            }
            Err(error) => self.prompts.error = Some(error),
        }
    }

    fn set_theme(&mut self, name: &str) {
        let scheme = if name == themes::CUSTOM {
            self.style.custom.clone()
        } else {
            themes::bundled(name)
        };
        let Some(scheme) = scheme else { return };
        if let Some(session) = &mut self.session {
            session.canvas.set_scheme(&scheme);
        }
        if let Some(race) = &mut self.race {
            race.set_scheme(&scheme);
        }
        self.style.scheme = scheme;
        self.style.theme = name.to_owned();
        self.style.scroll_to_theme = true;
        // A browser never closes the app, so it keeps the theme as soon as it changes.
        #[cfg(target_arch = "wasm32")]
        if let Err(error) = settings::store(&self.current_settings()) {
            self.prompts.error = Some(error);
        }
    }

    fn save_preset(&mut self) {
        let Some(folder) = presets::folder() else {
            self.prompts.error = Some("No configuration folder is available for presets.".to_owned());
            return;
        };
        let look = self.look();
        let name = self.library.preset_name.trim();
        match presets::save(&folder, name, &self.forms.create, &self.forms.solve, &look) {
            Ok(()) => {
                self.library.presets = presets::list(&folder);
                self.prompts.error = None;
            }
            Err(error) => self.prompts.error = Some(error),
        }
    }

    fn look(&self) -> Look {
        Look {
            theme: self.style.theme.clone(),
            effects: self.style.effects,
            effect_strength: self.style.effect_strength,
            speed: self.forms.speed,
            perimeter: self.style.show_perimeter,
            thin_walls: self.style.thin_walls,
            wall_width: self.style.wall_width,
        }
    }

    fn load_preset(&mut self, name: &str) {
        let Some(folder) = presets::folder() else { return };
        if self.apply_preset(presets::load(&folder, name)) {
            self.library.preset_name = name.to_owned();
        }
    }

    fn apply_preset(&mut self, read: Result<(CreateForm, SolveForm, Look), String>) -> bool {
        if self.build_watched() {
            self.prompts.error = Some(panels::LOCKED.to_owned());
            return false;
        }
        match read {
            Ok((create, solve, look)) => {
                self.forms.create = create;
                self.forms.solve = solve;
                self.set_theme(&look.theme);
                self.style.effects = look.effects;
                self.style.effects_mode = lighting::EffectMode::of(&look.effects);
                self.style.effect_strength = look.effect_strength;
                self.forms.speed = look.speed;
                self.style.show_perimeter = look.perimeter;
                self.style.thin_walls = look.thin_walls;
                self.style.wall_width = look.wall_width;
                self.prompts.error = None;
                true
            }
            Err(error) => {
                self.prompts.error = Some(error);
                false
            }
        }
    }

    fn shortcuts(&mut self, ui: &egui::Ui) {
        // Keys typed into a text field are not shortcuts.
        if ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        let pressed = |key| ui.input(|i| i.key_pressed(key) && i.modifiers.is_none());
        let command = |key| ui.input(|i| i.key_pressed(key) && i.modifiers.command);
        if command(egui::Key::I) {
            self.save_image(ui.ctx());
        }
        if command(egui::Key::S) && self.session.as_ref().is_some_and(|s| !s.draft && !s.is_running()) {
            self.save_or_ask();
        }
        for (tool, _, key) in self.tools() {
            if pressed(key) {
                self.tool = tool;
            }
        }
        if pressed(egui::Key::V) {
            self.toggle_view();
        }
        // While a race is shown, the playback keys act on it.
        if let Some(race) = &mut self.race {
            let running = race.is_running();
            if pressed(egui::Key::Space) && running {
                race.paused = !race.paused;
            } else if pressed(egui::Key::Space) {
                self.watch_solve();
            }
            if pressed(egui::Key::R) {
                self.resolve();
                self.stop_recording();
            }
            if pressed(egui::Key::Num0) && !self.view_locked() {
                race_fit(self.race.as_mut());
            }
            return;
        }
        // Space watches, even before there is a maze.
        if pressed(egui::Key::Space) && !self.session.as_ref().is_some_and(Session::is_running) {
            match self.tab {
                Tab::Build if self.forms.create.map.on => {}
                Tab::Build if self.build_refusal().is_none() => {
                    self.request_unless_replaceable(ui.ctx(), Discard::Generate(true));
                }
                Tab::Build => {}
                Tab::Solve => self.watch_solve(),
            }
            return;
        }
        let redo = ui.input(|i| i.modifiers.shift);
        let locked = self.view_locked();
        // The lead-in holds the run; stepping would start it early.
        let held = matches!(self.recorder.phase(), recorder::Phase::LeadIn(_));
        if pressed(egui::Key::R) {
            self.stop_recording();
        }
        let Some(session) = &mut self.session else { return };
        if command(egui::Key::Z) {
            if redo {
                session.redo();
            } else {
                session.undo();
            }
        }
        if pressed(egui::Key::Num0) && !locked {
            session.canvas.fit();
        }
        if pressed(egui::Key::R) {
            session.stop();
        }
        if pressed(egui::Key::Period) && !held {
            session.step();
        }
        if pressed(egui::Key::Comma) && !held {
            session.step_back();
        }
        if pressed(egui::Key::Space) {
            session.toggle_pause();
        }
    }

    /// Builds or drops the overlay to match the choice on Solve.
    fn sync_overlay(&mut self) {
        let (Some(race), Some(session)) = (&mut self.race, &self.session) else {
            return;
        };
        race.set_overlay(self.forms.overlay, &session.selection, &self.style.scheme);
    }

    /// A strip naming what is shown below it, so the name never covers the maze.
    fn lane_title(&self, ui: &mut egui::Ui, width: f32, title: &str) {
        let background = canvas::color(self.style.scheme.color_bg);
        ui.spacing_mut().item_spacing.y = 0.0;
        let strip = ui.allocate_space(egui::vec2(width, LANE_TITLE_HEIGHT)).1;
        ui.painter().rect_filled(strip, 0.0, background);
        ui.painter().text(
            strip.left_center() + egui::vec2(6.0, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(16.0),
            canvas::contrast(background),
        );
    }

    /// A race lane's own light, around its solver's newest cell, as the session's view gives it.
    fn lane_view(&self, lane: &race::Lane, view: &canvas::View) -> canvas::View {
        // Frontier would cost each lane its own search for open ground every frame.
        let effects = self.style.effects.shown().without_frontier();
        let light = lane.fade.fading().map(|cell| Light {
            cell,
            time: self.run_time,
            motion: self.motion_time,
            accent: look::accent(&self.style.scheme),
            background: canvas::color(self.style.scheme.color_bg),
            finale: None,
            fade: lane.fade.level,
            breath: self.breath(),
        });
        canvas::View {
            effects: effects.options(self.style.effect_strength),
            light,
            ..view.clone()
        }
    }

    /// The lanes of a race in a grid whose shape shows each lane's maze largest, so they stack on a
    /// tall canvas and sit side by side on a wide one; or the overlay of two of them.
    fn show_race(&mut self, ui: &mut egui::Ui, view: &canvas::View) -> canvas::Pointed {
        self.sync_overlay();
        let mut pointed = canvas::Pointed::default();
        let Some(mut race) = self.race.take() else { return pointed };
        if let Some(overlay) = &mut race.overlay {
            let title =
                format!("{} and {}", race.lanes[0].contender.title(), race.lanes[overlay.with].contender.title());
            let width = ui.available_width();
            self.lane_title(ui, width, &title);
            pointed = overlay.canvas.show(ui, view);
            self.race = Some(race);
            return pointed;
        }
        let area = ui.available_rect_before_wrap();
        let world = race.lanes.first().map_or(egui::Vec2::splat(1.0), |lane| lane.canvas.extent());
        let columns = lane_columns(race.lanes.len(), area.size(), world);
        let rows = race.lanes.len().div_ceil(columns);
        let size = egui::vec2(area.width() / columns as f32, area.height() / rows as f32);
        for (index, lane) in race.lanes.iter_mut().enumerate() {
            let corner = area.min + egui::vec2((index % columns) as f32, (index / columns) as f32) * size;
            let cell = egui::Rect::from_min_size(corner, size).shrink(2.0);
            let builder = egui::UiBuilder::new().max_rect(cell).id_salt(("lane", index));
            ui.scope_builder(builder, |ui| {
                self.lane_title(ui, cell.width(), &lane.contender.title());
                // The lanes share one maze, so a cell picked in any of them counts.
                let view = self.lane_view(lane, view);
                let here = lane.canvas.show(ui, &view);
                pointed.clicked = pointed.clicked.or(here.clicked);
                pointed.hovered = pointed.hovered.or(here.hovered);
            });
        }
        self.race = Some(race);
        pointed
    }

    /// Whether the primary button acts on cells instead of panning.
    fn drags_cells(&self) -> bool {
        self.tool.edits() && !self.build_watched()
    }

    /// Pause, step, reset and speed, then the step count and any message. Wraps onto more lines
    /// when the window is narrow.
    /// The playback row, and the room under it for the status row, which is filled later.
    fn bottom_rows(&mut self, ui: &mut egui::Ui) -> egui::Rect {
        self.playback(ui);
        let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
        ui.allocate_space(size).1
    }

    fn playback(&mut self, ui: &mut egui::Ui) {
        let compact = self.style.layout.compact();
        // The row ends with the hint, the short one for taps on a phone, where the status row shows
        // it for a while instead.
        let hint = self.hint(compact);
        if compact {
            let now = ui.input(|i| i.time);
            if self.style.hint.0 != hint {
                self.style.hint = (hint.to_owned(), now);
            }
            let left = HINT_SECONDS - (now - self.style.hint.1);
            if left > 0.0 {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
        let hint = (!compact).then_some(hint);
        // A phone's buttons are symbols, so the row fits one line.
        let press = |ui: &mut egui::Ui, wide: &str, icon: look::Icon, enabled: bool| {
            if compact {
                look::icon_button(ui, icon, enabled)
            } else {
                ui.add_enabled(enabled, egui::Button::new(wide))
            }
        };
        // The lead-in holds the run, so its playback waits too.
        let held = matches!(self.recorder.phase(), recorder::Phase::LeadIn(_));
        let mut reset = false;
        let row = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
            if compact {
                // One height whatever the row holds, so the maze, and a video's frame, never move.
                let size = egui::vec2(ui.available_width(), PHONE_ROW);
                let layout = egui::Layout::left_to_right(egui::Align::Center);
                ui.allocate_ui_with_layout(size, layout, |ui| {
                    ui.set_min_height(PHONE_ROW);
                    add(ui);
                });
            } else {
                ui.horizontal_wrapped(|ui| add(ui));
            }
        };
        row(ui, &mut |ui| {
            self.recorder_controls(ui);
            if let Some(race) = &mut self.race {
                let pause = if race.paused {
                    ("Resume", look::Icon::Play)
                } else {
                    ("Pause", look::Icon::Pause)
                };
                if press(ui, pause.0, pause.1, race.is_running() && !held)
                    .on_hover_text(KEY_PAUSE)
                    .on_disabled_hover_text(KEY_PAUSE)
                    .clicked()
                {
                    race.paused = !race.paused;
                }
                let pressed = press(ui, "Reset", look::Icon::Reset, true).on_hover_text(KEY_RESET).clicked();
                speed_slider(ui, &mut self.forms.speed, compact);
                if pressed {
                    reset = true;
                    self.resolve();
                }
                hint_ui(ui, hint);
                return;
            }
            let Some(session) = &mut self.session else {
                hint_ui(ui, hint);
                return;
            };
            let running = session.is_running();
            let pause = if session.is_paused() {
                ("Resume", look::Icon::Play)
            } else {
                ("Pause", look::Icon::Pause)
            };
            if press(ui, pause.0, pause.1, running && !held)
                .on_hover_text(KEY_PAUSE)
                .on_disabled_hover_text(KEY_PAUSE)
                .clicked()
            {
                session.toggle_pause();
            }
            // A phone recording needs the room for Stop, Abort and the time.
            let recording = compact && self.recorder.is_recording();
            let stepping = running && session.is_paused() && !held;
            if recording {
                return;
            }
            let back = press(ui, "< Back", look::Icon::Back, session.can_step_back() && !held);
            if back.on_hover_text(KEY_BACK).on_disabled_hover_text(KEY_BACK).clicked() {
                session.step_back();
            }
            let step = press(ui, "Step >", look::Icon::Step, stepping);
            if step.on_hover_text(KEY_STEP).on_disabled_hover_text(KEY_STEP).clicked() {
                session.step();
                ui.ctx().request_repaint();
            }
            if press(ui, "Reset", look::Icon::Reset, true).on_hover_text(KEY_RESET).clicked() {
                session.stop();
                reset = true;
            }
            speed_slider(ui, &mut self.forms.speed, compact);
            if compact {
                return;
            }
            if session.view.steps > 0 {
                ui.weak(status::clock(session.view.watched))
                    .on_hover_text("How long the run has been watched, pauses left out");
            }
            if let Some(message) = &session.message {
                ui.label(message);
            }
            hint_ui(ui, hint);
        });
        // Reset ends a recording as Stop does.
        if reset {
            self.stop_recording();
        }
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
        // A refusal made while a build was watched is stale once it ends.
        if self.prompts.error.as_deref() == Some(panels::LOCKED) && !self.build_watched() {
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
        self.take_dropped_file(ui.ctx());
        self.sync_map(ui.ctx());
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
        if self.prompts.notice.as_deref() == Some("Writing the GIF…") {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Ok(saved) = self.snapshot.saved.1.try_recv() {
            match saved {
                Ok(path) => self.prompts.notice = Some(format!("Saved {}", path.display())),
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
        if let Some(session) = &mut self.session {
            // A long pause between frames must not turn into a burst of steps.
            let elapsed = ui.input(|i| i.stable_dt).min(0.1);
            let before = session.view.steps;
            if session.is_running() && !session.is_paused() {
                session.view.watched += elapsed;
            }
            session.canvas.set_clocks(self.run_time, self.motion_time);
            session.tick(self.forms.speed * elapsed, options);
            if let Some(race) = &mut self.race {
                race.set_clocks(self.run_time, self.motion_time);
                race.tick(self.forms.speed * elapsed, &session.selection);
            }
            let advance = effect_advance(frozen, elapsed, session.view.steps.saturating_sub(before), self.forms.speed);
            self.run_time += advance;
            // What moves keeps going while the run is paused.
            self.motion_time += elapsed;
            let shown = self.style.effects.shown();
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
            session.follow_route();
            session.canvas.advance_flow(elapsed, self.forms.speed);
            let focus = session.focus().filter(|_| session.is_running() && shown.any());
            self.fade.follow(focus, session.is_solving(), elapsed);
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

        // The status row is filled after the canvas has reported the hovered cell.
        let mut status = None;
        egui::Panel::bottom("bottom").show(ui, |ui| {
            if layout.compact() {
                status = Some(self.bottom_rows(ui));
                return;
            }
            // The main buttons at the left end, as wide as the side panel, beside the playback
            // and status rows.
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(SIDE_WIDTH - 16.0, 2.0 * ui.spacing().interact_size.y),
                    egui::Layout::top_down(egui::Align::Min).with_main_align(egui::Align::Center),
                    |ui| self.tab_actions(ui),
                );
                ui.separator();
                status = Some(ui.vertical(|ui| self.bottom_rows(ui)).inner);
            });
        });
        if layout == Layout::Desktop {
            egui::Panel::left("side")
                .default_size(SIDE_WIDTH)
                .resizable(!self.view_locked())
                .show(ui, |ui| self.side_panel(ui));
        }

        let (effects, light) = self.lighting();
        // The picture goes only over the maze made from it, not a file opened since.
        let mapped = self.race.is_none() && self.forms.shown_grid == Some(self.grid_key());
        let under = if mapped { self.forms.create.map.under_texture(ui.ctx()) } else { None };
        let view = canvas::View {
            under,
            perimeter: self.style.show_perimeter,
            thin_walls: self.style.thin_walls,
            wall_width: self.style.wall_width,
            painting: self.drags_cells(),
            locked: self.view_locked(),
            // The canvas keeps the video's margin only while the recorder is on.
            margin: self.recorder.on.then_some(self.recorder.settings.margin),
            effects,
            light,
            pins: self.session.as_ref().map(Session::pins).unwrap_or_default(),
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
                    ui.centered_and_justified(|ui| ui.label("No maze yet."));
                }
            });
        if narrow {
            self.sheet_settings(ui.ctx(), over);
        }

        if let Some(cell) = pointed.clicked
            && !view.painting
        {
            let shift = ui.input(|i| i.modifiers.shift);
            match self.tool {
                Tool::Start => self.pick_end(cell, shift),
                Tool::Goal => self.pick_end(cell, true),
                _ => {}
            }
            ui.ctx().request_repaint();
        }

        // Holding F drags the source, or with Shift the destination, along with the pointer.
        if self.tab == Tab::Solve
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
        let (rows, cols) = (self.forms.create.rows, self.forms.create.cols);
        self.forms.create.map.tune_ui(ui.ctx(), &self.style.scheme, rows, cols);
        self.abort_dialog(ui.ctx());
        self.code_dialog(ui.ctx());

        if let Some(rect) = status {
            let stats = self.session.as_mut().and_then(Session::maze_stats);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| self.status_row(ui, pointed.hovered, stats));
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
        session || self.race.as_ref().is_some_and(|race| race.is_running() && race.paused)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::SolverKind;
    use crate::maze::OPEN;
    use clap::ValueEnum;

    fn app() -> App {
        let options = Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        };
        App::new(options, settings::Settings::default())
    }

    #[test]
    fn the_folder_and_theme_are_remembered() {
        let folder = std::env::temp_dir().display().to_string();
        let remembered = settings::Settings {
            folder: Some(folder.clone()),
            theme: Some("parchment-night".to_owned()),
            view_panel: Some(true),
            themes_open: Some(false),
            ..Default::default()
        };
        let options = Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        };
        let mut app = App::new(options, remembered.clone());
        assert_eq!((app.library.folder.as_str(), app.style.theme.as_str()), (folder.as_str(), "parchment-night"));
        assert!(!app.style.themes_open);
        assert_eq!(app.current_settings(), remembered);
        app.set_theme("sage-night");
        assert_eq!(app.current_settings().theme.as_deref(), Some("sage-night"));
        // A theme no longer bundled leaves the current one in place.
        app.set_theme("rose-day");
        assert_eq!(app.current_settings().theme.as_deref(), Some("sage-night"));

        let given = Options {
            maze: None,
            scheme: Some(ColorScheme::default()),
            launch: Launch::Open,
        };
        assert_eq!(App::new(given, remembered).style.theme, themes::CUSTOM);
    }

    /// Lays out every panel once, without a window.
    fn draw(app: &mut App) {
        for tab in [Tab::Build, Tab::Solve] {
            app.tab = tab;
            egui::__run_test_ui(|ui| {
                app.menu_bar(ui);
                app.tool_strip(ui);
                app.sheet(ui);
                app.windows(ui.ctx());
                app.side_panel(ui);
                app.playback(ui);
                app.status_row(ui, Some((0, 0)), None);
                app.shortcuts(ui);
            });
        }
    }

    /// Makes a maze from Build's settings and returns its code and cells.
    fn made(app: &mut App) -> (String, Vec<Vec<i8>>) {
        app.generate_maze(false);
        let code = app.maze_code().expect("a plain grid has a code").to_owned();
        (code, app.session.as_ref().unwrap().canvas.maze.data.clone())
    }

    #[test]
    fn a_maze_code_makes_the_same_maze_again_in_another_app() {
        let cases: [fn(&mut forms::CreateForm); 4] = [
            |form| (form.shape, form.rows, form.cols) = (crate::maze::UnitShape::Square, 15, 21),
            |form| {
                (form.shape, form.rows, form.cols) = (crate::maze::UnitShape::Voronoi(42), 12, 16);
                form.generator = crate::engine::GeneratorKind::AStar;
                form.heuristic = crate::cli::ArgHeuristic::Manhattan;
                form.jumble = 7;
            },
            |form| {
                (form.shape, form.rows, form.cols) = (crate::maze::UnitShape::Hexagon, 13, 17);
                (form.braid, form.terrain) = (30, 20);
            },
            |form| {
                (form.shape, form.rows, form.cols) = (crate::maze::UnitShape::Square, 11, 11);
                form.generator = crate::engine::GeneratorKind::Prim;
                form.alternates = 2;
            },
        ];
        for (index, set) in cases.into_iter().enumerate() {
            let mut first = app();
            set(&mut first.forms.create);
            first.new_grid();
            let session = first.session.as_mut().unwrap();
            if index == 1 {
                // A* heads for a goal: the first and last cells of the layout.
                let canvas = &session.canvas;
                let (rows, cols) = (canvas.maze.rows(), canvas.maze.cols());
                let cells: Vec<_> = (0..rows)
                    .flat_map(|row| (0..cols).map(move |col| (row, col)))
                    .filter(|&(row, col)| canvas.node(row, col).is_some())
                    .collect();
                session.pick_for_generation(cells[0], false);
                session.pick_for_generation(cells[cells.len() - 1], true);
            }
            if index == 3 {
                // Picked ends, two starts and a goal, go into the code.
                session.pick_for_generation((1, 1), false);
                session.pick_for_generation((9, 1), false);
                session.pick_for_generation((5, 9), true);
            }
            let (code, cells) = made(&mut first);
            let mut second = app();
            second.forms.create.keep_seed = true;
            second.make_from_code(&maze_code::decode(&code).unwrap());
            assert_eq!(second.maze_code(), Some(code.as_str()), "case {index}");
            assert_eq!(second.session.as_ref().unwrap().canvas.maze.data, cells, "case {index}: {code}");
            assert!(second.forms.create.keep_seed, "the user's Keep stays");
        }
    }

    #[test]
    fn every_shape_makes_the_same_maze_and_start_again_from_its_code() {
        // Triangles, herringbone and others lay out more rows or columns than asked for.
        for shape in crate::maze::UnitShape::ALL {
            let mut first = app();
            (first.forms.create.shape, first.forms.create.rows, first.forms.create.cols) = (shape, 12, 14);
            first.new_grid();
            first.generate_maze(false);
            let code = first.maze_code().expect("a plain grid has a code").to_owned();
            let mut second = app();
            second.make_from_code(&maze_code::decode(&code).unwrap());
            let (one, two) = (first.session.unwrap(), second.session.unwrap());
            assert_eq!(two.selection.sources, one.selection.sources, "{code}");
            assert!(two.canvas.maze.data == one.canvas.maze.data, "{code}");
        }
    }

    #[test]
    fn a_maze_with_an_outline_or_hand_drawn_walls_has_no_code() {
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.new_grid();
        let session = app.session.as_mut().unwrap();
        let cell = session.canvas.maze.data[4][4];
        session.canvas.maze.data[4][4] = if cell == OPEN { crate::maze::BLOCK } else { OPEN };
        app.generate_maze(false);
        assert_eq!(app.maze_code(), None);
        assert!(maze_code::decode("square 9x9 nope").is_err());
    }

    #[test]
    fn the_recorder_starts_only_with_a_watched_run_and_holds_it_through_the_lead_in() {
        let ctx = egui::Context::default();
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.generate_maze(false);
        app.recorder.on = true;
        app.record(&ctx);
        // Picking ends and showing comparisons are not runs.
        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        let open: Vec<(usize, usize)> = (0..9)
            .flat_map(|r| (0..9).map(move |c| (r, c)))
            .filter(|&(r, c)| session.canvas.maze.data[r][c] == OPEN)
            .collect();
        session.pick_for_solving(open[0], false, options);
        session.pick_for_solving(open[open.len() - 1], true, options);
        app.forms.compare = vec![crate::engine::SolverKind::Dfs.into()];
        app.show_comparison();
        for _ in 0..3 {
            app.record(&ctx);
        }
        assert_eq!(app.recorder.phase(), recorder::Phase::Idle);

        // Watching a solve records it, and the run waits.
        app.forms.compare.clear();
        app.race = None;
        app.watch_solve();
        app.record(&ctx);
        assert!(matches!(app.recorder.phase(), recorder::Phase::LeadIn(_)));
        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        for _ in 0..5 {
            session.tick(1000.0, options);
        }
        assert_eq!(session.view.steps, 0, "the lead-in holds the run");
        app.abort_recording();
        assert_eq!(app.recorder.phase(), recorder::Phase::Idle);
        assert!(!app.session.as_ref().unwrap().is_paused(), "the run plays on");
    }

    #[test]
    fn a_generated_maze_can_be_exported_as_a_gif_until_it_is_changed_by_hand() {
        let folder = std::env::temp_dir().join(format!("amazeing-app-gen-gif-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.generate_maze(false);
        app.library.save_as = folder.join("made.maze").display().to_string();
        app.export_generation_gif();
        let written = app.snapshot.saved.1.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
        assert_eq!(written, Ok(folder.join("made.gif")));

        let session = app.session.as_mut().unwrap();
        let open = (0..9)
            .flat_map(|r| (0..9).map(move |c| (r, c)))
            .find(|&(r, c)| session.canvas.maze.data[r][c] == OPEN);
        session.paint(open.unwrap(), crate::maze::BLOCK, crate::maze::Terrain::Plain);
        assert!(session.recipe.is_none(), "a maze changed by hand cannot be made again");
    }

    #[test]
    fn a_solve_can_be_exported_as_a_gif() {
        let folder = std::env::temp_dir().join(format!("amazeing-app-gif-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut app = app();
        app.export_gif();
        app.show(folder.join("m.maze"), Maze::new(crate::maze::UnitShape::Square, 4, 4, OPEN));
        app.export_gif();
        assert!(app.prompts.notice.is_none(), "nothing to animate without both ends");

        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((3, 3), true, options);
        app.export_gif();
        let written = app.snapshot.saved.1.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
        assert_eq!(written, Ok(folder.join("m.gif")));
        app.export_gif();
        assert!(app.prompts.error.as_deref().unwrap().contains("exists"));

        // With a race on screen, the GIF holds every lane side by side.
        app.forms.compare = vec![crate::engine::SolverKind::Dfs.into()];
        app.start_race();
        app.library.save_as = folder.join("r.maze").display().to_string();
        app.export_gif();
        let written = app.snapshot.saved.1.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
        assert_eq!(written, Ok(folder.join("r.gif")));
        let single = image::image_dimensions(folder.join("m.gif")).unwrap();
        let raced = image::image_dimensions(folder.join("r.gif")).unwrap();
        assert!(raced.0 > single.0 && raced.1 <= single.1, "{raced:?} {single:?}");
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn effect_time_stands_still_while_paused_and_moves_a_step_at_a_time() {
        assert_eq!(effect_advance(true, 0.016, 0, 200.0), 0.0);
        assert!((effect_advance(true, 0.016, 1, 200.0) - 0.005).abs() < 1e-6);
        assert_eq!(effect_advance(true, 0.016, 5, 1.0), 0.1, "a slow step moves at most a frame's worth");
        assert_eq!(effect_advance(false, 0.016, 3, 200.0), 0.016);
    }

    #[test]
    fn effects_along_the_run_end_with_it_and_flow_goes_on() {
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.new_grid();
        app.pick_end((0, 0), false);
        app.pick_end((8, 8), true);
        app.generate_maze(false);
        app.style.effects.along = lighting::Along {
            reveal: true,
            flow: true,
            frontier: true,
            ..Default::default()
        };
        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        session.animate_solve(options);
        session.tick(3.0, options);
        let (effects, light) = app.lighting();
        assert!(light.is_some() && effects.along().reveal && effects.along().frontier);

        let session = app.session.as_mut().unwrap();
        while session.is_busy() {
            session.tick(1000.0, options);
            std::thread::yield_now();
        }
        let (effects, light) = app.lighting();
        let along = effects.along();
        assert!(!along.reveal && !along.frontier, "nothing stays dimmed once the run ends");
        assert!(along.flow);
        let end = light.expect("the band goes on along the route").cell;
        assert_eq!(Some(&end), app.session.as_ref().unwrap().flow_route().last());

        app.style.effects.along.flow = false;
        assert!(app.lighting().1.is_none());
    }

    #[test]
    fn the_route_waits_for_solve_and_then_follows_the_ends() {
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.new_grid();
        app.generate_maze(false);
        app.tab = Tab::Solve;
        app.enter_tab();
        let route = |app: &App| app.session.as_ref().unwrap().path_len();
        assert_eq!(route(&app), 0, "entering Solve shows no route");
        let cells: Vec<(usize, usize)> = {
            let maze = &app.session.as_ref().unwrap().canvas.maze;
            (0..9)
                .flat_map(|r| (0..9).map(move |c| (r, c)))
                .filter(|&(r, c)| maze.data[r][c] == OPEN)
                .collect()
        };
        app.pick_end(cells[0], false);
        app.pick_end(cells[cells.len() - 1], true);
        assert_eq!(route(&app), 0, "picking the ends shows no route");
        app.show_route();
        assert!(route(&app) > 0);
        app.pick_end(cells[1], false);
        assert!(route(&app) > 0, "once asked for, the route follows the ends");
        app.tab = Tab::Build;
        app.enter_tab();
        app.tab = Tab::Solve;
        app.enter_tab();
        assert_eq!(route(&app), 0, "and waits again on coming back");
    }

    #[test]
    fn comparisons_show_as_soon_as_they_are_added_or_removed() {
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.new_grid();
        app.pick_end((0, 0), false);
        app.pick_end((8, 8), true);
        app.generate_maze(false);
        app.tab = Tab::Solve;
        app.show_route();

        app.forms.compare = vec![SolverKind::Dfs.into()];
        app.resolve();
        let race = app.race.as_ref().unwrap();
        assert!(race.instant && !race.is_running() && race.lanes.len() == 2);
        egui::__run_test_ui(|ui| {
            app.results_ui(ui);
            app.statistics_ui(ui);
        });

        app.forms.compare.clear();
        app.resolve();
        assert!(app.race.is_none());
    }

    #[test]
    fn a_race_starts_draws_and_closes_with_its_maze() {
        let mut app = app();
        let maze = || Maze::new(crate::maze::UnitShape::Hexagon, 5, 5, OPEN);
        app.show(PathBuf::from("r.maze"), maze());
        app.tab = Tab::Solve;
        app.start_race();
        assert!(app.race.is_none() && app.prompts.error.is_some());

        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((4, 4), true, options);
        app.forms.compare = SolverKind::value_variants()[1..4].iter().map(|&solver| solver.into()).collect();
        app.forms.solve.solver = SolverKind::value_variants()[0];
        app.start_race();
        assert_eq!(app.race.as_ref().unwrap().lanes.len(), 4);
        let view = canvas::View {
            under: None,
            perimeter: true,
            thin_walls: true,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            painting: false,
            locked: false,
            margin: None,
            effects: app.style.effects.options(app.style.effect_strength),
            light: None,
            pins: app.session.as_ref().map(Session::pins).unwrap_or_default(),
        };
        egui::__run_test_ui(|ui| {
            app.solve_tab(ui);
            app.playback(ui);
            app.show_race(ui, &view);
        });
        app.set_theme("parchment-night");
        app.show(PathBuf::from("other.maze"), maze());
        assert!(app.race.is_none());
    }

    #[test]
    fn an_overlay_replaces_the_lanes_once_a_race_ends_and_follows_its_solver() {
        let mut app = app();
        app.show(PathBuf::from("o.maze"), Maze::new(crate::maze::UnitShape::Square, 6, 6, OPEN));
        app.tab = Tab::Solve;
        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((5, 5), true, options);
        app.forms.solve.solver = SolverKind::Bfs;
        app.forms.compare = vec![SolverKind::Dfs.into(), SolverKind::AStar.into()];
        app.forms.overlay = Some(2);
        // A watched race keeps its results, and so the overlay, until it ends.
        app.start_race();
        assert_eq!(app.forms.overlay, None, "Watch ends on the routes");
        app.forms.overlay = Some(2);
        app.sync_overlay();
        assert!(app.race.as_ref().unwrap().overlay.is_none());
        app.resolve();
        app.sync_overlay();
        let race = app.race.as_ref().unwrap();
        assert_eq!(
            race.overlay.as_ref().map(|overlay| race.lanes[overlay.with].contender.solver),
            Some(SolverKind::AStar)
        );
        let view = canvas::View {
            under: None,
            perimeter: true,
            thin_walls: false,
            wall_width: crate::geometry::walls::WALL_WIDTH,
            painting: false,
            locked: false,
            margin: None,
            effects: app.style.effects.options(app.style.effect_strength),
            light: None,
            pins: app.session.as_ref().map(Session::pins).unwrap_or_default(),
        };
        egui::__run_test_ui(|ui| {
            app.solve_tab(ui);
            app.show_race(ui, &view);
        });
        app.set_theme("parchment-night");
        // Removing the solver before it moves the overlay with its own.
        app.forms.compare.remove(0);
        app.forms.overlay = Some(1);
        app.resolve();
        app.sync_overlay();
        let race = app.race.as_ref().unwrap();
        assert_eq!(
            race.overlay.as_ref().map(|overlay| race.lanes[overlay.with].contender.solver),
            Some(SolverKind::AStar)
        );
        app.forms.overlay = None;
        app.sync_overlay();
        assert!(app.race.as_ref().unwrap().overlay.is_none());
    }

    #[test]
    fn a_bad_mask_keeps_the_maze() {
        let mut app = app();
        app.show(PathBuf::from("p.maze"), Maze::new(crate::maze::UnitShape::Square, 3, 3, OPEN));
        app.forms.create.mask = "/no/such/mask.png".to_owned();
        app.new_grid();
        assert!(app.prompts.error.is_some());
        assert!(!app.session.as_ref().unwrap().draft);
    }

    #[test]
    fn built_in_samples_open_from_anywhere_and_save_into_the_folder() {
        let mut app = app();
        let folder = std::env::temp_dir();
        app.library.folder = folder.display().to_string();
        let ctx = egui::Context::default();
        for name in crate::samples::names() {
            app.perform(&ctx, Discard::Sample(name));
            let session = app.session.as_ref().unwrap();
            assert_eq!(session.path.as_deref(), Some(Path::new(name)));
            assert!(!session.unsaved && !session.draft && app.prompts.error.is_none(), "{name}");
            assert_eq!(app.title().as_deref(), Some(name));
            assert_eq!(PathBuf::from(&app.library.save_as), folder.join(name));
        }
        // Saving asks where rather than writing beside wherever the app was started.
        app.save_or_ask();
        assert_eq!(app.window, Some(menus::Window::Save));
    }

    #[test]
    fn an_opened_maze_goes_to_solve_from_any_tab() {
        let ctx = egui::Context::default();
        for tab in [Tab::Build, Tab::Solve] {
            let mut app = app();
            app.tab = tab;
            app.perform(&ctx, Discard::Sample("demo-square-ring-5x5.maze"));
            assert_eq!(app.tab, Tab::Solve, "from {tab:?}");
        }
        let mut app = app();
        app.new_grid();
        assert_eq!(app.tab, Tab::Build, "a new grid is for building");
    }

    #[test]
    fn the_title_names_the_file_and_the_playback_row_wraps() {
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        app.new_grid();
        assert_eq!(app.title().as_deref(), Some("Untitled"));
        app.generate_maze(false);
        assert_eq!(app.title().as_deref(), Some("Untitled  (unsaved)"));
        app.show(PathBuf::from("dir/kept.maze"), Maze::new(crate::maze::UnitShape::Square, 5, 5, OPEN));
        assert_eq!(app.title().as_deref(), Some("kept.maze"));

        // In a window 800 points wide, the row beside the side panel is this wide.
        const ROW: f32 = 800.0 - SIDE_WIDTH - 16.0;
        let session = app.session.as_mut().unwrap();
        session.view.steps = 401;
        session.message = Some("The goal could not be opened, so the cell farthest from the start is the goal.".into());
        let mut width = 0.0;
        egui::__run_test_ui(|ui| {
            let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(ROW, 400.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                app.playback(ui);
                width = ui.min_rect().width();
            });
        });
        assert!(width <= ROW + 0.5, "the row is {width} wide");
    }

    #[test]
    fn race_lanes_stack_on_a_tall_canvas_and_sit_side_by_side_on_a_wide_one() {
        let square = egui::vec2(100.0, 100.0);
        // A phone held upright stacks two lanes, and a wide window keeps them side by side.
        assert_eq!(lane_columns(2, egui::vec2(375.0, 500.0), square), 1);
        assert_eq!(lane_columns(2, egui::vec2(900.0, 700.0), square), 2);
        // A wide maze stacks even on a wide window, where side by side would shrink it.
        assert_eq!(lane_columns(2, egui::vec2(900.0, 700.0), egui::vec2(300.0, 100.0)), 1);
        // Nine lanes on a wide window keep the usual three columns.
        assert_eq!(lane_columns(9, egui::vec2(1000.0, 700.0), square), 3);
        // Nine on a phone take fewer columns than three only if that clearly helps; never more than lanes.
        assert!((1..=9).contains(&lane_columns(9, egui::vec2(375.0, 500.0), square)));
        assert_eq!(lane_columns(1, egui::vec2(375.0, 500.0), square), 1);
    }

    #[test]
    fn the_status_row_drops_pieces_rather_than_overflow() {
        let mut app = app();
        app.show(PathBuf::from("w.maze"), Maze::new(crate::maze::UnitShape::Square, 25, 25, OPEN));
        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((24, 24), true, options);
        session.seed = Some(4_000_000_000);
        let stats = session.maze_stats();
        for room in [900.0, 400.0, 200.0] {
            let mut width = 0.0;
            egui::__run_test_ui(|ui| {
                let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(room, 40.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                    app.status_row(ui, Some((0, 0)), stats);
                    width = ui.min_rect().width();
                });
            });
            assert!(width <= room + 0.5, "{width} wide in {room}");
        }
    }

    #[test]
    fn no_view_section_makes_the_view_panel_wider() {
        // The panel's width less its margins.
        const CONTENT_WIDTH: f32 = view_panel::VIEW_WIDTH - 16.0;
        let mut app = app();
        app.show(PathBuf::from("w.maze"), Maze::new(crate::maze::UnitShape::Square, 5, 5, OPEN));
        app.style.thin_walls = true;
        for themes_open in [true, false] {
            app.style.themes_open = themes_open;
            let mut width = 0.0;
            egui::__run_test_ui(|ui| {
                look::dress(ui.ctx(), &app.style.scheme, false);
                ui.set_style(ui.ctx().global_style());
                let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CONTENT_WIDTH, 2000.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                    app.view_sections(ui);
                    width = ui.min_rect().width();
                });
            });
            assert!(width <= CONTENT_WIDTH + 0.5, "Theme open {themes_open}: {width} wide");
        }
    }

    #[test]
    fn no_tab_makes_the_side_panel_wider() {
        // The panel's width less its margins.
        const CONTENT_WIDTH: f32 = SIDE_WIDTH - 16.0;
        let mut app = app();
        app.show(PathBuf::from("w.maze"), Maze::new(crate::maze::UnitShape::Square, 5, 5, OPEN));
        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((4, 4), true, options);
        app.forms.solve.solver = SolverKind::WeightedAStar;
        app.forms.compare = vec![SolverKind::Bfs.into()];
        app.start_race();
        let draft = |app: &mut App| {
            app.forms.create.rows = 9;
            app.forms.create.cols = 9;
            app.new_grid();
        };
        let check = |app: &mut App, tabs: &[Tab]| {
            for &tab in tabs {
                app.tab = tab;
                let mut width = 0.0;
                egui::__run_test_ui(|ui| {
                    // Packed as on a wide window, where the side panel shows.
                    look::dress(ui.ctx(), &app.style.scheme, false);
                    ui.set_style(ui.ctx().global_style());
                    let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CONTENT_WIDTH, 2000.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                        app.side_panel(ui);
                        width = ui.min_rect().width();
                    });
                });
                assert!(width <= CONTENT_WIDTH + 0.5, "tab {} is {width} wide", tab as u8);
            }
        };
        check(&mut app, &[Tab::Build, Tab::Solve]);
        draft(&mut app);
        check(&mut app, &[Tab::Build]);
        // However long the outline picture's name.
        app.forms.create.mask = format!("/pictures/{}.png", "a-very-long-outline-name".repeat(8));
        check(&mut app, &[Tab::Build]);
    }

    #[test]
    fn generate_works_again_and_again_and_asks_only_after_drawing() {
        let mut app = app();
        (app.forms.create.rows, app.forms.create.cols) = (9, 9);
        let ctx = egui::Context::default();
        app.new_grid();
        assert!(app.build_refusal().is_none(), "no picks are needed");
        app.pick_end((4, 4), false);
        assert!(app.build_refusal().is_none(), "nor a goal");
        app.pick_end((4, 4), true);
        assert!(app.build_refusal().unwrap().contains("apart"));
        app.pick_end((8, 8), true);
        assert!(app.build_refusal().is_none());
        for _ in 0..2 {
            app.request_unless_replaceable(&ctx, Discard::Generate(false));
            let session = app.session.as_ref().unwrap();
            assert!(app.prompts.confirm.is_none() && !session.draft && session.selection.sources.len() == 1);
        }
        let session = app.session.as_mut().unwrap();
        let wall = (0, 0);
        let value = if session.canvas.maze.data[0][0] == crate::maze::OPEN {
            crate::maze::BLOCK
        } else {
            crate::maze::OPEN
        };
        session.paint(wall, value, crate::maze::Terrain::Plain);
        session.end_stroke();
        session.undo();
        session.redo();
        assert_eq!(session.canvas.maze.data[0][0], value);
        app.request_unless_replaceable(&ctx, Discard::Generate(false));
        assert!(app.prompts.confirm.is_some(), "drawing would be lost");
    }

    #[test]
    fn only_build_offers_drawing_tools() {
        let mut app = app();
        for (tab, count) in [(Tab::Build, 7), (Tab::Solve, 2)] {
            (app.tab, app.tool) = (tab, Tool::Wall);
            assert_eq!(app.tools().count(), count);
            egui::__run_test_ui(|ui| app.tool_strip(ui));
            assert_eq!(app.tool == Tool::Wall, tab == Tab::Build);
        }
    }

    #[test]
    fn a_watched_build_shows_only_the_effects_a_build_has() {
        let mut app = app();
        app.forms.create.rows = 9;
        app.forms.create.cols = 9;
        app.new_grid();
        app.style.effects.along = lighting::Along::every(true);
        let session = app.session.as_mut().unwrap();
        session.pick_for_generation((4, 4), false);
        session.animate_generate(app.forms.create.next_options(), None);
        let options = app.forms.solve.options();
        app.session.as_mut().unwrap().tick(0.2, options);
        let (effects, light) = app.lighting();
        let along = effects.along();
        assert!(light.is_some() && along.trail && along.pop && along.backtrack && along.flow);
        assert!(!along.reveal && !along.frontier && !along.beacon, "{along:?}");
    }

    #[test]
    fn panels_draw_in_every_state() {
        let mut app = app();
        draw(&mut app);
        app.forms.create.rows = 9;
        app.forms.create.cols = 9;
        app.new_grid();
        draw(&mut app);

        let session = app.session.as_mut().unwrap();
        session.pick_for_generation((4, 4), false);
        session.animate_generate(app.forms.create.next_options(), None);
        session.toggle_pause();
        draw(&mut app);

        let maze = Maze::new(crate::maze::UnitShape::Square, 4, 4, OPEN);
        app.show(PathBuf::from("open.maze"), maze);
        app.forms.solve.heatmap = Some(crate::engine::HeatKind::Order);
        app.forms.solve.all_paths = true;
        let options = app.forms.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((3, 3), true, options);
        draw(&mut app);
    }
}
