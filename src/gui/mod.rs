//! The `eframe` front end: open, create and solve mazes.

mod app_icon;
#[cfg(any(target_arch = "wasm32", test))]
mod back;
mod bars;
mod bottom;
pub(crate) mod canvas;
mod capture;
mod changing;
#[cfg(test)]
mod compat;
pub(crate) mod effects;
mod errors;
mod fields;
mod files;
mod fill;
mod forms;
mod frame;
#[cfg(test)]
mod frames;
#[cfg(any(target_arch = "wasm32", test))]
mod full_screen;
#[cfg(test)]
mod fuzz;
mod history;
mod hit_grid;
mod keys;
mod launch;
mod layout;
mod lighting;
mod look;
pub(crate) mod maze_code;
mod menus;
mod mouse;
mod pages;
mod panels;
mod pickers;
mod play;
mod playback;
mod presets;
mod printing;
mod race;
mod race_view;
mod reasons;
mod recorder;
mod recording;
mod requests;
#[cfg(test)]
mod scenes;
mod session;
mod settings;
mod share_link;
#[cfg(test)]
mod sight;
mod snake;
use play::PlayMsg;
use snake::SnakeMsg;
mod status;
mod storage;
mod text;
pub(crate) mod themes;
mod view_panel;
mod viewport;
mod walker;
mod work;

use crate::animation;
use crate::cli::ColorScheme;
use crate::file::{load_maze_from_file, write_bytes};
use crate::maze::Maze;
use crate::svg::to_svg;
use eframe::egui;
use files::{maze_files, starting_folder};
use forms::{CreateForm, SolveForm};
pub(crate) use launch::Launch;
use layout::*;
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
use walker::Walk;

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
        .and_then(|hash| share_link::read(&hash))
        .map_or(Launch::Open, Launch::Link);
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

/// Why the app does not start in a browser that it cannot draw in, in the user's language.
#[cfg(target_arch = "wasm32")]
pub(crate) fn no_graphics() -> &'static str {
    use_language(&settings::load_stored());
    text::no_graphics()
}

/// Shows the language of `settings`, or English when it has none that is there.
fn use_language(settings: &settings::Settings) {
    let language = settings.language.as_deref().unwrap_or(text::ENGLISH);
    if !text::set_language(language) {
        text::set_language(text::ENGLISH);
    }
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
pub(crate) fn run(options: Options) -> Result<(), eframe::Error> {
    let stored = settings::path();
    let settings = stored.as_deref().map(settings::load).unwrap_or_default();
    let icon = first_icon(&options, &settings);
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Amazeing")
            .with_app_id("amazeing")
            .with_inner_size(settings.window().unwrap_or([1200.0, 800.0]))
            .with_icon(Arc::new(icon.data())),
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
            app.icon = app_icon::AppIcon::opened_with(icon);
            Ok(Box::new(app))
        }),
    )
}

/// The icon the window opens with: that of the theme and maze it is about to show.
#[cfg(not(target_arch = "wasm32"))]
fn first_icon(options: &Options, settings: &settings::Settings) -> app_icon::Look {
    if !settings.icon_follows() {
        return app_icon::Look::fixed();
    }
    let shape = options
        .maze
        .as_ref()
        .map_or_else(crate::maze::UnitShape::default, |(_, maze)| maze.unit_shape);
    if let Some(scheme) = &options.scheme {
        return app_icon::Look::of(themes::CUSTOM, scheme, shape);
    }
    let named = settings.theme.as_deref().unwrap_or(themes::DEFAULT);
    match themes::bundled(named) {
        Some(scheme) => app_icon::Look::of(named, &scheme, shape),
        None => app_icon::Look::of(themes::DEFAULT, &ColorScheme::default(), shape),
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
    /// A micromouse learns the maze and runs it.
    Mouse,
}

impl Tab {
    const ALL: [Self; 4] = [Self::Build, Self::Solve, Self::Snake, Self::Mouse];

    fn name(self) -> &'static str {
        match self {
            Self::Build => text::tab_build(),
            Self::Solve => text::tab_solve(),
            Self::Snake => text::tab_snake(),
            Self::Mouse => text::tab_mouse(),
        }
    }
}

