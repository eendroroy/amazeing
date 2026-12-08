//! The menu bar, the tools beside the maze and the small windows the menus open.

use super::{App, Discard, Tab, look, themes};
use crate::cli::ArgEffect;
use crate::engine::HeatKind;
use crate::geometry::walls::WALL_WIDTHS;
use crate::maze::{BLOCK, OPEN, Terrain};
use clap::ValueEnum;
use eframe::egui;

/// How far below the menu bar its menus open, in points.
const MENU_GAP: f32 = 4.0;

/// A menu of the menu bar, opened a little below the bar rather than against it. Like egui's own
/// menu buttons, hovering it while another menu of the bar is open switches to it.
fn bar_menu(ui: &mut egui::Ui, name: &str, content: impl FnOnce(&mut egui::Ui)) {
    use egui::containers::menu::MenuConfig;
    let open_key = ui.scope_id().with("open bar menu");
    let response = ui.button(name);
    // The bar's own config, which marks it a bar, would make each menu a bar too.
    let config = MenuConfig::new();
    let mut menu = egui::Popup::menu(&response).gap(MENU_GAP);
    let id = menu.get_id();
    if response.hovered() && !response.clicked() {
        let open = ui.data(|d| d.get_temp::<egui::Id>(open_key));
        if open.is_some_and(|open| open != id && egui::Popup::is_id_open(ui.ctx(), open)) {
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
        ui.data_mut(|d| d.insert_temp(open_key, id));
    }
}

/// The radius of the colour dot before a tool's name, in points.
const SWATCH_RADIUS: f32 = 4.5;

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

impl Tool {
    pub(super) const ALL: [(Tool, &str, egui::Key); 7] = [
        (Tool::Start, "Start", egui::Key::S),
        (Tool::Goal, "Goal", egui::Key::G),
        (Tool::Open, "Open", egui::Key::O),
        (Tool::Wall, "Wall", egui::Key::W),
        (Tool::Mud, "Mud", egui::Key::M),
        (Tool::Water, "Water", egui::Key::A),
        (Tool::Erase, "Erase", egui::Key::E),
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
    Presets,
    Statistics,
    Help,
}

const SHORTCUTS: [(&str, &str); 10] = [
    ("S G", "Start and goal tools"),
    ("O W M A E", "Open, wall, mud, water and erase tools"),
    ("Shift+click", "Set the goal"),
    ("F, Shift+F", "Drag the start or goal (Solve)"),
    ("Space", "Watch, pause or resume"),
    (". ,", "Step on or back while paused"),
    ("R", "Reset"),
    ("0", "Fit the maze to the window"),
    ("Ctrl/Cmd+S", "Save"),
    ("Ctrl/Cmd+Z", "Undo; with Shift, redo"),
];

impl App {
    /// Whether there is a maze that can be saved.
    fn savable(&self) -> bool {
        self.session.as_ref().is_some_and(|s| !s.draft && !s.is_running())
    }

    /// Saves to the maze's own file, or asks where.
    pub(super) fn save_or_ask(&mut self) {
        let own = self.session.as_ref().and_then(|s| s.path.clone());
        match own {
            Some(path) if path.display().to_string() == self.library.save_as => self.save(),
            _ => self.window = Some(Window::Save),
        }
    }

    pub(super) fn menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            bar_menu(ui, "File", |ui| self.file_menu(ui));
            bar_menu(ui, "Edit", |ui| self.edit_menu(ui));
            bar_menu(ui, "View", |ui| self.view_menu(ui));
            ui.separator();
            if let Some(title) = self.title() {
                let label = ui.label(title);
                if let Some(path) = self.session.as_ref().and_then(|session| session.path.as_ref()) {
                    label.on_hover_text(path.display().to_string());
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("?").on_hover_text("Shortcuts").clicked() {
                    self.window = Some(Window::Help);
                }
                let fit = ui.add_enabled(self.session.is_some(), egui::Button::new("Fit"));
                if fit.on_hover_text("Fit the maze to the window (0)").clicked() {
                    self.fit();
                }
            });
        });
    }

    /// The maze's file name, or `Untitled` until it has one, marked while it has unsaved changes.
    pub(super) fn title(&self) -> Option<String> {
        let session = self.session.as_ref()?;
        let name = session.path.as_ref().and_then(|path| path.file_name());
        let name = name.map_or_else(|| "Untitled".to_owned(), |name| name.to_string_lossy().into_owned());
        let mark = if session.unsaved { "  (unsaved)" } else { "" };
        Some(format!("{name}{mark}"))
    }

    pub(super) fn fit(&mut self) {
        if let Some(session) = &mut self.session {
            session.canvas.fit();
        }
        super::race_fit(self.race.as_mut());
    }

    pub(super) fn file_menu(&mut self, ui: &mut egui::Ui) {
        #[cfg(not(target_arch = "wasm32"))]
        if ui.button("Open…").clicked() {
            self.open_dialog(ui.ctx());
        }
        if ui.button("Library…").clicked() {
            self.list_files();
            self.window = Some(Window::Library);
        }
        ui.separator();
        let savable = self.savable();
        if ui.add_enabled(savable, egui::Button::new("Save")).clicked() {
            self.save_or_ask();
        }
        if ui.add_enabled(savable, egui::Button::new("Save as…")).clicked() {
            self.window = Some(Window::Save);
        }
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            ui.menu_button("Export", |ui| {
                if ui.add_enabled(savable, egui::Button::new("SVG drawing")).clicked() {
                    self.export_svg();
                }
                if ui.button("PNG of the view").clicked() {
                    self.save_image(ui.ctx());
                }
                let ends = savable && self.session.as_ref().is_some_and(|s| s.selection.endpoints().is_some());
                let what = if self.race.is_some() { "GIF of the race" } else { "GIF of the solve" };
                let gif = ui.add_enabled(ends, egui::Button::new(what));
                if gif.on_disabled_hover_text("Set a start and a goal first").clicked() {
                    self.export_gif();
                }
            });
        });
        ui.separator();
        if ui.button("Presets…").clicked() {
            self.window = Some(Window::Presets);
        }
    }

    pub(super) fn edit_menu(&mut self, ui: &mut egui::Ui) {
        let undo = self.session.as_ref().is_some_and(|s| s.can_undo());
        let redo = self.session.as_ref().is_some_and(|s| s.can_redo());
        if ui.add_enabled(undo, egui::Button::new("Undo")).clicked()
            && let Some(session) = &mut self.session
        {
            session.undo();
            self.refresh_comparison();
        }
        if ui.add_enabled(redo, egui::Button::new("Redo")).clicked()
            && let Some(session) = &mut self.session
        {
            session.redo();
            self.refresh_comparison();
        }
        let picked = self
            .session
            .as_ref()
            .is_some_and(|s| !s.selection.sources.is_empty() || s.selection.destination.is_some());
        if ui.add_enabled(picked, egui::Button::new("Clear start and goal")).clicked()
            && let Some(session) = &mut self.session
        {
            session.clear_selection();
            self.race = None;
        }
    }

    pub(super) fn view_menu(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.style.show_perimeter, "Perimeter");
        ui.checkbox(&mut self.style.thin_walls, "Thin walls")
            .on_hover_text("Draw passages as cells and walls as lines between them");
        ui.add_enabled(
            self.style.thin_walls,
            egui::Slider::new(&mut self.style.wall_width, WALL_WIDTHS)
                .step_by(0.5)
                .text("Wall thickness"),
        )
        .on_hover_text("How thick thin walls are, in pixels at 100% zoom");
        ui.menu_button("Heatmap", |ui| {
            let before = self.forms.solve.heatmap;
            for (kind, name) in
                [(None, "off"), (Some(HeatKind::Order), "visit order"), (Some(HeatKind::Distance), "distance")]
            {
                ui.radio_value(&mut self.forms.solve.heatmap, kind, name);
            }
            if self.forms.solve.heatmap != before {
                self.resolve();
            }
        });
        ui.menu_button("Theme", |ui| {
            let mut theme = None;
            let custom = self.style.custom.is_some().then_some(themes::CUSTOM);
            for name in custom.into_iter().chain(themes::names()) {
                if ui.radio(self.style.theme == name, name).clicked() {
                    theme = Some(name);
                }
            }
            if let Some(name) = theme {
                self.set_theme(name);
            }
        });
        ui.menu_button("Effects", |ui| {
            for effect in ArgEffect::value_variants() {
                let mut on = self.style.effects.0.contains(effect);
                if ui.checkbox(&mut on, effect.to_string()).changed() {
                    if on {
                        self.style.effects.0.push(effect.clone());
                    } else {
                        self.style.effects.0.retain(|e| e != effect);
                    }
                }
            }
        });
    }

    /// The tools of the tab. Only Build changes cells.
    pub(super) fn tools(&self) -> impl Iterator<Item = (Tool, &'static str, egui::Key)> + use<> {
        let tab = self.tab;
        Tool::ALL
            .into_iter()
            .filter(move |(tool, ..)| tab == Tab::Build || !tool.edits())
    }

    pub(super) fn tool_strip(&mut self, ui: &mut egui::Ui) {
        // A tool left over from another tab gives way to Start.
        if !self.tools().any(|(tool, ..)| tool == self.tool) {
            self.tool = Tool::Start;
        }
        // In a row, as on a narrow screen, each button is only as wide as its name; in a column all are as wide.
        let width = if ui.layout().main_dir().is_horizontal() { 0.0 } else { 76.0 };
        for (tool, name, key) in self.tools() {
            // Each group of tools is set apart: moving, picking and drawing.
            if matches!(tool, Tool::Start | Tool::Open) {
                ui.separator();
            }
            // A slot before the name holds a dot in the colour the tool picks or paints.
            let slot = egui::IdSalt::new(("swatch", name));
            let dot = egui::Atom::custom(slot, egui::Vec2::splat(SWATCH_RADIUS * 2.0 + 1.0));
            let chosen = self.tool == tool;
            let mut button = egui::Button::new((dot, name))
                .selected(chosen)
                .corner_radius(look::RAISED_ROUNDING)
                .min_size(egui::vec2(width, 32.0));
            if chosen {
                button = button.fill(egui::Color32::TRANSPARENT);
            }
            let mut at = None;
            let response = look::raised(ui, &self.style.scheme, chosen, |ui| {
                let laid = button.atom_ui(ui);
                at = laid.rect(slot).map(|rect| rect.center());
                laid.response
            })
            .on_hover_text(format!("{name} ({key:?})"));
            if response.clicked() {
                self.tool = tool;
            }
            let Some(at) = at else { continue };
            let edge = if chosen {
                ui.visuals().selection.stroke.color
            } else {
                ui.visuals().widgets.inactive.fg_stroke.color
            };
            let stroke = egui::Stroke::new(1.0, edge.gamma_multiply(0.7));
            match self.swatch(tool) {
                Some(fill) => ui.painter().circle(at, SWATCH_RADIUS, fill, stroke),
                None => ui.painter().circle_stroke(at, SWATCH_RADIUS, stroke),
            };
        }
    }

    /// The colour a tool picks or paints; none for Erase, which takes colour away.
    fn swatch(&self, tool: Tool) -> Option<egui::Color32> {
        let scheme = &self.style.scheme;
        let hex = match tool {
            Tool::Start => scheme.color_source,
            Tool::Goal => scheme.color_destination,
            Tool::Open => scheme.color_open,
            Tool::Wall => scheme.color_block,
            Tool::Mud => scheme.color_mud,
            Tool::Water => scheme.color_water,
            Tool::Erase => return None,
        };
        Some(super::canvas::color(hex))
    }

    /// What a click on the maze will do. The narrow layout's hint is one short line about taps,
    /// with no keys, Shift or right-drag.
    pub(super) fn hint(&self, narrow: bool) -> &'static str {
        let Some(session) = &self.session else {
            return if narrow {
                "Tap Generate, or open a maze from File."
            } else {
                "Press Generate, or open a maze from the File menu."
            };
        };
        if let Some(race) = &self.race {
            return match (race.instant, narrow) {
                (true, false) => "Comparing solvers. Watch (Space) races them.",
                (true, true) => "Comparing solvers. Watch races them.",
                (false, false) => "Racing the solvers. Reset (R) stops.",
                (false, true) => "Racing the solvers. Reset stops.",
            };
        }
        if narrow {
            return match self.tool {
                Tool::Start if self.tab == Tab::Build && session.draft => "Tap to pick the start; again to remove it.",
                Tool::Start => "Tap a cell to set the start.",
                Tool::Goal => "Tap a cell to set the goal.",
                Tool::Open => "Drag to open cells.",
                Tool::Wall => "Drag to block cells.",
                Tool::Mud => "Drag to paint mud (cost 5).",
                Tool::Water => "Drag to paint water (cost 10).",
                Tool::Erase => "Drag to remove mud and water.",
            };
        }
        match self.tool {
            Tool::Start if self.tab == Tab::Build && session.draft => {
                "Click to pick the start; click again to remove it. Shift-click sets the goal."
            }
            Tool::Start => "Click a cell to set the start. Shift-click sets the goal.",
            Tool::Goal => "Click a cell to set the goal.",
            Tool::Open => "Drag to open cells; with Shift, block them. Right-drag pans.",
            Tool::Wall => "Drag to block cells. Right-drag pans.",
            Tool::Mud => "Drag to paint mud (cost 5). Right-drag pans.",
            Tool::Water => "Drag to paint water (cost 10). Right-drag pans.",
            Tool::Erase => "Drag to remove mud and water. Right-drag pans.",
        }
    }

    pub(super) fn windows(&mut self, ctx: &egui::Context) {
        let Some(window) = self.window else { return };
        let title = match window {
            Window::Library => "Library",
            Window::Save => "Save as",
            Window::Presets => "Presets",
            Window::Statistics => "Statistics",
            Window::Help => "Shortcuts",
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
            .default_width(340.0)
            .max_width(if fit { ctx.content_rect().width() - 32.0 } else { f32::INFINITY })
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| match window {
                Window::Library => done = self.library_ui(ui),
                Window::Save => done = self.save_ui(ui),
                Window::Presets => self.presets_ui(ui),
                Window::Statistics => self.statistics_ui(ui),
                Window::Help => {
                    egui::Grid::new("shortcuts").striped(true).show(ui, |ui| {
                        for (keys, action) in SHORTCUTS {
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

    fn library_ui(&mut self, ui: &mut egui::Ui) -> bool {
        ui.label("Folder");
        let edited = ui.text_edit_singleline(&mut self.library.folder).lost_focus();
        if edited && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.list_files();
        }
        ui.separator();
        let mut chosen = None;
        let current = self.session.as_ref().and_then(|session| session.path.as_ref());
        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            if self.library.files.is_empty() {
                ui.weak("No .maze files here. You can also drop a file on the window.");
            }
            for path in &self.library.files {
                let name = path.file_stem().unwrap_or_default().to_string_lossy();
                if ui.selectable_label(current == Some(path), name).clicked() {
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
        let mut saved = false;
        ui.horizontal(|ui| {
            if ui.add_enabled(self.savable(), egui::Button::new("Save")).clicked() {
                self.save();
                saved = self.prompts.error.is_none();
            }
            #[cfg(not(target_arch = "wasm32"))]
            if ui.button("Choose…").clicked() {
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
        for name in &self.library.presets {
            if ui.selectable_label(*name == self.library.preset_name, name).clicked() {
                chosen = Some(name.clone());
            }
        }
        if let Some(name) = chosen {
            self.load_preset(&name);
        }
        ui.add(egui::TextEdit::singleline(&mut self.library.preset_name).hint_text("Preset name"));
        let named = !self.library.preset_name.trim().is_empty();
        if ui.add_enabled(named, egui::Button::new("Save preset")).clicked() {
            self.save_preset();
        }
        ui.weak("Saves the Build, Solve and View settings. The same name is replaced.");
        #[cfg(not(target_arch = "wasm32"))]
        ui.horizontal(|ui| {
            if ui.button("Export…").clicked() {
                self.export_preset_dialog();
            }
            if ui.button("Import…").clicked() {
                self.import_preset_dialog();
            }
        });
    }
}

/// The built-in samples, under the folder's files; returns the one clicked.
#[cfg(not(target_arch = "wasm32"))]
fn samples_ui(ui: &mut egui::Ui, current: Option<&std::path::PathBuf>) -> Option<&'static str> {
    ui.separator();
    ui.label("Samples");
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
fn samples_ui(_: &mut egui::Ui, _: Option<&std::path::PathBuf>) -> Option<&'static str> {
    None
}
