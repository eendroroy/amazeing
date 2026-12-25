//! Opening, saving and exporting: dialogs, files, pictures, GIFs, presets and themes, and the
//! blank grids that new mazes start from.

use super::*;
use crate::micromouse;

/// Why a maze, the settings, a picture or a GIF was not written, or a folder not listed; worded in
/// `gui/errors.rs`.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum SaveError {
    /// The file could not be written.
    Save { path: PathBuf, error: String },
    /// The path names a micromouse map, which cannot hold this maze.
    NotMicromouse,
    /// The folder could not be listed.
    List { folder: PathBuf, error: String },
    /// The settings could not be put into words.
    Encode(String),
    /// The PNG could not be encoded or written.
    Image(String),
    /// The GIF could not be drawn or written.
    Gif(crate::animation::GifError),
    /// The browser would not keep or offer it.
    #[cfg(target_arch = "wasm32")]
    Browser(crate::web::WebError),
}

impl SaveError {
    pub(super) fn save(path: &Path, error: &dyn std::fmt::Display) -> Self {
        Self::Save {
            path: path.to_owned(),
            error: error.to_string(),
        }
    }
}

/// The blank grid shown at start, which fills the canvas for as long as it is untouched.
pub(super) struct StartGrid {
    /// The settings it was made from last.
    made: panels::GridKey,
    /// The rows and columns it first had, whose number of cells every filling keeps to.
    asked: (usize, usize),
    /// The canvas's size in the frame before.
    canvas: Option<egui::Vec2>,
    /// The canvas's size it was last laid out to fill.
    fills: Option<egui::Vec2>,
}

impl StartGrid {
    pub(super) fn of(made: panels::GridKey) -> Self {
        Self {
            asked: (made.1, made.2),
            made,
            canvas: None,
            fills: None,
        }
    }
}

