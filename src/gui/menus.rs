//! The menus of the top bar, what each tool does and the small windows the menus open.

use super::reasons::DisabledReason;
use super::text;
use super::{App, Discard, Tab};
use crate::maze::{BLOCK, OPEN, Terrain};
use crate::micromouse;
use eframe::egui;

/// How far below the top bar its menus open, in points.
pub(super) const MENU_GAP: f32 = 4.0;

/// Opens a menu a little below `response`, a button of the top bar, rather than against it. Like egui's own menu
/// buttons, hovering it while another menu of the bar is open switches to it.
pub(super) fn menu_from(response: &egui::Response, content: impl FnOnce(&mut egui::Ui)) {
    use egui::containers::menu::MenuConfig;
    let ctx = &response.ctx;
    let open_key = egui::Id::unique("open bar menu");
    let config = MenuConfig::new();
    let mut menu = egui::Popup::menu(response).gap(MENU_GAP);
    let id = menu.get_id();
    if response.hovered() && !response.clicked() {
        let open = ctx.data(|d| d.get_temp::<egui::Id>(open_key));
        if open.is_some_and(|open| open != id && egui::Popup::is_id_open(ctx, open)) {
            menu = menu.open_memory(Some(egui::SetOpenCommand::Bool(true)));
        }
    }
    let info = egui::UiStackInfo::new(egui::UiKind::Menu).with_tag_value(MenuConfig::MENU_CONFIG_TAG, config.clone());
    let shown = menu
        .close_behavior(config.close_behavior)
        .style(config.style)
        .info(info)
        .show(content);
    if shown.is_some() {
        ctx.data_mut(|d| d.insert_temp(open_key, id));
    }
}

/// What a click or drag on the maze does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Tool {
    Start,
    Goal,
    Open,
    Wall,
    Mud,
    Water,
    Erase,
}

/// A tool's name in the language shown.
type Name = fn() -> &'static str;

impl Tool {
    /// Each tool with its name, looked up when shown, and its key.
    pub(super) const ALL: [(Tool, Name, egui::Key); 7] = [
        (Tool::Start, text::tool_start, egui::Key::S),
        (Tool::Goal, text::tool_goal, egui::Key::G),
        (Tool::Open, text::tool_open, egui::Key::O),
        (Tool::Wall, text::tool_wall, egui::Key::W),
        (Tool::Mud, text::tool_mud, egui::Key::M),
        (Tool::Water, text::tool_water, egui::Key::A),
        (Tool::Erase, text::tool_erase, egui::Key::E),
    ];

    pub(super) fn edits(self) -> bool {
        matches!(self, Tool::Open | Tool::Wall | Tool::Mud | Tool::Water | Tool::Erase)
    }