/// Something that would throw away unsaved changes, waiting for the user to agree.
#[derive(Debug, Clone)]
enum Discard {
    Load(PathBuf),
    /// A file the browser has read: its name and what is in it.
    #[cfg(any(target_arch = "wasm32", test))]
    Read(PathBuf, Vec<u8>),
    /// A built-in sample, by file name.
    Sample(&'static str),
    /// Shows a blank grid of the shape and size on Build.
    Resize,
    /// Lays the maze out in these rows and columns, which fill the canvas.
    Fill((usize, usize)),
    /// Makes a maze, watched if true.
    Generate(bool),
    /// Makes the maze a maze code describes.
    Code(maze_code::MazeCode),
    /// Makes a micromouse contest maze, of `size` rooms a side.
    Contest {
        size: usize,
        seed: u32,
    },
    Close,
}

/// Name and contents of a file read by the browser.
#[cfg(target_arch = "wasm32")]
type ReadFile = (PathBuf, Vec<u8>);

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
    /// Reveal on Mouse, a choice of its own: the sides of rooms light up as the mouse first sees them.
    mouse_reveal: bool,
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
    /// What the settings panel shows, or showed before it closed.
    page: pages::Page,
    /// Whether it is open beside the canvas.
    panel_open: bool,
    /// Whether it is closed where it lies over the canvas, in a low or an upright window.
    folded: bool,
    /// Whether the window has room for the view settings in a panel of their own, and whether that is open.
    two_panels: bool,
    view_open: bool,
    /// Whether only the maze and the bottom bar show: Focus.
    focus: bool,
    /// Whether a run or a game was going at the last frame.
    ran: bool,
    /// Whether the view settings' Theme section is open.
    themes_open: bool,
    /// Whether the theme came with a link: shown, but not kept as the user's own.
    theme_from_link: bool,
    /// Whether the app's icon takes the theme's colours and the maze's shape.
    icon_follows: bool,
    /// The one theme group open in the Theme section, if any.
    theme_group: Option<themes::Category>,
    /// How the window was laid out at the last frame.
    layout: Layout,
    /// Whether controls have the sizes for fingers: from the start on a phone's or tablet's browser, else from the
    /// first touch.
    touch: bool,
    /// The drawing tool a phone's tool row shows while an end is picked instead.
    paint: menus::Tool,
    /// The hint and the run's message, which the status shows for a while when they change.
    hint: status::Fresh,
    message: status::Fresh,
    fill_tip: fill::Tip,
    /// Whether the bar had no room for Fit at the last frame, so that a menu has it.
    fit_folded: bool,
    /// How far the settings of an upright window are open.
    sheet: pages::Sheet,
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
    /// Name and contents of a file dropped on the page or picked, once the browser has read it.
    #[cfg(target_arch = "wasm32")]
    read: (Sender<ReadFile>, Receiver<ReadFile>),
}

/// Questions and messages waiting for the user.
#[derive(Default)]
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
    /// For how many more frames nothing lies over the canvas, for a picture of it.
    clear: u8,
}

struct App {
    tab: Tab,
    session: Option<Session>,
    race: Option<Race>,
    /// A walk through the maze by the user, while playing.
    game: Option<play::Game>,
    /// How many changes a second a maze that keeps changing makes, in Play and on Snake.
    change_rate: f64,
    /// The snake of the Snake tab, and how it is shown.
    snake: snake::SnakeTab,
    /// The mouse of the Mouse tab, and how it is shown.
    mouse: mouse::MouseTab,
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
    /// The blank grid shown at start, for as long as it is untouched.
    start_grid: Option<storage::StartGrid>,
    code_box: maze_code::CodeBox,
    printing: printing::Printing,
    /// Whether the route was asked for, with Solve or Watch, since the Solve tab was entered.
    route_asked: bool,
    icon: app_icon::AppIcon,
    #[cfg(target_arch = "wasm32")]
    back: back::Back,
    #[cfg(target_arch = "wasm32")]
    full_screen: full_screen::FullScreen,
    /// The colour the page around the app has; none before the first frame.
    #[cfg(target_arch = "wasm32")]
    page_colour: Option<u32>,
}

