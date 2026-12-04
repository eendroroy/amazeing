//! The `eframe` front end: open, create and solve mazes.

mod canvas;
mod capture;
mod effects;
mod files;
mod forms;
mod history;
mod hit_grid;
mod lighting;
mod play_tab;
mod presets;
mod race;
mod session;
mod settings;
mod share;
mod themes;
mod viewport;

use crate::animation;
use crate::cli::{ArgEffect, ColorScheme};
use crate::engine::SolverKind;
use crate::engine::ratio;
use crate::file::{load_maze_from_file, write_bytes};
use crate::maze::{BLOCK, Maze, OPEN, Terrain};
use crate::svg::to_svg;
use clap::ValueEnum;
use eframe::egui;
use files::{maze_files, starting_folder};
use forms::{CreateForm, SolveForm};
use lighting::{Effects, Light};
use play_tab::PlayForm;
use presets::Look;
use race::{MAX_LANES, MIN_LANES, Race};
use session::Session;
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

pub(crate) struct Options {
    pub(crate) maze: Option<(PathBuf, Maze)>,
    /// The scheme given on the command line.
    pub(crate) scheme: Option<ColorScheme>,
    pub(crate) show_perimeter: bool,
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
        show_perimeter: false,
    };
    eframe::WebRunner::new()
        .start(
            canvas,
            eframe::WebOptions::default(),
            Box::new(|_| Ok(Box::new(App::new(options, settings::load_stored())))),
        )
        .await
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

/// Starting width of the side panel; it can be dragged wider.
const SIDE_WIDTH: f32 = 210.0;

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

fn speed_slider(ui: &mut egui::Ui, speed: &mut f32) {
    let slider = egui::Slider::new(speed, 1.0..=20_000.0)
        .logarithmic(true)
        .integer()
        .text("steps per second");
    ui.add(slider);
}