    /// The value and terrain to paint, given the cell's present value; none to leave it.
    pub(super) fn paint(self, present: i8, shift: bool) -> Option<(i8, Terrain)> {
        match self {
            Tool::Open => Some((if shift { BLOCK } else { OPEN }, Terrain::Plain)),
            Tool::Wall => Some((BLOCK, Terrain::Plain)),
            Tool::Mud => Some((OPEN, Terrain::Mud)),
            Tool::Water => Some((OPEN, Terrain::Water)),
            Tool::Erase => (present == OPEN).then_some((OPEN, Terrain::Plain)),
            Tool::Start | Tool::Goal => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Window {
    Library,
    Save,
    Print,
    Presets,
    Statistics,
    Help,
    Colours,
}

/// Each shortcut's keys and what they do.
fn shortcuts() -> [(&'static str, &'static str); 15] {
    [
        ("S G", text::keys_ends()),
        ("O W M A E", text::keys_tools()),
        ("Shift+click", text::keys_shift_click()),
        ("F, Shift+F", text::keys_drag()),
        ("Space", text::keys_space()),
        (". ,", text::keys_step()),
        ("R", text::keys_reset()),
        ("0", text::keys_fit()),
        ("F", text::keys_fill()),
        ("B", text::keys_panel()),
        ("Shift+B", text::keys_focus()),
        ("V", text::keys_view()),
        ("T", text::keys_text()),
        ("Ctrl/Cmd+S", text::keys_save()),
        ("Ctrl/Cmd+Z", text::keys_undo()),
    ]
}

impl App {
    /// Whether there is a maze that can be saved.
    pub(super) fn savable(&self) -> bool {
        self.session.as_ref().is_some_and(|s| !s.draft() && !s.is_running())
    }

    /// Saves to the maze's own file, or asks where.
    pub(super) fn save_or_ask(&mut self) {
        let own = self.session.as_ref().and_then(|s| s.path().map(std::path::Path::to_path_buf));
        match own {
            Some(path) if path.display().to_string() == self.library.save_as => self.save(),
            _ => self.window = Some(Window::Save),
        }
    }

    /// The maze's file name, or `Untitled` until it has one.
    pub(super) fn file_name(&self) -> Option<String> {
        let name = self.session.as_ref()?.path().and_then(|path| path.file_name());
        Some(name.map_or_else(|| text::untitled().to_owned(), |name| name.to_string_lossy().into_owned()))
    }

    /// The maze's file name, marked while it has unsaved changes.
    pub(super) fn title(&self) -> Option<String> {
        let unsaved = self.session.as_ref()?.unsaved();
        let mark = if unsaved { text::unsaved_mark() } else { "" };
        self.file_name().map(|name| format!("{name}{mark}"))
    }

    pub(super) fn fit(&mut self) {
        if self.view_locked() {
            return;
        }
        if let Some(session) = &mut self.session {
            session.canvas.fit();
        }
        super::race_fit(self.race.as_mut());
    }

    pub(super) fn file_menu(&mut self, ui: &mut egui::Ui) {
        #[cfg(not(target_arch = "wasm32"))]
        if ui.button(text::open_file()).clicked() {
            self.open_dialog(ui.ctx());
        }
        if ui.button(text::library_menu()).clicked() {
            self.list_files();
            self.window = Some(Window::Library);
        }
        ui.separator();
        let savable = self.savable();
        if ui.add_enabled(savable, egui::Button::new(text::save())).clicked() {
            self.save_or_ask();
        }
        if ui.add_enabled(savable, egui::Button::new(text::save_as_menu())).clicked() {
            self.window = Some(Window::Save);
        }
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            ui.menu_button(text::export(), |ui| {
                if ui.add_enabled(savable, egui::Button::new(text::export_svg())).clicked() {
                    self.export_svg();
                }
                let png = ui.add_enabled(self.on_canvas().is_some(), egui::Button::new(text::export_png()));
                if png.clicked() {
                    self.save_image(ui.ctx());
                }
                let ends = savable && self.session.as_ref().is_some_and(|s| s.selection().endpoints().is_some());
                let what = if self.race.is_some() {
                    text::export_gif_race()
                } else {
                    text::export_gif_solve()
                };
                let gif = ui.add_enabled(ends, egui::Button::new(what));
                if gif.on_disabled_reason(text::needs_ends()).clicked() {
                    self.export_gif();
                }
                let made = savable && self.session.as_ref().is_some_and(|s| s.recipe.is_some());
                let generation = ui.add_enabled(made, egui::Button::new(text::export_gif_generation()));
                if generation.on_disabled_reason(text::generation_needs_recipe()).clicked() {
                    self.export_generation_gif();
                }
                if ui.button(text::export_sheet()).clicked() {
                    self.window = Some(Window::Print);
                }
                ui.separator();
                let mut on = self.recorder.on;
                let record =
                    ui.add_enabled(!self.recorder.is_busy(), egui::Checkbox::new(&mut on, text::record_watched()));
                if record.on_disabled_reason(text::recorder_busy()).changed() {
                    self.recorder.on = on;
                }
            });
        });
        ui.separator();
        if ui.button(text::presets_menu()).clicked() {
            self.window = Some(Window::Presets);
        }
    }

    pub(super) fn edit_menu(&mut self, ui: &mut egui::Ui) {
        let undo = self.on_canvas().is_some_and(|s| s.can_undo());
        let redo = self.on_canvas().is_some_and(|s| s.can_redo());
        if ui.add_enabled(undo, egui::Button::new(text::undo())).clicked()
            && let Some(session) = &mut self.session
        {
            session.undo();
            self.refresh_comparison();
        }
        if ui.add_enabled(redo, egui::Button::new(text::redo())).clicked()
            && let Some(session) = &mut self.session
        {
            session.redo();
            self.refresh_comparison();
        }
        if ui.button(text::maze_code_menu()).clicked() {
            self.open_code();
        }
        let picked = self
            .on_canvas()
            .is_some_and(|s| !s.selection().sources.is_empty() || s.selection().destination.is_some());
        if ui.add_enabled(picked, egui::Button::new(text::clear_ends())).clicked()
            && let Some(session) = &mut self.session
        {
            session.clear_selection();
            self.race = None;
        }
    }

    /// What a click on the maze will do, or for `touch` what a tap will: one short line with no keys, Shift or
    /// right-drag.
    pub(super) fn hint(&self, touch: bool) -> &'static str {
        if self.mouse_waits() {
            return text::mouse_needs_rooms();
        }
        let Some(session) = &self.session else {
            return if touch { text::hint_empty_narrow() } else { text::hint_empty() };
        };
        if let Some(race) = &self.race {
            return match (race.instant, touch) {
                (true, false) => text::hint_comparing(),
                (true, true) => text::hint_comparing_narrow(),
                (false, false) => text::hint_racing(),
                (false, true) => text::hint_racing_narrow(),
            };
        }
        if self.tab == Tab::Snake {
            return if touch { text::hint_snake_narrow() } else { text::hint_snake() };
        }
        if self.tab == Tab::Mouse {
            return text::hint_mouse();
        }
        if touch {
            return match self.tool {
                Tool::Start if self.tab == Tab::Build && session.draft() => text::hint_pick_start_narrow(),
                Tool::Start => text::hint_start_narrow(),
                Tool::Goal => text::hint_goal_narrow(),
                Tool::Open => text::hint_open_narrow(),
                Tool::Wall => text::hint_wall_narrow(),
                Tool::Mud => text::hint_mud_narrow(),
                Tool::Water => text::hint_water_narrow(),
                Tool::Erase => text::hint_erase_narrow(),
            };
        }
        match self.tool {
            Tool::Start if self.tab == Tab::Build && session.draft() => text::hint_pick_start(),
            Tool::Start => text::hint_start(),
            Tool::Goal => text::hint_goal(),
            Tool::Open => text::hint_open(),
            Tool::Wall => text::hint_wall(),
            Tool::Mud => text::hint_mud(),
            Tool::Water => text::hint_water(),
            Tool::Erase => text::hint_erase(),
        }
    }