impl Style {
    /// The look before anything remembered but which sections are open; `custom` colours are shown when given.
    fn at_launch(custom: Option<ColorScheme>, settings: &settings::Settings) -> Self {
        let theme = if custom.is_some() { themes::CUSTOM } else { themes::DEFAULT };
        let scheme = custom.clone().unwrap_or_default();
        Self {
            custom,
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
            page: match settings.panel {
                Some(settings::Panel::View) => pages::Page::View,
                _ => pages::Page::Tab,
            },
            panel_open: settings.panel != Some(settings::Panel::Closed),
            two_panels: false,
            view_open: settings.view_panel.unwrap_or(false),
            focus: false,
            ran: false,
            mouse_reveal: settings.mouse_reveal.unwrap_or(false),
            themes_open: settings.themes_open.unwrap_or(true),
            icon_follows: settings.icon_follows(),
            theme_from_link: false,
            theme_group: themes::category(theme),
            layout: Layout::Desktop,
            touch: coarse_pointer(),
            paint: menus::Tool::Wall,
            hint: status::Fresh::default(),
            fill_tip: fill::Tip::default(),
            fit_folded: false,
            message: status::Fresh::default(),
            sheet: pages::Sheet::default(),
        }
    }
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
        use_language(&settings);
        let theme_wanted = settings.theme.clone().filter(|_| options.scheme.is_none());
        let style = Style::at_launch(options.scheme, &settings);
        let mut app = Self {
            tab: Tab::Build,
            session: None,
            race: None,
            game: None,
            change_rate: changing::USUAL_RATE,
            snake: snake::SnakeTab::default(),
            mouse: mouse::MouseTab::showing(settings.mouse_text.unwrap_or(false)),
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
            style,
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
                read: channel(),
            },
            prompts: Prompts::default(),
            snapshot: Snapshot {
                area: egui::Rect::NOTHING,
                pixels_per_point: 1.0,
                saved: channel(),
                clear: 0,
            },
            recorder,
            start_grid: None,
            code_box: Default::default(),
            printing: Default::default(),
            route_asked: false,
            icon: Default::default(),
            #[cfg(target_arch = "wasm32")]
            back: Default::default(),
            #[cfg(target_arch = "wasm32")]
            full_screen: Default::default(),
            #[cfg(target_arch = "wasm32")]
            page_colour: None,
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
                app.start_grid = app.forms.shown_grid.clone().map(storage::StartGrid::of);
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

    /// A browser reads files in its own time, both those dropped on the page and those picked with **Open…**.
    #[cfg(target_arch = "wasm32")]
    fn take_dropped_file(&mut self, ctx: &egui::Context) {
        if let Some(file) = ctx.input(|i| i.raw.dropped_files.first().cloned()) {
            let (sender, context) = (self.library.read.0.clone(), ctx.clone());
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(bytes) = file.bytes_async().await {
                    let _ = sender.send((file.path().to_owned(), bytes));
                    context.request_repaint();
                }
            });
        }
        if let Ok((path, bytes)) = self.library.read.1.try_recv() {
            self.request(ctx, Discard::Read(path, bytes));
        }
    }

    /// Clears the loading screen away at the first frame, and keeps the page and the browser's bars in the theme's
    /// background.
    #[cfg(target_arch = "wasm32")]
    fn dress_page(&mut self) {
        let colour = self.style.scheme.color_bg;
        match self.page_colour.replace(colour) {
            Some(before) if before == colour => return,
            Some(_) => {}
            None => crate::web::loaded(),
        }
        crate::web::tint(colour);
    }

    /// What the app's icon should show now: the maze on screen, or the one Build would make.
    fn icon_wanted(&self) -> app_icon::Look {
        if !self.style.icon_follows {
            return app_icon::Look::fixed();
        }
        let shape = self
            .session
            .as_ref()
            .map_or(self.forms.create.shape, |session| session.canvas.maze().unit_shape);
        app_icon::Look::of(&self.style.theme, &self.style.scheme, shape)
    }

    fn current_settings(&self) -> settings::Settings {
        let mut settings = self.settings.clone();
        settings.folder = Some(self.library.folder.clone());
        settings.view_panel = Some(self.style.view_open);
        settings.themes_open = Some(self.style.themes_open);
        settings.icon_follows = Some(self.style.icon_follows);
        settings.mouse_text = Some(self.mouse.text);
        settings.mouse_reveal = Some(self.style.mouse_reveal);
        settings.video = self.recorder.settings;
        if self.style.theme != themes::CUSTOM && !self.style.theme_from_link {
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

    /// eframe does not tell egui of a phone's notch and home bar in a browser.
    #[cfg(target_arch = "wasm32")]
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        if let Some([top, right, bottom, left]) = crate::web::safe_area() {
            let sides = egui::epaint::MarginF32 { left, right, top, bottom };
            input.safe_area_insets = Some(egui::SafeAreaInsets(sides / ctx.zoom_factor()));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.frame(ui);
        #[cfg(target_arch = "wasm32")]
        self.dress_page();
        self.icon.follow(self.icon_wanted(), ui.ctx(), frame);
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
    media_matches("(prefers-reduced-motion: reduce)")
}

/// Whether the browser's main pointer is a finger (`pointer: coarse`). The desktop app waits for a touch instead.
fn coarse_pointer() -> bool {
    media_matches("(pointer: coarse)")
}

/// Whether a CSS media query holds in the browser; never in the desktop app.
fn media_matches(query: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|window| window.match_media(query).ok().flatten())
            .is_some_and(|query| query.matches())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = query;
        false
    }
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