fn race_fit(race: Option<&mut Race>) {
    race.into_iter()
        .flat_map(|race| &mut race.lanes)
        .for_each(|lane| lane.canvas.fit());
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tab {
    Files,
    Create,
    Solve,
    Race,
    Play,
    Edit,
    Settings,
}

/// Something that would throw away unsaved changes, waiting for the user to agree.
#[derive(Debug, Clone)]
enum Discard {
    Load(PathBuf),
    NewGrid,
    Challenge(String),
    Close,
}

/// Name and contents of a file read by the browser.
#[cfg(target_arch = "wasm32")]
type Dropped = (PathBuf, Vec<u8>);

struct App {
    confirm: Option<Discard>,
    close_confirmed: bool,
    /// Where the maze is drawn, for PNG snapshots.
    canvas_area: egui::Rect,
    captured: (Sender<capture::Saved>, Receiver<capture::Saved>),
    /// Name and contents of a file dropped on the page, once the browser has read it.
    #[cfg(target_arch = "wasm32")]
    dropped: (Sender<Dropped>, Receiver<Dropped>),
    notice: Option<String>,
    tab: Tab,
    folder: String,
    files: Vec<PathBuf>,
    session: Option<Session>,
    settings: settings::Settings,
    /// Where the settings are kept; none leaves them unsaved.
    settings_file: Option<PathBuf>,
    /// The terrain painted on the Edit tab.
    brush: Terrain,
    /// The solvers ticked on the Race tab.
    racers: Vec<SolverKind>,
    race: Option<Race>,
    play: PlayForm,
    create: CreateForm,
    solve: SolveForm,
    /// Animation speed in trace steps per second.
    speed: f32,
    save_as: String,
    /// An existing file that a second press of Save will overwrite.
    overwrite: Option<PathBuf>,
    /// The `--colors` scheme, offered alongside the built-in themes.
    custom: Option<ColorScheme>,
    theme: String,
    scheme: ColorScheme,
    effects: Effects,
    show_perimeter: bool,
    presets: Vec<String>,
    preset_name: String,
    error: Option<String>,
}

impl App {
    fn new(options: Options, settings: settings::Settings) -> Self {
        let mut folder = starting_folder(options.maze.as_ref().map(|(path, _)| path.as_path()));
        // A maze or colours named on the command line take precedence over what was remembered.
        if options.maze.is_none()
            && let Some(last) = settings.folder.as_ref().map(PathBuf::from).filter(|last| last.is_dir())
        {
            folder = last;
        }
        let theme_wanted = settings.theme.clone().filter(|_| options.scheme.is_none());
        let theme = if options.scheme.is_some() { themes::CUSTOM } else { themes::DEFAULT };
        let scheme = options.scheme.clone().unwrap_or_default();
        let mut app = Self {
            confirm: None,
            close_confirmed: false,
            canvas_area: egui::Rect::NOTHING,
            captured: channel(),
            #[cfg(target_arch = "wasm32")]
            dropped: channel(),
            notice: None,
            tab: Tab::Files,
            folder: folder.display().to_string(),
            files: vec![],
            session: None,
            settings,
            settings_file: None,
            brush: Terrain::Plain,
            racers: vec![SolverKind::Bfs, SolverKind::AStar],
            race: None,
            play: PlayForm::default(),
            create: CreateForm::default(),
            solve: SolveForm::default(),
            speed: 200.0,
            save_as: String::new(),
            overwrite: None,
            custom: options.scheme,
            theme: theme.to_owned(),
            scheme,
            effects: Effects::default(),
            presets: presets::folder().map(|f| presets::list(&f)).unwrap_or_default(),
            preset_name: String::new(),
            show_perimeter: options.show_perimeter,
            error: None,
        };
        app.list_files();
        if let Some(theme) = theme_wanted {
            app.set_theme(&theme);
        }
        if let Some((path, maze)) = options.maze {
            app.show(path, maze);
        }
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
            let (sender, context) = (self.dropped.0.clone(), ctx.clone());
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(bytes) = file.bytes_async().await {
                    let _ = sender.send((file.path().to_owned(), bytes));
                    context.request_repaint();
                }
            });
        }
        if let Ok((path, bytes)) = self.dropped.1.try_recv() {
            if self.session.as_ref().is_some_and(|session| session.unsaved) {
                self.error = Some("Save the current maze before dropping another.".to_owned());
                return;
            }
            match crate::file::parse_maze(&String::from_utf8_lossy(&bytes)) {
                Ok(maze) => self.show(path, maze),
                Err(error) => self.error = Some(format!("invalid maze file '{}': {error}", path.display())),
            }
        }
    }

    fn current_settings(&self) -> settings::Settings {
        let mut settings = self.settings.clone();
        settings.folder = Some(self.folder.clone());
        if self.theme != themes::CUSTOM {
            settings.theme = Some(self.theme.clone());
        }
        settings
    }

    /// Asks for a maze file and opens it.
    #[cfg(not(target_arch = "wasm32"))]
    fn open_dialog(&mut self, ctx: &egui::Context) {
        let dialog = rfd::FileDialog::new().add_filter("Maze", &["maze"]).set_directory(&self.folder);
        if let Some(path) = dialog.pick_file() {
            self.request(ctx, Discard::Load(path));
        }
    }

    /// Asks where to save the maze. The dialog itself confirms replacing a file.
    #[cfg(not(target_arch = "wasm32"))]
    fn save_dialog(&mut self) {
        let current = PathBuf::from(self.save_as.trim());
        let name = current
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let dialog = rfd::FileDialog::new()
            .add_filter("Maze", &["maze"])
            .set_directory(&self.folder)
            .set_file_name(name);
        if let Some(path) = dialog.save_file() {
            self.save_as = path.display().to_string();
            self.overwrite = Some(path);
            self.save();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn export_preset_dialog(&mut self) {
        let name = format!("{}.toml", self.preset_name.trim());
        let dialog = rfd::FileDialog::new().add_filter("Preset", &["toml"]).set_file_name(name);
        if let Some(path) = dialog.save_file() {
            let look = self.look();
            match presets::save_to(&path, &self.create, &self.solve, &look) {
                Ok(()) => self.notice = Some(format!("Exported {}", path.display())),
                Err(error) => self.error = Some(error),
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
        match maze_files(Path::new(&self.folder)) {
            Ok(files) => {
                self.files = files;
                self.error = None;
            }
            Err(error) => {
                self.files.clear();
                self.error = Some(error);
            }
        }
    }

    fn show(&mut self, path: PathBuf, maze: Maze) {
        self.save_as = path.display().to_string();
        self.session = Some(Session::open(path, maze, &self.scheme));
        self.race = None;
        self.overwrite = None;
        self.error = None;
    }

    /// Shows the maze at `path`; on failure the current one stays.
    fn load(&mut self, path: PathBuf) {
        match load_maze_from_file(&path) {
            Ok(maze) => self.show(path, maze),
            Err(error) => self.error = Some(error),
        }
    }

    /// Carries out `action`, first asking if it would lose unsaved changes.
    fn request(&mut self, ctx: &egui::Context, action: Discard) {
        if self.session.as_ref().is_some_and(|session| session.unsaved) {
            self.confirm = Some(action);
        } else {
            self.perform(ctx, action);
        }
    }

    fn perform(&mut self, ctx: &egui::Context, action: Discard) {
        self.notice = None;
        match action {
            Discard::Load(path) => self.load(path),
            Discard::NewGrid => self.new_grid(),
            Discard::Challenge(code) => self.open_challenge(&code),
            Discard::Close => {
                self.close_confirmed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    fn confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some(action) = self.confirm.clone() else { return };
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
            self.confirm = None;
            if discard {
                self.perform(ctx, action);
            }
        }
    }

    /// Whether `path` may be written; an existing other file needs a second request.
    fn may_write(&mut self, path: &Path, own: bool) -> bool {
        if path.exists() && !own && self.overwrite.as_deref() != Some(path) {
            self.error = Some(format!("'{}' exists. Press again to overwrite it.", path.display()));
            self.overwrite = Some(path.to_owned());
            return false;
        }
        self.overwrite = None;
        self.error = None;
        true
    }

    fn export_svg(&mut self) {
        let path = PathBuf::from(self.save_as.trim()).with_extension("svg");
        if self.session.is_none() || !self.may_write(&path, false) {
            return;
        }
        let Some(session) = &self.session else { return };
        let svg = to_svg(&session.canvas.maze, &self.scheme, 1.0, self.show_perimeter, session.route(), &session.heat);
        match write_bytes(&path, svg.as_bytes()) {
            Ok(()) => self.notice = Some(format!("Exported {}", path.display())),
            Err(error) => self.error = Some(format!("could not write '{}': {error}", path.display())),
        }
    }

    /// Writes the picked solve as an animated GIF next to the maze, on a background thread.
    fn export_gif(&mut self) {
        let path = PathBuf::from(self.save_as.trim()).with_extension("gif");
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
        let (scheme, perimeter) = (self.scheme.clone(), self.show_perimeter);
        let (options, done) = (self.solve.options(), self.captured.0.clone());
        self.notice = Some("Writing the GIF…".to_owned());
        in_background(move || {
            let style = animation::Style {
                scheme: &scheme,
                zoom: gif_zoom(&maze),
                perimeter,
                frames: 200,
            };
            let written = animation::solve_gif(&path, &maze, source, destination, &options, &style);
            let _ = done.send(written.map(|()| path));
        });
    }

    fn save_image(&self, ctx: &egui::Context) {
        let Some(session) = &self.session else { return };
        let millis = web_time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_millis());
        let maze = &session.canvas.maze;
        let name = format!("maze_{millis}_{}_{}.png", maze.rows(), maze.cols());
        capture::save_png(ctx, self.canvas_area, PathBuf::from(name), self.captured.0.clone());
    }

    fn new_grid(&mut self) {
        let (shape, rows, cols) = (self.create.shape, self.create.rows, self.create.cols);
        let session = match self.create.mask_image() {
            Ok(None) => Ok(Session::blank(shape, rows, cols, &self.scheme)),
            Ok(Some(mask)) => Session::masked(shape, rows, cols, &mask, &self.scheme),
            Err(error) => Err(error),
        };
        let session = match session {
            Ok(session) => session,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        let name = format!("maze_{rows}_{cols}_{shape}.maze");
        self.save_as = Path::new(&self.folder).join(name).display().to_string();
        self.session = Some(session);
        self.race = None;
        self.overwrite = None;
        self.error = None;
    }

    fn save(&mut self) {
        let path = PathBuf::from(self.save_as.trim());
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
                self.notice = Some(format!("Saved {}", path.display()));
                self.list_files();
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Writes the settings now, rather than only when the window closes.
    fn keep_settings(&mut self) {
        #[cfg(target_arch = "wasm32")]
        if let Err(error) = settings::store(&self.current_settings()) {
            self.error = Some(error);
        }
        if let Some(path) = &self.settings_file
            && let Err(error) = settings::save(path, &self.current_settings())
        {
            self.error = Some(error);
        }
    }

    fn set_theme(&mut self, name: &str) {
        let scheme = if name == themes::CUSTOM {
            self.custom.clone()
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
        self.scheme = scheme;
        self.theme = name.to_owned();
    }

    fn save_preset(&mut self) {
        let Some(folder) = presets::folder() else {
            self.error = Some("No configuration folder is available for presets.".to_owned());
            return;
        };
        let look = self.look();
        let name = self.preset_name.trim();
        match presets::save(&folder, name, &self.create, &self.solve, &look) {
            Ok(()) => {
                self.presets = presets::list(&folder);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn look(&self) -> Look {
        Look {
            theme: self.theme.clone(),
            effects: self.effects.clone(),
            speed: self.speed,
            perimeter: self.show_perimeter,
        }
    }

    fn load_preset(&mut self, name: &str) {
        let Some(folder) = presets::folder() else { return };
        if self.apply_preset(presets::load(&folder, name)) {
            self.preset_name = name.to_owned();
        }
    }

    fn apply_preset(&mut self, read: Result<(CreateForm, SolveForm, Look), String>) -> bool {
        match read {
            Ok((create, solve, look)) => {
                self.create = create;
                self.solve = solve;
                self.set_theme(&look.theme);
                self.effects = look.effects;
                self.speed = look.speed;
                self.show_perimeter = look.perimeter;
                self.error = None;
                true
            }
            Err(error) => {
                self.error = Some(error);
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
            self.save();
        }
        // While a race is shown, the playback keys act on it.
        if let Some(race) = &mut self.race {
            if pressed(egui::Key::Space) {
                race.paused = !race.paused;
            }
            if pressed(egui::Key::R) {
                self.race = None;
            }
            if pressed(egui::Key::Num0) {
                race_fit(self.race.as_mut());
            }
            return;
        }
        let Some(session) = &mut self.session else { return };
        if self.tab == Tab::Play {
            for (key, direction) in [
                (egui::Key::ArrowLeft, (-1.0, 0.0)),
                (egui::Key::ArrowRight, (1.0, 0.0)),
                (egui::Key::ArrowUp, (0.0, -1.0)),
                (egui::Key::ArrowDown, (0.0, 1.0)),
            ] {
                if pressed(key) {
                    session.play_towards(direction);
                }
            }
        }
        if command(egui::Key::Z) && self.tab == Tab::Edit {
            session.undo();
        }
        if pressed(egui::Key::Num0) {
            session.canvas.fit();
        }
        if pressed(egui::Key::R) {
            session.stop();
        }
        if pressed(egui::Key::Period) {
            session.step();
        }
        if pressed(egui::Key::Comma) {
            session.step_back();
        }
        if pressed(egui::Key::Space) {
            if session.is_running() {
                session.toggle_pause();
            } else if self.tab == Tab::Create {
                session.animate_generate(self.create.next_options());
            } else if self.tab == Tab::Solve {
                session.animate_solve(self.solve.options());
            }
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        let (mut save, mut export, mut image) = (false, false, false);
        #[cfg(not(target_arch = "wasm32"))]
        let mut save_as = false;
        ui.horizontal(|ui| {
            if ui.add_enabled(self.session.is_some(), egui::Button::new("Fit (0)")).clicked()
                && let Some(session) = &mut self.session
            {
                session.canvas.fit();
            }
            ui.checkbox(&mut self.show_perimeter, "Perimeter");
            image = ui.add_enabled(self.session.is_some(), egui::Button::new("Save PNG")).clicked();
            if self.session.as_ref().is_some_and(|s| !s.draft && !s.is_running()) {
                ui.separator();
                ui.add(egui::TextEdit::singleline(&mut self.save_as).desired_width(360.0));
                save = ui.button("Save").clicked();
                #[cfg(not(target_arch = "wasm32"))]
                {
                    save_as = ui.button("Save as…").clicked();
                }
                export = ui.button("Export SVG").clicked();
            }
        });
        if save {
            self.save();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if save_as {
            self.save_dialog();
        }
        if export {
            self.export_svg();
        }
        if image {
            self.save_image(ui.ctx());
        }
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        let before = self.tab;
        // Short enough that a slider, its value and its name fit the panel.
        ui.spacing_mut().slider_width = 70.0;
        ui.horizontal_wrapped(|ui| {
            // Close together, so the tabs take two rows rather than three.
            ui.spacing_mut().item_spacing.x = 2.0;
            for (tab, name) in [
                (Tab::Files, "Files"),
                (Tab::Create, "Create"),
                (Tab::Solve, "Solve"),
                (Tab::Race, "Race"),
                (Tab::Play, "Play"),
                (Tab::Edit, "Edit"),
                (Tab::Settings, "Settings"),
            ] {
                ui.selectable_value(&mut self.tab, tab, name);
            }
        });
        ui.separator();
        // Picks made for one purpose do not carry over to another.
        if self.tab != before
            && matches!(self.tab, Tab::Create | Tab::Solve | Tab::Play | Tab::Edit)
            && let Some(session) = &mut self.session
            && !session.is_running()
        {
            session.clear_selection();
            // A shared maze comes back with its own ends.
            if self.tab == Tab::Play {
                session.pick_challenge_ends();
            }
        }
        // Fog belongs to its tab.
        if self.tab != Tab::Play
            && let Some(session) = &mut self.session
        {
            session.set_fog(None);
        }
        // A race belongs to its tab.
        if self.tab != Tab::Race {
            self.race = None;
        }
        match self.tab {
            Tab::Race => {
                egui::ScrollArea::vertical().show(ui, |ui| self.race_tab(ui));
            }
            Tab::Play => {
                egui::ScrollArea::vertical().show(ui, |ui| self.play_tab(ui));
            }
            Tab::Files => self.files_tab(ui),
            Tab::Create => self.create_tab(ui),
            Tab::Solve => self.solve_tab(ui),
            Tab::Edit => self.edit_tab(ui),
            Tab::Settings => self.settings_tab(ui),
        }
    }

    fn start_race(&mut self) {
        let Some(session) = &mut self.session else { return };
        session.stop();
        let maze = &session.canvas.maze;
        match Race::new(maze, &session.selection, &self.racers, self.solve.options(), &self.scheme) {
            Ok(race) => {
                self.race = Some(race);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn race_tab(&mut self, ui: &mut egui::Ui) {
        ui.label(format!("Solvers ({MIN_LANES} to {MAX_LANES})"));
        for &solver in SolverKind::value_variants() {
            let mut on = self.racers.contains(&solver);
            let room = on || self.racers.len() < MAX_LANES;
            if ui.add_enabled(room, egui::Checkbox::new(&mut on, solver.to_string())).changed() {
                if on {
                    self.racers.push(solver);
                } else {
                    self.racers.retain(|&s| s != solver);
                }
                self.race = None;
            }
        }
        if self.racers.contains(&SolverKind::WeightedAStar) && self.solve.weight_ui(ui) {
            self.race = None;
        }
        ui.separator();
        let Some(session) = self.session.as_ref().filter(|session| !session.draft) else {
            ui.weak("Open or generate a maze to race on.");
            return;
        };
        let ready = session.selection.endpoints().is_some() && self.racers.len() >= MIN_LANES;
        ui.weak("Click an open cell for the source. Shift-click for the destination.");
        ui.weak("Heuristics follow the Solve tab.");
        let (mut start, mut close) = (false, false);
        ui.horizontal_wrapped(|ui| {
            start = ui.add_enabled(ready, egui::Button::new("Start race")).clicked();
            close = ui.add_enabled(self.race.is_some(), egui::Button::new("Close (R)")).clicked();
        });
        if start {
            self.start_race();
        }
        if close {
            self.race = None;
        }
        let Some(race) = &self.race else { return };
        ui.separator();
        // The table is wider than the panel, so it scrolls rather than widening it.
        egui::ScrollArea::horizontal().show(ui, |ui| {
            egui::Grid::new("race results").striped(true).show(ui, |ui| {
                for heading in ["Solver", "Place", "Steps", "Visited", "Path", "Cost"] {
                    ui.strong(heading);
                }
                ui.end_row();
                for lane in &race.lanes {
                    ui.label(lane.solver.to_string());
                    ui.label(lane.place.map_or("-".to_owned(), |place| place.to_string()));
                    ui.label(lane.steps.to_string());
                    ui.label(lane.report.visited.to_string());
                    let path = lane.report.path.len();
                    ui.label(if path == 0 { "none".to_owned() } else { path.to_string() });
                    ui.label(lane.report.cost.map_or("-".to_owned(), |(cost, _)| cost.to_string()));
                    ui.end_row();
                }
            });
        });
    }

    /// The lanes of a race side by side, two to a row.
    fn show_race(&mut self, ui: &mut egui::Ui, view: &canvas::View) {
        let Some(race) = &mut self.race else { return };
        let area = ui.available_rect_before_wrap();
        let columns = 2;
        let rows = race.lanes.len().div_ceil(columns);
        let size = egui::vec2(area.width() / columns as f32, area.height() / rows as f32);
        let background = canvas::color(self.scheme.color_bg);
        // Black or white, whichever reads on the theme's background.
        let text = if egui::Rgba::from(background).intensity() > 0.18 {
            egui::Color32::BLACK
        } else {
            egui::Color32::WHITE
        };
        for (index, lane) in race.lanes.iter_mut().enumerate() {
            let corner = area.min + egui::vec2((index % columns) as f32, (index / columns) as f32) * size;
            let cell = egui::Rect::from_min_size(corner, size).shrink(2.0);
            let builder = egui::UiBuilder::new().max_rect(cell).id_salt(("lane", index));
            ui.scope_builder(builder, |ui| {
                // The name gets its own strip, so it never covers the maze.
                ui.spacing_mut().item_spacing.y = 0.0;
                let strip = ui.allocate_space(egui::vec2(cell.width(), LANE_TITLE_HEIGHT)).1;
                ui.painter().rect_filled(strip, 0.0, background);
                ui.painter().text(
                    strip.left_center() + egui::vec2(6.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    lane.solver.to_string(),
                    egui::FontId::proportional(16.0),
                    text,
                );
                lane.canvas.show(ui, view);
            });
        }
    }

    /// Whether the primary button acts on cells instead of panning.
    fn drags_cells(&self) -> bool {
        match self.tab {
            Tab::Edit => true,
            Tab::Play => self.session.as_ref().is_some_and(|session| session.play.is_some()),
            _ => false,
        }
    }

    fn edit_tab(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &mut self.session else {
            ui.weak("Open, generate or draw a maze to edit it.");
            return;
        };
        if session.draft {
            ui.weak("Generate this grid, or draw on it yourself.");
            if ui
                .add_enabled(!session.is_running(), egui::Button::new("Draw by hand"))
                .clicked()
            {
                session.draw_by_hand();
            }
            return;
        }
        ui.weak("Drag to open cells. Hold Shift to block them. Right-drag to pan.");
        ui.horizontal_wrapped(|ui| {
            for (terrain, name) in
                [(Terrain::Plain, "Plain"), (Terrain::Mud, "Mud (5)"), (Terrain::Water, "Water (10)")]
            {
                ui.selectable_value(&mut self.brush, terrain, name);
            }
        });
        ui.weak("Only the a-star solvers avoid costly ground; a-star with dijkstra finds the cheapest route.");
        if ui.add_enabled(session.can_undo(), egui::Button::new("Undo")).clicked() {
            session.undo();
        }
        ui.weak("Save with the box in the toolbar.");
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        let mut theme = None;
        let custom = self.custom.is_some().then_some(themes::CUSTOM);
        egui::ComboBox::from_label("Theme")
            .selected_text(self.theme.as_str())
            .show_ui(ui, |ui| {
                for name in custom.into_iter().chain(themes::names()) {
                    if ui.selectable_label(self.theme == name, name).clicked() {
                        theme = Some(name);
                    }
                }
            });
        if let Some(name) = theme {
            self.set_theme(name);
        }

        ui.separator();
        ui.label("Animation effects");
        for effect in ArgEffect::value_variants() {
            let mut on = self.effects.0.contains(effect);
            if ui.checkbox(&mut on, effect.to_string()).changed() {
                if on {
                    self.effects.0.push(effect.clone());
                } else {
                    self.effects.0.retain(|e| e != effect);
                }
            }
        }

        ui.separator();
        ui.label("Presets");
        let mut chosen = None;
        for name in &self.presets {
            if ui.selectable_label(*name == self.preset_name, name).clicked() {
                chosen = Some(name.clone());
            }
        }
        if let Some(name) = chosen {
            self.load_preset(&name);
        }
        ui.add(egui::TextEdit::singleline(&mut self.preset_name).hint_text("Preset name"));
        let named = !self.preset_name.trim().is_empty();
        if ui.add_enabled(named, egui::Button::new("Save preset")).clicked() {
            self.save_preset();
        }
        ui.weak("Saves the Create, Solve and display settings. The same name is replaced.");
        #[cfg(not(target_arch = "wasm32"))]
        ui.horizontal_wrapped(|ui| {
            if ui.button("Export…").clicked() {
                self.export_preset_dialog();
            }
            if ui.button("Import…").clicked() {
                self.import_preset_dialog();
            }
        });
    }

    fn files_tab(&mut self, ui: &mut egui::Ui) {
        ui.label("Folder");
        let edited = ui.text_edit_singleline(&mut self.folder).lost_focus();
        let refresh = ui.button("Refresh").clicked();
        #[cfg(not(target_arch = "wasm32"))]
        if ui.button("Open…").clicked() {
            self.open_dialog(ui.ctx());
        }
        if refresh || edited && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.list_files();
        }
        ui.separator();

        let mut chosen = None;
        let current = self.session.as_ref().and_then(|session| session.path.as_ref());
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            if self.files.is_empty() {
                ui.weak("No .maze files here. You can also drop a file on the window.");
            }
            for path in &self.files {
                let name = path.file_stem().unwrap_or_default().to_string_lossy();
                if ui.selectable_label(current == Some(path), name).clicked() {
                    chosen = Some(path.clone());
                }
            }
        });
        if let Some(path) = chosen {
            self.request(ui.ctx(), Discard::Load(path));
        }
    }

    fn create_tab(&mut self, ui: &mut egui::Ui) {
        self.create.grid_ui(ui);
        if ui.button("New grid").clicked() {
            self.request(ui.ctx(), Discard::NewGrid);
        }
        ui.separator();

        let Some(session) = self.session.as_mut().filter(|session| session.draft) else {
            ui.weak("Make a new grid to generate a maze.");
            return;
        };
        self.create.generator_ui(ui);
        ui.weak("Click cells to add sources. Shift-click to set the destination.");
        if self.create.needs_destination() {
            ui.weak("This generator needs a destination.");
        }
        let options = self.create.options();
        let refusal = options.generator.refusal(&session.canvas.maze, session.selection.sources.len());
        if let Some(reason) = refusal {
            ui.label(format!("{} {reason}.", options.generator));
        }
        let ready = !session.is_running() && refusal.is_none() && options.can_start(&session.selection);
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(ready, egui::Button::new("Generate")).clicked() {
                session.generate(self.create.next_options());
            }
            if ui.add_enabled(ready, egui::Button::new("Animate (Space)")).clicked() {
                session.animate_generate(self.create.next_options());
            }
        });
    }

    fn solve_tab(&mut self, ui: &mut egui::Ui) {
        let changed = self.solve.ui(ui);
        ui.separator();
        let Some(session) = self.session.as_mut().filter(|session| !session.draft) else {
            ui.weak("Open or generate a maze to solve it.");
            return;
        };
        let options = self.solve.options();
        if changed && !session.is_running() {
            session.solve(options);
        }
        ui.weak("Click an open cell for the source. Shift-click for the destination.");
        ui.weak("Hold F to move an end with the pointer.");
        let ready = !session.is_running() && session.selection.endpoints().is_some();
        let mut export = false;
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(ready, egui::Button::new("Animate (Space)")).clicked() {
                session.animate_solve(options);
            }
            if ui.button("Clear").clicked() {
                session.clear_selection();
            }
            export = ui.add_enabled(ready, egui::Button::new("Export GIF")).clicked();
        });
        if let Some(report) = &session.report {
            ui.separator();
            if report.path.is_empty() {
                // Some solvers give up, or miss a route that is there.
                ui.label(if report.shortest == 0 {
                    "No path found."
                } else {
                    "This solver found no path, though there is one."
                });
            } else {
                ui.label(format!("Path of {} cells (shortest {}).", report.path.len(), report.shortest));
            }
            ui.label(format!("{} cells visited.", report.visited));
            if let Some((route, cheapest)) = report.cost {
                ui.label(format!("Costs {route} (cheapest {cheapest})."));
            }
            ui.label(format!("Solved in {:.2} ms.", report.elapsed.as_secs_f64() * 1000.0));
        }
        let solution = session.report.as_ref().map(|report| report.solution);
        if let Some(stats) = session.maze_stats() {
            ui.separator();
            ui.weak(format!(
                "{} open cells, {} dead ends, {} junctions, {} loops, corridors of {:.1}.",
                stats.open,
                stats.dead_ends,
                stats.junctions,
                stats.loops,
                stats.corridor_length()
            ));
            if let Some(solution) = solution.filter(|solution| solution.cells > 0) {
                ui.weak(format!(
                    "Solution: {:.1}% of open cells, {} turns, {} branches.",
                    100.0 * ratio(solution.cells, stats.open),
                    solution.turns,
                    solution.branches
                ));
            }
        }
        if export {
            self.export_gif();
        }
    }

    fn playback(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(race) = &mut self.race {
                let pause = if race.paused { "Resume" } else { "Pause" };
                if ui.add_enabled(race.is_running(), egui::Button::new(pause)).clicked() {
                    race.paused = !race.paused;
                }
                speed_slider(ui, &mut self.speed);
                return;
            }
            let Some(session) = &mut self.session else { return };
            let running = session.is_running();
            let pause = if session.is_paused() { "Resume" } else { "Pause" };
            if ui.add_enabled(running, egui::Button::new(pause)).clicked() {
                session.toggle_pause();
            }
            let stepping = running && session.is_paused();
            if ui.add_enabled(session.can_step_back(), egui::Button::new("Back (,)")).clicked() {
                session.step_back();
            }
            if ui.add_enabled(stepping, egui::Button::new("Step (.)")).clicked() {
                session.step();
                ui.ctx().request_repaint();
            }
            if ui.button("Reset (R)").clicked() {
                session.stop();
            }
            speed_slider(ui, &mut self.speed);
            if session.steps > 0 {
                ui.label(format!("{} steps", session.steps));
            }
            if let Some(message) = &session.message {
                ui.label(message);
            }
        });
    }

    fn status(&self, ui: &mut egui::Ui, cell: Option<(usize, usize)>) {
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
            return;
        }
        if let Some(notice) = &self.notice
            && cell.is_none()
        {
            ui.label(notice);
            return;
        }
        let Some(session) = &self.session else { return };
        let maze = &session.canvas.maze;
        let name = match &session.path {
            _ if session.draft => "new grid".to_owned(),
            Some(path) if !session.unsaved => path.display().to_string(),
            _ => "not saved".to_owned(),
        };
        let mut text = format!(
            "{name}  |  {}  |  {} x {}  |  {:.0}%",
            maze.unit_shape,
            maze.rows(),
            maze.cols(),
            session.canvas.scale() * 100.0
        );
        if let Some((row, col)) = cell {
            text += &format!("  |  cell {row},{col}");
        }
        ui.add(egui::Label::new(text).truncate());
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
        self.take_dropped_file(ui.ctx());
        if let Some(size) = ui.input(|i| i.viewport().inner_rect.map(|rect| rect.size())) {
            self.settings.set_window([size.x, size.y]);
        }
        if ui.input(|i| i.viewport().close_requested())
            && !self.close_confirmed
            && self.session.as_ref().is_some_and(|session| session.unsaved)
        {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.confirm = Some(Discard::Close);
        }
        // A GIF being written has no input to wake the window with.
        if self.notice.as_deref() == Some("Writing the GIF…") {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
        }
        if let Ok(saved) = self.captured.1.try_recv() {
            match saved {
                Ok(path) => self.notice = Some(format!("Saved {}", path.display())),
                Err(error) => self.error = Some(error),
            }
        }
        if self.confirm.is_none() {
            self.shortcuts(ui);
        }

        let options = self.solve.options();
        if let Some(session) = &mut self.session {
            // A long pause between frames must not turn into a burst of steps.
            let elapsed = ui.input(|i| i.stable_dt).min(0.1);
            session.tick(self.speed * elapsed, options);
            if let Some(race) = &mut self.race {
                race.tick(self.speed * elapsed, &session.selection);
            }
        }

        egui::Panel::top("toolbar").show(ui, |ui| self.toolbar(ui));
        egui::Panel::left("side")
            .default_size(SIDE_WIDTH)
            .show(ui, |ui| self.side_panel(ui));

        // The status row is filled after the canvas has reported the hovered cell.
        let mut status = None;
        egui::Panel::bottom("bottom").show(ui, |ui| {
            self.playback(ui);
            let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
            status = Some(ui.allocate_space(size).1);
        });

        let view = canvas::View {
            perimeter: self.show_perimeter,
            painting: self.drags_cells(),
            effects: self.effects.options(),
            light: self
                .session
                .as_ref()
                .and_then(Session::focus)
                .filter(|_| !self.effects.0.is_empty())
                .map(|cell| Light {
                    cell,
                    time: ui.input(|i| i.time) as f32,
                    glow: canvas::color(self.scheme.color_visiting_peak),
                }),
        };
        let mut pointed = canvas::Pointed::default();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| match &mut self.session {
                _ if self.race.is_some() => {
                    self.canvas_area = ui.available_rect_before_wrap();
                    self.show_race(ui, &view);
                }
                Some(session) => {
                    self.canvas_area = ui.available_rect_before_wrap();
                    pointed = session.canvas.show(ui, &view);
                }
                None => {
                    ui.painter()
                        .rect_filled(ui.max_rect(), 0.0, canvas::color(self.scheme.color_bg));
                    ui.centered_and_justified(|ui| ui.label("Open a maze file or make a new grid."));
                }
            });

        if let Some(cell) = pointed.clicked
            && let Some(session) = &mut self.session
            && !(self.tab == Tab::Play && view.painting)
        {
            let shift = ui.input(|i| i.modifiers.shift);
            match self.tab {
                Tab::Files | Tab::Edit | Tab::Settings => {}
                Tab::Create => session.pick_for_generation(cell, shift),
                Tab::Solve | Tab::Race | Tab::Play => session.pick_for_solving(cell, shift, self.solve.options()),
            }
            ui.ctx().request_repaint();
        }

        // Holding F drags the source, or with Shift the destination, along with the pointer.
        if self.tab == Tab::Solve
            && !ui.ctx().egui_wants_keyboard_input()
            && ui.input(|i| i.key_down(egui::Key::F))
            && let Some(cell) = pointed.hovered
            && let Some(session) = &mut self.session
        {
            let shift = ui.input(|i| i.modifiers.shift);
            let current = if shift {
                session.selection.destination
            } else {
                session.selection.source()
            };
            if current.is_none_or(|node| (node.row, node.col) != cell) {
                session.pick_for_solving(cell, shift, self.solve.options());
                ui.ctx().request_repaint();
            }
        }

        if let Some(session) = &mut self.session
            && view.painting
            && self.tab == Tab::Play
        {
            for &cell in &pointed.painted {
                session.play_to(cell);
                ui.ctx().request_repaint();
            }
        }

        self.record_time();

        if let Some(session) = &mut self.session
            && view.painting
            && self.tab == Tab::Edit
        {
            let value = if ui.input(|i| i.modifiers.shift) { BLOCK } else { OPEN };
            for &cell in &pointed.painted {
                session.paint(cell, value, self.brush);
            }
            if pointed.stroke_ended {
                session.end_stroke();
            }
            if !pointed.painted.is_empty() {
                ui.ctx().request_repaint();
            }
        }

        self.confirm_dialog(ui.ctx());

        if let Some(rect) = status {
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| self.status(ui, pointed.hovered));
        }
        // Effects keep moving while a run is paused.
        if self.race.as_ref().is_some_and(|race| race.is_running() && !race.paused) {
            ui.ctx().request_repaint();
        }
        if view.light.is_some() || self.session.as_ref().is_some_and(Session::is_busy) {
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let options = Options {
            maze: None,
            scheme: None,
            show_perimeter: false,
        };
        App::new(options, settings::Settings::default())
    }

    #[test]
    fn the_folder_and_theme_are_remembered() {
        let folder = std::env::temp_dir().display().to_string();
        let remembered = settings::Settings {
            folder: Some(folder.clone()),
            theme: Some("parchment".to_owned()),
            ..Default::default()
        };
        let options = Options {
            maze: None,
            scheme: None,
            show_perimeter: false,
        };
        let mut app = App::new(options, remembered.clone());
        assert_eq!((app.folder.as_str(), app.theme.as_str()), (folder.as_str(), "parchment"));
        assert_eq!(app.current_settings(), remembered);
        app.set_theme("rose-day");
        assert_eq!(app.current_settings().theme.as_deref(), Some("rose-day"));

        let given = Options {
            maze: None,
            scheme: Some(ColorScheme::default()),
            show_perimeter: false,
        };
        assert_eq!(App::new(given, remembered).theme, themes::CUSTOM);
    }

    /// Lays out every panel once, without a window.
    fn draw(app: &mut App) {
        for tab in [Tab::Files, Tab::Create, Tab::Solve, Tab::Race, Tab::Play, Tab::Edit, Tab::Settings] {
            app.tab = tab;
            egui::__run_test_ui(|ui| {
                app.toolbar(ui);
                app.side_panel(ui);
                app.playback(ui);
                app.status(ui, Some((0, 0)));
                app.shortcuts(ui);
            });
        }
    }

    #[test]
    fn a_solve_can_be_exported_as_a_gif() {
        let folder = std::env::temp_dir().join(format!("amazeing-app-gif-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let mut app = app();
        app.export_gif();
        app.show(folder.join("m.maze"), Maze::new(crate::maze::UnitShape::Square, 4, 4, OPEN));
        app.export_gif();
        assert!(app.notice.is_none(), "nothing to animate without both ends");

        let options = app.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((3, 3), true, options);
        app.export_gif();
        let written = app.captured.1.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
        assert_eq!(written, Ok(folder.join("m.gif")));
        app.export_gif();
        assert!(app.error.as_deref().unwrap().contains("exists"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_race_starts_draws_and_closes_with_its_maze() {
        let mut app = app();
        let maze = || Maze::new(crate::maze::UnitShape::Hexagon, 5, 5, OPEN);
        app.show(PathBuf::from("r.maze"), maze());
        app.tab = Tab::Race;
        app.start_race();
        assert!(app.race.is_none() && app.error.is_some());

        let options = app.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((4, 4), true, options);
        app.racers = SolverKind::value_variants()[..4].to_vec();
        app.start_race();
        assert_eq!(app.race.as_ref().unwrap().lanes.len(), 4);
        let view = canvas::View {
            perimeter: true,
            painting: false,
            effects: app.effects.options(),
            light: None,
        };
        egui::__run_test_ui(|ui| {
            app.race_tab(ui);
            app.playback(ui);
            app.show_race(ui, &view);
        });
        app.set_theme("parchment");
        app.show(PathBuf::from("other.maze"), maze());
        assert!(app.race.is_none());
    }

    #[test]
    fn play_takes_over_dragging_and_a_bad_mask_keeps_the_maze() {
        let mut app = app();
        app.show(PathBuf::from("p.maze"), Maze::new(crate::maze::UnitShape::Square, 3, 3, OPEN));
        app.tab = Tab::Play;
        assert!(!app.drags_cells());
        let options = app.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((2, 2), true, options);
        session.start_play();
        assert!(app.drags_cells());
        egui::__run_test_ui(|ui| app.play_tab(ui));

        app.create.mask = "/no/such/mask.png".to_owned();
        app.new_grid();
        assert!(app.error.is_some());
        assert!(!app.session.as_ref().unwrap().draft);
    }

    #[test]
    fn a_code_opens_its_maze_and_a_finished_walk_is_remembered() {
        let mut app = app();
        app.tab = Tab::Play;
        app.open_challenge("m1;square;1x3;0.0;0.2;3o");
        let session = app.session.as_mut().unwrap();
        session.start_play();
        session.play_to((0, 1));
        app.record_time();
        assert!(app.settings.best.is_empty(), "not there yet");
        app.session.as_mut().unwrap().play_to((0, 2));
        app.record_time();
        assert_eq!(app.settings.best.len(), 1);
        egui::__run_test_ui(|ui| app.play_tab(ui));

        app.open_challenge("nonsense");
        assert!(app.error.is_some() && app.session.is_some(), "the maze stays");
    }

    #[test]
    fn no_tab_makes_the_side_panel_wider() {
        // The panel's width less its margins.
        const CONTENT_WIDTH: f32 = SIDE_WIDTH - 16.0;
        let mut app = app();
        app.show(PathBuf::from("w.maze"), Maze::new(crate::maze::UnitShape::Square, 5, 5, OPEN));
        let options = app.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((4, 4), true, options);
        app.solve.solver = SolverKind::WeightedAStar;
        app.racers = vec![SolverKind::Bfs, SolverKind::WeightedAStar];
        app.start_race();
        let draft = |app: &mut App| {
            app.create.rows = 9;
            app.create.cols = 9;
            app.new_grid();
        };
        let check = |app: &mut App, tabs: &[Tab]| {
            for &tab in tabs {
                app.tab = tab;
                let mut width = 0.0;
                egui::__run_test_ui(|ui| {
                    let area = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(CONTENT_WIDTH, 2000.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                        app.side_panel(ui);
                        width = ui.min_rect().width();
                    });
                });
                assert!(width <= CONTENT_WIDTH + 0.5, "tab {} is {width} wide", tab as u8);
            }
        };
        check(&mut app, &[Tab::Race, Tab::Files, Tab::Solve, Tab::Play, Tab::Edit, Tab::Settings]);
        draft(&mut app);
        check(&mut app, &[Tab::Create]);
    }

    #[test]
    fn panels_draw_in_every_state() {
        let mut app = app();
        draw(&mut app);
        app.create.rows = 9;
        app.create.cols = 9;
        app.new_grid();
        draw(&mut app);

        let session = app.session.as_mut().unwrap();
        session.pick_for_generation((4, 4), false);
        session.animate_generate(app.create.next_options());
        session.toggle_pause();
        draw(&mut app);

        let maze = Maze::new(crate::maze::UnitShape::Square, 4, 4, OPEN);
        app.show(PathBuf::from("open.maze"), maze);
        app.solve.heatmap = Some(crate::engine::HeatKind::Order);
        app.solve.all_paths = true;
        let options = app.solve.options();
        let session = app.session.as_mut().unwrap();
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((3, 3), true, options);
        draw(&mut app);
    }
}
