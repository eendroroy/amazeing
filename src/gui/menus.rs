//! The menu bar, the tools beside the maze and the small windows the menus open.

use super::reasons::DisabledReason;
use super::text;
use super::{App, Discard, Tab, look};
use crate::cli::ColorScheme;
use crate::maze::{BLOCK, OPEN, Terrain};
use crate::micromouse;
use eframe::egui;

/// How far below the menu bar its menus open, in points.
const MENU_GAP: f32 = 4.0;

/// A raised button of the menu bar, like the panel's buttons: the bar's own style would flatten it.
fn bar_button(ui: &mut egui::Ui, scheme: &ColorScheme, name: &str, chosen: bool, enabled: bool) -> egui::Response {
    ui.scope(|ui| {
        ui.set_style(ui.ctx().global_style());
        look::button(ui, scheme, name, chosen, enabled, egui::vec2(BAR_BUTTON_WIDTH, 0.0))
    })
    .inner
}

/// Like [`bar_button`], as wide as its name.
pub(super) fn wide_bar_button(ui: &mut egui::Ui, scheme: &ColorScheme, name: &str) -> egui::Response {
    ui.scope(|ui| {
        ui.set_style(ui.ctx().global_style());
        look::button(ui, scheme, name, false, true, egui::vec2(0.0, 0.0))
    })
    .inner
}

/// A menu of the menu bar, opened a little below the bar rather than against it. Like egui's own
/// menu buttons, hovering it while another menu of the bar is open switches to it.
fn bar_menu(ui: &mut egui::Ui, scheme: &ColorScheme, name: &str, content: impl FnOnce(&mut egui::Ui)) {
    let response = bar_button(ui, scheme, name, false, true);
    bar_menu_from(ui, &response, content);
}