impl App {
    /// Asks for a maze file and opens it.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn open_dialog(&mut self, ctx: &egui::Context) {
        let dialog = rfd::FileDialog::new()
            .add_filter(text::filter_maze(), &["maze", micromouse::EXTENSION])
            .set_directory(&self.library.folder);
        if let Some(path) = dialog.pick_file() {
            self.request(ctx, Discard::Load(path));
        }
    }

    /// Asks the browser for a maze file, which it reads in its own time, as one dropped on the page.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn open_dialog(&mut self, ctx: &egui::Context) {
        // A phone greys out the kinds it does not know, and a maze file is one of them.
        let kinds = if super::coarse_pointer() {
            String::new()
        } else {
            format!(".maze,.{}", micromouse::EXTENSION)
        };
        let (sender, context) = (self.library.read.0.clone(), ctx.clone());
        crate::web::pick_file(&kinds, move |name, contents| {
            let _ = sender.send((name.into(), contents));
            context.request_repaint();
        });
    }

    /// Asks where to save the maze. The dialog itself confirms replacing a file.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn save_dialog(&mut self) {
        let current = PathBuf::from(self.library.save_as.trim());
        let name = current
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (maze, map) = ((text::filter_maze(), "maze"), (text::filter_micromouse(), micromouse::EXTENSION));
        // The name's own format comes first, since a dialog starts with that one.
        let filters = match self.fits_micromouse() {
            true if micromouse::is_map_path(&current) => vec![map, maze],
            true => vec![maze, map],
            false => vec![maze],
        };
        let mut dialog = rfd::FileDialog::new().set_directory(&self.library.folder).set_file_name(name);
        for (label, extension) in filters {
            dialog = dialog.add_filter(label, &[extension]);
        }
        if let Some(path) = dialog.save_file() {
            self.library.save_as = path.display().to_string();
            self.library.overwrite = Some(path);
            self.save();
        }
    }

    /// Whether a micromouse map can hold the maze shown.
    pub(super) fn fits_micromouse(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| micromouse::fits(session.canvas.maze()))
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn export_preset_dialog(&mut self) {
        let name = format!("{}.toml", self.library.preset_name.trim());
        let dialog = rfd::FileDialog::new()
            .add_filter(text::filter_preset(), &["toml"])
            .set_file_name(name);
        if let Some(path) = dialog.save_file() {
            let look = self.look();
            match presets::save_to(&path, &self.forms.create, &self.forms.solve, &look) {
                Ok(()) => self.prompts.notice = Some(text::exported(&path)),
                Err(error) => self.prompts.error = Some(error.to_string()),
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn import_preset_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new().add_filter(text::filter_preset(), &["toml"]).pick_file() {
            let read = presets::load_from(&path);
            self.apply_preset(read);
        }
    }

    pub(super) fn list_files(&mut self) {
        match maze_files(Path::new(&self.library.folder)) {
            Ok(files) => {
                self.library.files = files;
                self.prompts.error = None;
            }
            Err(error) => {
                self.library.files.clear();
                self.prompts.error = Some(error.to_string());
            }
        }
    }

    pub(super) fn show(&mut self, path: PathBuf, maze: Maze) {
        let name = path.display().to_string();
        self.show_session(Session::open(path, maze, &self.style.scheme), name);
    }

    /// Shows a maze that is there already, to be saved as `save_as`.
    pub(super) fn show_session(&mut self, session: Session, save_as: String) {
        self.stop_recording();
        self.forget_walkers();
        self.library.save_as = save_as;
        self.session = Some(session);
        self.forms.shown_grid = None;
        self.race = None;
        self.library.overwrite = None;
        self.prompts.error = None;
        // An opened maze is there to be solved, or on Mouse to be run if the mouse can.
        if self.tab != Tab::Mouse || self.mouse_refusal().is_some() {
            self.tab = Tab::Solve;
        }
        self.enter_tab();
    }

    /// Shows the maze at `path`; on failure the current one stays.
    pub(super) fn load(&mut self, path: PathBuf) {
        match load_maze_from_file(&path) {
            Ok(maze) => self.show(path, maze),
            Err(error) => self.prompts.error = Some(error.to_string()),
        }
    }

    /// Shows a built-in sample. Saving it asks where, starting in the listed folder.
    pub(super) fn open_sample(&mut self, name: &str) {
        let Some(text) = crate::samples::text(Path::new(name)) else { return };
        match crate::file::parse_maze(text) {
            Ok(maze) => {
                self.show(PathBuf::from(name), maze);
                self.library.save_as = Path::new(&self.library.folder).join(name).display().to_string();
            }
            Err(error) => self.prompts.error = Some(text::invalid_sample(name, &error.to_string())),
        }
    }

    /// Whether `path` may be written; an existing other file needs a second request.
    pub(super) fn may_write(&mut self, path: &Path, own: bool) -> bool {
        if path.exists() && !own && self.library.overwrite.as_deref() != Some(path) {
            self.prompts.error = Some(text::exists_press_again(path));
            self.library.overwrite = Some(path.to_owned());
            return false;
        }
        self.library.overwrite = None;
        self.prompts.error = None;
        true
    }

    pub(super) fn export_svg(&mut self) {
        let path = PathBuf::from(self.library.save_as.trim()).with_extension("svg");
        if self.session.is_none() || !self.may_write(&path, false) {
            return;
        }
        let Some(session) = &self.session else { return };
        let look = crate::svg::Look {
            zoom: 1.0,
            perimeter: self.style.show_perimeter,
            seam_marks: self.style.seam_marks,
            thin_walls: self.style.thin_walls,
            walls_only: self.style.walls_only,
            wall_width: self.style.wall_width,
        };
        let svg = to_svg(session.canvas.maze(), &self.style.scheme, look, session.route(), &session.view.heat);
        match write_bytes(&path, svg.as_bytes()) {
            Ok(()) => self.prompts.notice = Some(text::exported(&path)),
            Err(error) => self.prompts.error = Some(text::could_not_write(&path, &error)),
        }
    }

    /// Writes the picked solve, or the race on screen, as an animated GIF next to the maze, on a
    /// background thread.
    pub(super) fn export_gif(&mut self) {
        let path = PathBuf::from(self.library.save_as.trim()).with_extension("gif");
        let Some((maze, (source, destination))) = self
            .session
            .as_ref()
            .and_then(|s| Some((s.canvas.maze().clone(), s.selection().endpoints()?)))
        else {
            return;
        };
        if !self.may_write(&path, false) {
            return;
        }
        let (scheme, perimeter) = (self.style.scheme.clone(), self.style.show_perimeter);
        let seam_marks = self.style.seam_marks;
        let walls_only = self.style.walls_only;
        let (thin_walls, wall_width) = (self.style.thin_walls, self.style.wall_width);
        let lanes = self.race.as_ref().map(Race::lane_options);
        let (options, done) = (self.forms.solve.options(), self.snapshot.saved.0.clone());
        let effects = self.gif_effects();
        self.prompts.notice = Some(text::writing_gif().to_owned());
        in_background(move || {
            let columns = animation::columns(lanes.as_ref().map_or(1, Vec::len));
            let style = animation::Style {
                scheme: &scheme,
                // Lanes side by side share the width one maze would have.
                zoom: (gif_zoom(&maze) / columns as f32).max(0.1),
                perimeter,
                seam_marks,
                thin_walls,
                walls_only,
                wall_width,
                frames: 200,
                effects,
            };
            let written = match &lanes {
                Some(lanes) => animation::race_gif(&path, &maze, source, destination, lanes, &style),
                None => animation::solve_gif(&path, &maze, source, destination, &options, &style),
            };
            let _ = done.send(written.map(|()| path).map_err(SaveError::Gif));
        });
    }

    /// Writes how the maze on screen was made as an animated GIF next to the maze, on a background
    /// thread, by making it again from the same grid, picks and seed.
    pub(super) fn export_generation_gif(&mut self) {
        let path = PathBuf::from(self.library.save_as.trim()).with_extension("gif");
        let Some((recipe, maze, selection)) = self
            .session
            .as_ref()
            .and_then(|s| Some((s.recipe.clone()?, s.canvas.maze().clone(), s.selection().clone())))
        else {
            return;
        };
        if !self.may_write(&path, false) {
            return;
        }
        let (scheme, perimeter) = (self.style.scheme.clone(), self.style.show_perimeter);
        let done = self.snapshot.saved.0.clone();
        let walls_only = self.style.walls_only;
        let wall_width = self.style.wall_width;
        self.prompts.notice = Some(text::writing_gif().to_owned());
        in_background(move || {
            let style = animation::Style {
                scheme: &scheme,
                zoom: gif_zoom(&maze),
                perimeter,
                seam_marks: false,
                thin_walls: false,
                walls_only,
                wall_width,
                frames: 200,
                effects: animation::GifEffects::default(),
            };
            let ends = (selection.sources.as_slice(), selection.destination);
            let written =
                animation::generation_gif(&path, &recipe.blank, &recipe.selection, recipe.options, ends, &style);
            let _ = done.send(written.map(|()| path).map_err(SaveError::Gif));
        });
    }

    /// The effects a GIF draws, from those chosen.
    pub(super) fn gif_effects(&self) -> animation::GifEffects {
        let names = self.style.effects.names();
        animation::GifEffects::from_names(&names, self.style.effect_strength, &self.style.scheme)
    }

    pub(super) fn save_image(&mut self, ctx: &egui::Context) {
        if self.on_canvas().is_none() {
            return;
        }
        // The picture is of the window, so nothing may lie over the maze.
        super::status::close_list(ctx);
        self.snapshot.clear = super::pages::PICTURE_FRAMES;
        ctx.request_repaint();
        let Some(session) = self.on_canvas() else { return };
        let millis = web_time::SystemTime::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_millis());
        let maze = session.canvas.maze();
        let name = format!("maze_{millis}_{}_{}.png", maze.rows(), maze.cols());
        capture::save_png(ctx, self.snapshot.area, PathBuf::from(name), self.snapshot.saved.0.clone());
    }

    /// Lays the blank grid shown at start out to fill the canvas, as **Fill** does, and again whenever the
    /// canvas changes size, until anything is done to the grid.
    pub(super) fn fill_start_grid(&mut self, ctx: &egui::Context) {
        let Some(mut start) = self.start_grid.take() else { return };
        let area = self.snapshot.area.size();
        if self.tab != Tab::Build || self.view_locked() {
            self.start_grid = Some(start);
            return;
        }
        if !self.start_grid_untouched(&start) {
            return;
        }
        // The panels may still be moving; wait for the canvas to settle, drawing again until it has, since nothing
        // else may ask for another frame.
        let settled = self.snapshot.area.is_positive() && start.canvas.replace(area) == Some(area);
        if !settled || start.fills == Some(area) {
            if !settled {
                ctx.request_repaint();
            }
            self.start_grid = Some(start);
            return;
        }
        start.fills = Some(area);
        let (mut rows, mut cols) = start.asked;
        // A small touch screen starts with fewer, larger cells, big enough to tap.
        if self.style.touch {
            let most = (area.x / TOUCH_CELL) * (area.y / TOUCH_CELL);
            let shrink = (most / (rows * cols) as f32).sqrt().min(1.0);
            rows = ((rows as f32 * shrink).round() as usize).max(2);
            cols = ((cols as f32 * shrink).round() as usize).max(2);
        }
        if let Some(size) = self.forms.create.filling((rows, cols), area)
            && size != (self.forms.create.rows, self.forms.create.cols)
        {
            (self.forms.create.rows, self.forms.create.cols) = size;
            self.new_grid();
            start.made = self.grid_key();
            ctx.request_repaint();
        }
        self.start_grid = Some(start);
    }

    /// Whether nobody has drawn on the grid shown at start, picked an end, moved it, or asked for another.
    fn start_grid_untouched(&self, start: &StartGrid) -> bool {
        self.race.is_none()
            && self.grid_key() == start.made
            && self.forms.shown_grid.as_ref() == Some(&start.made)
            && self.session.as_ref().is_some_and(|session| {
                let picked = session.selection();
                session.draft()
                    && !session.is_running()
                    && picked.sources.is_empty()
                    && picked.destination.is_none()
                    && session.canvas.is_fitted()
            })
    }

    /// Shows a blank grid from the Build settings. Returns whether it could.
    pub(super) fn new_grid(&mut self) -> bool {
        self.forget_walkers();
        let (shape, rows, cols) = (self.forms.create.shape, self.forms.create.rows, self.forms.create.cols);
        let session = match self.forms.create.blank() {
            Ok((blank, dropped)) => Session::draft_of(blank, dropped, &self.style.scheme),
            Err(error) => {
                self.prompts.error = Some(error.to_string());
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

    pub(super) fn save(&mut self) {
        let path = PathBuf::from(self.library.save_as.trim());
        let own = self
            .session
            .as_ref()
            .is_some_and(|session| session.path() == Some(path.as_path()));
        if self.session.is_none() || !self.may_write(&path, own) {
            return;
        }
        let Some(session) = &mut self.session else { return };
        match session.save(&path) {
            Ok(()) => {
                self.prompts.notice = Some(text::saved(&path));
                self.list_files();
            }
            Err(error) => self.prompts.error = Some(error.to_string()),
        }
    }

    /// Shows the theme and keeps it as the user's choice.
    pub(super) fn set_theme(&mut self, name: &str) {
        if !self.show_theme(name) {
            return;
        }
        self.style.theme_from_link = false;
        // A browser never closes the app, so it keeps the theme as soon as it changes.
        #[cfg(target_arch = "wasm32")]
        if let Err(error) = settings::store(&self.current_settings()) {
            self.prompts.error = Some(error.to_string());
        }
    }

    /// Shows the theme a link names, leaving the user's own to come back next time.
    pub(super) fn borrow_theme(&mut self, name: &str) {
        if self.show_theme(name) {
            self.style.theme_from_link = true;
        }
    }

    /// Whether there is a theme of that name to show.
    fn show_theme(&mut self, name: &str) -> bool {
        let scheme = if name == themes::CUSTOM {
            self.style.custom.clone()
        } else {
            themes::bundled(name)
        };
        let Some(scheme) = scheme else { return false };
        if let Some(session) = &mut self.session {
            session.canvas.set_scheme(&scheme);
        }
        if let Some(race) = &mut self.race {
            race.set_scheme(&scheme);
        }
        self.style.scheme = scheme;
        self.style.theme = name.to_owned();
        self.style.theme_group = themes::category(name);
        true
    }

    pub(super) fn save_preset(&mut self) {
        let Some(folder) = presets::folder() else {
            self.prompts.error = Some(text::no_preset_folder().to_owned());
            return;
        };
        let look = self.look();
        let name = self.library.preset_name.trim();
        match presets::save(&folder, name, &self.forms.create, &self.forms.solve, &look) {
            Ok(()) => {
                self.library.presets = presets::list(&folder);
                self.prompts.error = None;
            }
            Err(error) => self.prompts.error = Some(error.to_string()),
        }
    }

    pub(super) fn look(&self) -> Look {
        Look {
            theme: self.style.theme.clone(),
            effects: self.style.effects,
            effect_strength: self.style.effect_strength,
            speed: self.forms.speed,
            perimeter: self.style.show_perimeter,
            seam_marks: self.style.seam_marks,
            thin_walls: self.style.thin_walls,
            walls_only: self.style.walls_only,
            wall_width: self.style.wall_width,
        }
    }

    pub(super) fn load_preset(&mut self, name: &str) {
        let Some(folder) = presets::folder() else { return };
        if self.apply_preset(presets::load(&folder, name)) {
            self.library.preset_name = name.to_owned();
        }
    }

    pub(super) fn apply_preset(&mut self, read: Result<(CreateForm, SolveForm, Look), presets::PresetError>) -> bool {
        if self.build_watched() {
            self.prompts.error = Some(text::locked().to_owned());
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
                self.style.seam_marks = look.seam_marks;
                self.style.thin_walls = look.thin_walls;
                self.style.walls_only = look.walls_only;
                self.style.wall_width = look.wall_width;
                self.prompts.error = None;
                true
            }
            Err(error) => {
                self.prompts.error = Some(error.to_string());
                false
            }
        }
    }
}