    pub(super) fn windows(&mut self, ctx: &egui::Context) {
        let Some(window) = self.window else { return };
        let title = match window {
            Window::Library => text::window_library(),
            Window::Save => text::window_save(),
            Window::Print => text::window_print(),
            Window::Presets => text::window_presets(),
            Window::Statistics => text::window_statistics(),
            Window::Help => text::shortcuts(),
            Window::Colours => text::window_colours(),
        };
        let mut open = true;
        let mut done = false;
        // Statistics grows with its table, one column per compared solver, up to the screen's width.
        let fit = window == Window::Statistics;
        egui::Window::new(title)
            .id(egui::Id::unique("menu window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(!fit)
            // The colours' descriptions want a wider window than the rest.
            .default_width(if window == Window::Colours { 480.0 } else { 340.0 })
            .max_width(if fit { ctx.content_rect().width() - 32.0 } else { f32::INFINITY })
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| match window {
                Window::Library => done = self.library_ui(ui),
                Window::Save => done = self.save_ui(ui),
                Window::Print => done = self.printing_ui(ui),
                Window::Presets => self.presets_ui(ui),
                Window::Statistics => self.statistics_ui(ui),
                Window::Colours => self.colours_ui(ui),
                Window::Help => {
                    egui::Grid::new("shortcuts").striped(true).show(ui, |ui| {
                        for (keys, action) in shortcuts() {
                            ui.strong(keys);
                            ui.label(action);
                            ui.end_row();
                        }
                    });
                }
            });
        // A window may have opened another one.
        if (done || !open) && self.window == Some(window) {
            self.window = None;
        }
    }

    /// Every colour of the theme in use: a swatch, its name, what it paints and its hex value.
    fn colours_ui(&mut self, ui: &mut egui::Ui) {
        ui.strong(super::text::theme_name(self.style.scheme.name_key()));
        egui::Grid::new("theme colours").striped(true).num_columns(3).show(ui, |ui| {
            for (hex, name, what) in super::themes::roles(&self.style.scheme) {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 16.0), egui::Sense::hover());
                let outline = ui.visuals().widgets.noninteractive.bg_stroke;
                ui.painter().rect_filled(rect, 3.0, super::canvas::color(hex));
                ui.painter().rect_stroke(rect, 3.0, outline, egui::StrokeKind::Outside);
                ui.strong(name).on_hover_text(format!("#{hex:06x}"));
                ui.label(what);
                ui.end_row();
            }
        });
    }

    fn library_ui(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label(text::folder());
        let edited = ui.text_edit_singleline(&mut self.library.folder).lost_focus();
        if edited && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.list_files();
        }
        ui.separator();
        let mut chosen = None;
        let current = self.session.as_ref().and_then(|session| session.path());
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            if self.library.files.is_empty() {
                ui.weak(text::no_maze_files());
            }
            for path in &self.library.files {
                let name = path.file_stem().unwrap_or_default().to_string_lossy();
                if ui.selectable_label(current == Some(path.as_path()), name).clicked() {
                    chosen = Some(path.clone());
                }
            }
        });
        let sample = samples_ui(ui, current);
        let picked = chosen.is_some() || sample.is_some();
        if let Some(path) = chosen {
            self.request(ui.ctx(), Discard::Load(path));
        } else if let Some(name) = sample {
            self.request(ui.ctx(), Discard::Sample(name));
        }
        picked
    }

    fn save_ui(&mut self, ui: &mut egui::Ui) -> bool {
        ui.add(egui::TextEdit::singleline(&mut self.library.save_as).desired_width(f32::INFINITY));
        let path = std::path::PathBuf::from(self.library.save_as.trim());
        let mut map = micromouse::is_map_path(&path);
        if self.fits_micromouse()
            && ui
                .checkbox(&mut map, text::save_micromouse())
                .on_hover_text(text::save_micromouse_hint())
                .changed()
        {
            let extension = if map { micromouse::EXTENSION } else { "maze" };
            self.library.save_as = path.with_extension(extension).display().to_string();
        }
        let mut saved = false;
        ui.horizontal(|ui| {
            if ui.add_enabled(self.savable(), egui::Button::new(text::save())).clicked() {
                self.save();
                saved = self.prompts.error.is_none();
            }
            #[cfg(not(target_arch = "wasm32"))]
            if ui.button(text::choose()).clicked() {
                self.save_dialog();
                saved = self.prompts.error.is_none();
            }
        });
        if let Some(error) = &self.prompts.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        saved
    }

    fn presets_ui(&mut self, ui: &mut egui::Ui) {
        let mut chosen = None;
        let locked = self.build_watched();
        ui.add_enabled_ui(!locked, |ui| {
            for name in &self.library.presets {
                if ui.selectable_label(*name == self.library.preset_name, name).clicked() {
                    chosen = Some(name.clone());
                }
            }
        });
        if locked {
            ui.weak(text::locked());
        }
        if let Some(name) = chosen {
            self.load_preset(&name);
        }
        ui.add(egui::TextEdit::singleline(&mut self.library.preset_name).hint_text(text::preset_name()));
        let named = !self.library.preset_name.trim().is_empty();
        if ui.add_enabled(named, egui::Button::new(text::save_preset())).clicked() {
            self.save_preset();
        }
        ui.weak(text::preset_about());
        #[cfg(not(target_arch = "wasm32"))]
        ui.horizontal(|ui| {
            if ui.button(text::export_preset()).clicked() {
                self.export_preset_dialog();
            }
            if ui.button(text::import_preset()).clicked() {
                self.import_preset_dialog();
            }
        });
    }
}

/// The built-in samples, under the folder's files; returns the one clicked.
#[cfg(not(target_arch = "wasm32"))]
fn samples_ui(ui: &mut egui::Ui, current: Option<&std::path::Path>) -> Option<&'static str> {
    ui.separator();
    ui.label(text::samples());
    let mut clicked = None;
    for name in crate::samples::names() {
        let path = std::path::Path::new(name);
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        if ui.selectable_label(current.is_some_and(|shown| shown == path), stem).clicked() {
            clicked = Some(name);
        }
    }
    clicked
}

/// A browser lists the samples as its folder already.
#[cfg(target_arch = "wasm32")]
fn samples_ui(_: &mut egui::Ui, _: Option<&std::path::Path>) -> Option<&'static str> {
    None
}