/// Opens a menu of the menu bar under `response`, a button already drawn.
fn bar_menu_from(ui: &mut egui::Ui, response: &egui::Response, content: impl FnOnce(&mut egui::Ui)) {
    use egui::containers::menu::MenuConfig;
    let open_key = ui.scope_id().with("open bar menu");
    // The bar's own config, which marks it a bar, would make each menu a bar too.
    let config = MenuConfig::new();
    let mut menu = egui::Popup::menu(response).gap(MENU_GAP);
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

/// How wide the tool strip is with these groups of tools side by side.
fn strip_width(ui: &egui::Ui, groups: &[&Vec<(Tool, &'static str, egui::Key)>]) -> f32 {
    let spacing = ui.spacing();
    let button = 2.0 * spacing.button_padding.x + SWATCH_RADIUS * 2.0 + 1.0 + spacing.icon_spacing;
    let group = |tools: &Vec<(Tool, &'static str, egui::Key)>| {
        let names: f32 = tools.iter().map(|(_, name, _)| look::text_width(ui, name) + button).sum();
        // Between the buttons, and the frame's margin and stroke.
        names + 2.0 * (tools.len() - 1) as f32 + 6.0
    };
    let widths: Vec<f32> = groups
        .iter()
        .filter(|tools| !tools.is_empty())
        .map(|tools| group(tools))
        .collect();
    widths.iter().sum::<f32>() + spacing.item_spacing.x * widths.len().saturating_sub(1) as f32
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

/// How wide the buttons at the right of the menu bar are at least, in points.
const BAR_BUTTON_WIDTH: f32 = 24.0;

/// Each shortcut's keys and what they do.
fn shortcuts() -> [(&'static str, &'static str); 12] {
    [
        ("S G", text::keys_ends()),
        ("O W M A E", text::keys_tools()),
        ("Shift+click", text::keys_shift_click()),
        ("F, Shift+F", text::keys_drag()),
        ("Space", text::keys_space()),
        (". ,", text::keys_step()),
        ("R", text::keys_reset()),
        ("0", text::keys_fit()),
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

    pub(super) fn menu_bar(&mut self, ui: &mut egui::Ui) {
        if self.style.layout.compact() {
            self.compact_menu_bar(ui);
            return;
        }
        egui::MenuBar::new().ui(ui, |ui| {
            let scheme = self.style.scheme.clone();
            bar_menu(ui, &scheme, text::menu_file(), |ui| self.file_menu(ui));
            bar_menu(ui, &scheme, text::menu_edit(), |ui| self.edit_menu(ui));
            ui.separator();
            if let Some(title) = self.title() {
                let label = ui.label(title);
                if let Some(path) = self.session.as_ref().and_then(|session| session.path()) {
                    label.on_hover_text(path.display().to_string());
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.language_menu(ui, &scheme);
                if bar_button(ui, &scheme, "?", false, true)
                    .on_hover_text(text::shortcuts())
                    .clicked()
                {
                    self.window = Some(Window::Help);
                }
                let locked = self.view_locked();
                let fit = bar_button(ui, &scheme, text::fit(), false, self.on_canvas().is_some() && !locked);
                let fit = fit.on_disabled_reason(if locked { text::locked_recording() } else { text::no_maze() });
                if fit.on_hover_text(text::fit_hint()).clicked() {
                    self.fit();
                }
                let view = bar_button(ui, &scheme, text::menu_view(), self.view_shown(), !locked);
                let view = view.on_disabled_reason(text::locked_recording());
                if view.on_hover_text(text::view_hint()).clicked() {
                    self.toggle_view();
                }
                self.code_button(ui);
            });
        });
    }

    /// A phone's top bar: one menu for File, Edit and View, then the title, or on a phone on its
    /// side the tools, and Fit and help at the right end.
    fn compact_menu_bar(&mut self, ui: &mut egui::Ui) {
        let landscape = self.style.layout == super::Layout::Landscape;
        egui::MenuBar::new().ui(ui, |ui| {
            let scheme = self.style.scheme.clone();
            bar_menu(ui, &scheme, text::menu(), |ui| {
                ui.menu_button(text::menu_file(), |ui| self.file_menu(ui));
                ui.menu_button(text::menu_edit(), |ui| self.edit_menu(ui));
                let locked = self.view_locked();
                let view = ui.add_enabled(!locked, egui::Button::selectable(self.view_shown(), text::view_settings()));
                if view.on_disabled_reason(text::locked_recording()).clicked() {
                    self.toggle_view();
                }
            });
            if landscape {
                self.tool_strip(ui, ui.available_width());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.language_menu(ui, &scheme);
                if bar_button(ui, &scheme, "?", false, true)
                    .on_hover_text(text::shortcuts())
                    .clicked()
                {
                    self.window = Some(Window::Help);
                }
                let locked = self.view_locked();
                let fit = bar_button(ui, &scheme, text::fit(), false, self.on_canvas().is_some() && !locked);
                if fit.on_hover_text(text::fit_screen_hint()).clicked() {
                    self.fit();
                }
                if !landscape && let Some(title) = self.title() {
                    ui.add(egui::Label::new(title).truncate());
                }
            });
        });
    }

    /// The maze's file name, or `Untitled` until it has one, marked while it has unsaved changes.
    pub(super) fn title(&self) -> Option<String> {
        let session = self.session.as_ref()?;
        let name = session.path().and_then(|path| path.file_name());
        let name = name.map_or_else(|| text::untitled().to_owned(), |name| name.to_string_lossy().into_owned());
        let mark = if session.unsaved() { text::unsaved_mark() } else { "" };
        Some(format!("{name}{mark}"))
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

    /// The language button at the right end of the menu bar: the shown language's own name, opening
    /// the list of languages, each by its own name.
    fn language_menu(&mut self, ui: &mut egui::Ui, scheme: &ColorScheme) {
        let languages = text::languages();
        let shown = languages
            .iter()
            .find(|(id, _)| *id == text::language())
            .map_or("", |(_, name)| *name);
        let response = wide_bar_button(ui, scheme, shown).on_hover_text(text::language_menu());
        bar_menu_from(ui, &response, |ui| {
            for (id, name) in languages {
                if ui.add(egui::Button::selectable(text::language() == id, name)).clicked() && text::set_language(id) {
                    self.settings.language = Some(id.to_owned());
                    ui.ctx().request_repaint();
                }
            }
        });
    }

    /// The tools of the tab. Only Build changes cells; Snake takes clicks for food, and Mouse none.
    pub(super) fn tools(&self) -> impl Iterator<Item = (Tool, &'static str, egui::Key)> + use<> {
        let tab = self.tab;
        Tool::ALL
            .into_iter()
            .filter(move |(tool, ..)| tab == Tab::Build || (tab == Tab::Solve && !tool.edits()))
            .map(|(tool, name, key)| (tool, name(), key))
    }

    /// The tab's tools, in `room` points across: without room for all, the drawing tools fold behind one button.
    pub(super) fn tool_strip(&mut self, ui: &mut egui::Ui, room: f32) {
        // A tool left over from another tab gives way to Start.
        if !self.tools().any(|(tool, ..)| tool == self.tool) {
            self.tool = Tool::Start;
        }
        // A thin strip for a mouse; fingers on a narrow screen get taller buttons.
        let height = if self.style.layout.compact() { 32.0 } else { 24.0 };
        // Mouse has nothing to pick; the row keeps its height, so the maze keeps its size.
        if self.tab == Tab::Mouse {
            ui.allocate_space(egui::vec2(0.0, height + 6.0));
            return;
        }
        // Snake has no tools; its strip drops food at random.
        if self.tab == Tab::Snake {
            ui.spacing_mut().interact_size.y = height + 6.0;
            look::segment_frame(&self.style.scheme).show(ui, |ui| {
                ui.spacing_mut().interact_size.y = height;
                let button = |name: &str| {
                    egui::Button::new(name)
                        .corner_radius(look::RAISED_ROUNDING)
                        .frame_when_inactive(false)
                        .min_size(egui::vec2(0.0, height))
                };
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let clear = ui
                        .add_enabled(self.snake.run.is_some(), button(text::snake_clear()))
                        .on_hover_text(text::snake_clear_hint())
                        .clicked();
                    let random = ui
                        .add_enabled(self.snake.takes_food(), button(text::snake_random()))
                        .on_hover_text(text::snake_random_hint())
                        .clicked();
                    if clear {
                        self.snake_update(super::SnakeMsg::ClearFood);
                    }
                    if random {
                        self.snake_update(super::SnakeMsg::DropRandom);
                    }
                });
            });
            return;
        }
        // Picking the ends and drawing are two groups, each drawn like the Build and Solve tabs.
        let (ends, drawing): (Vec<_>, Vec<_>) = self.tools().partition(|(tool, ..)| !tool.edits());
        // Rows as tall as the groups, which a wrapping row would otherwise line up off centre:
        // the buttons, the frame's margin and its stroke.
        ui.spacing_mut().interact_size.y = height + 6.0;
        // A phone always keeps the drawing tools behind one button showing the one in hand.
        let needed = strip_width(ui, &[&ends, &drawing]);
        let fold = (self.style.layout.compact() || needed > room) && !drawing.is_empty();
        let groups = if fold { vec![ends] } else { vec![ends, drawing.clone()] };
        // The cells belong to a build being watched.
        let locked = self.build_watched();
        for group in groups {
            if group.is_empty() {
                continue;
            }
            look::segment_frame(&self.style.scheme).show(ui, |ui| {
                // The buttons keep their own height inside the taller row.
                ui.spacing_mut().interact_size.y = height;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.add_enabled_ui(!locked, |ui| {
                        ui.horizontal(|ui| {
                            for (tool, name, key) in group {
                                self.tool_button(ui, tool, name, key, height);
                            }
                        });
                    });
                });
            });
        }
        if fold {
            ui.add_enabled_ui(!locked, |ui| self.paint_tools(ui, &drawing, height));
        }
    }

    /// The drawing tools folded: the one last used, and a button listing them all.
    fn paint_tools(&mut self, ui: &mut egui::Ui, drawing: &[(Tool, &'static str, egui::Key)], height: f32) {
        let shown = drawing
            .iter()
            .find(|(tool, ..)| *tool == self.tool)
            .or_else(|| drawing.iter().find(|(tool, ..)| *tool == self.style.paint))
            .unwrap_or(&drawing[0]);
        look::segment_frame(&self.style.scheme).show(ui, |ui| {
            ui.spacing_mut().interact_size.y = height;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let (tool, name, key) = *shown;
                self.tool_button(ui, tool, name, key, height);
                let more = ui
                    .add(
                        egui::Button::new("")
                            .frame_when_inactive(false)
                            .min_size(egui::vec2(height, height)),
                    )
                    .on_hover_text(text::other_tools());
                let colour = ui.style().interact(&more).fg_stroke.color;
                look::draw_icon(ui.painter(), more.rect.center(), height * 0.3, look::Icon::More, colour);
                egui::Popup::menu(&more).gap(MENU_GAP).show(|ui| {
                    for &(tool, name, key) in drawing {
                        self.tool_button(ui, tool, name, key, height);
                    }
                });
            });
        });
        if self.tool.edits() {
            self.style.paint = self.tool;
        }
    }

    /// One tool of the strip: raised and coloured when chosen, quiet otherwise, with a dot in its colour.
    fn tool_button(&mut self, ui: &mut egui::Ui, tool: Tool, name: &'static str, key: egui::Key, height: f32) {
        // A slot before the name holds a dot in the colour the tool picks or paints.
        let slot = egui::IdSalt::new(("swatch", name));
        let dot = egui::Atom::custom(slot, egui::Vec2::splat(SWATCH_RADIUS * 2.0 + 1.0));
        let chosen = self.tool == tool;
        let mut at = None;
        let mut lay = |ui: &mut egui::Ui, button: egui::Button| {
            let laid = button.atom_ui(ui);
            at = laid.rect(slot).map(|rect| rect.center());
            laid.response
        };
        let button = egui::Button::new((dot, name))
            .selected(chosen)
            .corner_radius(look::RAISED_ROUNDING)
            .min_size(egui::vec2(0.0, height));
        let response = if chosen {
            let button = button.fill(egui::Color32::TRANSPARENT);
            look::raised(ui, &self.style.scheme, true, |ui| lay(ui, button))
        } else {
            lay(ui, button.frame_when_inactive(false))
        }
        .on_hover_text(text::tool_hint(name, &key));
        if response.clicked() {
            self.tool = tool;
        }
        let Some(at) = at else { return };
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
        if self.mouse_waits() {
            return text::mouse_needs_rooms();
        }
        let Some(session) = &self.session else {
            return if narrow { text::hint_empty_narrow() } else { text::hint_empty() };
        };
        if let Some(race) = &self.race {
            return match (race.instant, narrow) {
                (true, false) => text::hint_comparing(),
                (true, true) => text::hint_comparing_narrow(),
                (false, false) => text::hint_racing(),
                (false, true) => text::hint_racing_narrow(),
            };
        }
        if self.tab == Tab::Snake {
            return text::hint_snake();
        }
        if self.tab == Tab::Mouse {
            return text::hint_mouse();
        }
        if narrow {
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
