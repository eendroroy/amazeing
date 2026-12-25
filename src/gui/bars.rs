//! The one bar along the top: the menus, the maze's name, the tabs, the tools and what shows the maze, folded step by
//! step until it fits the window.

use super::menus::{MENU_GAP, Tool, Window, menu_from};
use super::pages::Page;
use super::reasons::DisabledReason;
use super::text;
use super::{App, Layout, Tab, look};
use crate::cli::ColorScheme;
use eframe::egui::{self, vec2};

/// How tall the top and the bottom bar are around its controls and the frame of a group, in points: 40 for a mouse, 46 for fingers.
pub(super) fn bar_height(ui: &egui::Ui) -> f32 {
    (look::segmented_height(ui) + 4.0).max(40.0)
}

/// How far the bar is folded. Each step keeps those before it, so the least used gives way first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Fold {
    Nothing,
    /// The drawing tools are behind one button.
    Drawing,
    /// Maze code is under More.
    Code,
    /// File and Edit are one Menu.
    Menus,
    /// Menu, View and Fit are icons, and the maze's name is in the menu.
    Icons,
    /// Start and Goal are behind the drawing tools' button.
    Tools,
    /// Fit is under More, or in the menu of a window without one.
    Fit,
    /// So is Focus.
    Focus,
    /// So is View.
    View,
    /// The tabs are behind one button, and the menus under More.
    Tabs,
}

impl Fold {
    const ALL: [Self; 10] = [
        Self::Nothing,
        Self::Drawing,
        Self::Code,
        Self::Menus,
        Self::Icons,
        Self::Tools,
        Self::Fit,
        Self::Focus,
        Self::View,
        Self::Tabs,
    ];
}

/// A part of the bar, in the order the Tab key takes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Item {
    /// Opens and closes the settings.
    Panel,
    File,
    Edit,
    /// File and Edit in one, and in an upright window whatever has no button of its own.
    Menu,
    Name,
    Tabs,
    Tools,
    Code,
    View,
    Fit,
    /// Hides all but the maze and the bottom bar.
    Focus,
    More,
}

/// The bar's parts at the left end, where they stay put from tab to tab, and those at the right.
fn items(fold: Fold, upright: bool) -> (Vec<Item>, Vec<Item>) {
    let shown = |item: &Item| match item {
        // An upright window has a button for them in its dock.
        Item::Panel => !upright,
        Item::File | Item::Edit => !upright && fold < Fold::Menus,
        Item::Menu => upright || (Fold::Menus..Fold::Tabs).contains(&fold),
        Item::Name => !upright && fold < Fold::Icons,
        Item::Code => !upright && fold < Fold::Code,
        Item::Fit => fold < Fold::Fit,
        Item::Focus => fold < Fold::Focus,
        Item::View => !upright && fold < Fold::View,
        // An upright window has the tabs in its dock, View in its settings, and one menu for the rest.
        Item::Tabs | Item::More => !upright,
        Item::Tools => true,
    };
    let left = [Item::Panel, Item::File, Item::Edit, Item::Menu, Item::Name, Item::Tabs];
    let right = [Item::Tools, Item::Code, Item::View, Item::Fit, Item::Focus, Item::More];
    let keep = |all: &[Item]| all.iter().filter(|item| shown(item)).copied().collect();
    (keep(&left), keep(&right))
}

/// The least and the most room the maze's name gets, in points. It has a place of its own width, so that the tabs do
/// not move when the name changes.
const NAME_ROOM: (f32, f32) = (72.0, 180.0);

/// The room on each side of a tab's name, in points, for a mouse and for fingers.
const TAB_PADDING: (f32, f32) = (7.0, 8.0);

/// The room on each side of a tool's dot and name, in points.
const TOOL_PADDING: f32 = 6.0;

/// The gap between the bar's parts, in points: the usual one, and the one that shows more where the bar is short.
const BAR_GAPS: [f32; 2] = [6.0, 4.0];

/// The radius of the colour dot before a tool's name, in points.
const SWATCH_RADIUS: f32 = 4.5;

/// The gap between the buttons of a group, in points, and the margin and stroke of the frame around them.
const GROUP_GAP: f32 = 2.0;
const GROUP_FRAME: f32 = 6.0;

/// How wide the bar's buttons are at least, in points.
const BUTTON_WIDTH: f32 = 24.0;

type Tools = Vec<(Tool, &'static str, egui::Key)>;

/// How wide a button with `name` is.
pub(super) fn button_width(ui: &egui::Ui, name: &str) -> f32 {
    quiet_width(ui, name).max(BUTTON_WIDTH)
}

/// How wide a tool's button is.
fn tool_width(ui: &egui::Ui, name: &str) -> f32 {
    look::text_width(ui, name) + 2.0 * TOOL_PADDING + SWATCH_RADIUS * 2.0 + 1.0 + ui.spacing().icon_spacing
}

/// How wide a group is whose buttons are this wide.
fn group_width(buttons: &[f32]) -> f32 {
    buttons.iter().sum::<f32>() + GROUP_GAP * buttons.len().saturating_sub(1) as f32 + GROUP_FRAME
}

/// How wide the tabs are side by side.
pub(super) fn tabs_width(ui: &egui::Ui) -> f32 {
    let padding = if look::for_fingers(ui) { TAB_PADDING.1 } else { TAB_PADDING.0 };
    group_width(&Tab::ALL.map(|tab| look::text_width(ui, tab.name()) + 2.0 * padding))
}

fn widest(widths: impl Iterator<Item = f32>) -> f32 {
    widths.fold(0.0, f32::max)
}

/// A raised button of the bar, `chosen` or not.
pub(super) fn bar_button(
    ui: &mut egui::Ui,
    scheme: &ColorScheme,
    name: &str,
    chosen: bool,
    enabled: bool,
) -> egui::Response {
    let size = vec2(button_width(ui, name), 0.0);
    look::button(ui, scheme, name, chosen, enabled, size)
}

/// Like [`bar_button`], showing `icon`; `name` is what a screen reader hears.
pub(super) fn bar_icon(
    ui: &mut egui::Ui,
    scheme: &ColorScheme,
    (icon, name): (look::Icon, &str),
    chosen: bool,
    enabled: bool,
) -> egui::Response {
    let size = look::icon_button_size(ui);
    let response = look::button(ui, scheme, "", chosen, enabled, size);
    let colour = match (enabled, chosen) {
        (false, _) => ui.visuals().weak_text_color(),
        (true, true) => ui.visuals().selection.stroke.color,
        (true, false) => ui.style().interact(&response).fg_stroke.color,
    };
    look::draw_icon(ui.painter(), response.rect.center(), size.y * 0.32, icon, colour);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    response
}

impl App {
    /// The top bar: one row of one height on every tab. Focus goes without it.
    pub(super) fn top_bar(&mut self, ui: &mut egui::Ui) {
        self.keep_tab_open();
        if self.style.focus {
            return;
        }
        let height = bar_height(ui);
        let mut frame = egui::Frame::side_top_panel(ui.style());
        (frame.inner_margin.top, frame.inner_margin.bottom) = (0, 0);
        egui::Panel::top("top bar")
            .resizable(false)
            .frame(frame)
            .exact_size(height)
            .show(ui, |ui| self.bar_items(ui, height));
    }

    /// Folds the bar as far as it must be and lays its parts out from both ends.
    fn bar_items(&mut self, ui: &mut egui::Ui, height: f32) {
        let bar = egui::Rect::from_min_size(ui.max_rect().min, vec2(ui.available_width(), height));
        let upright = self.style.layout == Layout::Portrait;
        let needs = |ui: &egui::Ui, fold: Fold| {
            let (left, right) = items(fold, upright);
            let all: Vec<f32> = left.iter().chain(&right).map(|item| self.item_width(ui, *item, fold)).collect();
            all.iter().sum::<f32>() + ui.spacing().item_spacing.x * all.len().saturating_sub(1) as f32
        };
        let [(fold, gap), closer] = BAR_GAPS.map(|gap| {
            ui.spacing_mut().item_spacing.x = gap;
            let fits = Fold::ALL.into_iter().find(|fold| needs(ui, *fold) <= bar.width());
            (fits.unwrap_or(Fold::Tabs), gap)
        });
        let (fold, gap) = if closer.0 < fold { closer } else { (fold, gap) };
        ui.spacing_mut().item_spacing.x = gap;
        // The name takes what is spare up to its most, and the tools of this tab the rest.
        let spare = (bar.width() - needs(ui, fold)).max(0.0);
        let (left, right) = items(fold, upright);
        let name_more = if left.contains(&Item::Name) {
            spare.min(NAME_ROOM.1 - NAME_ROOM.0)
        } else {
            0.0
        };

        self.style.fit_folded = fold >= Fold::Fit;
        let mut x = bar.left();
        for item in left {
            let more = if item == Item::Name { name_more } else { 0.0 };
            let width = self.item_width(ui, item, fold) + more;
            self.bar_item(ui, item, fold, egui::Rect::from_min_size(egui::pos2(x, bar.top()), vec2(width, height)));
            x += width + gap;
        }
        let widths: Vec<f32> = right.iter().map(|item| self.item_width(ui, *item, fold)).collect();
        let after = widths[1..].iter().map(|width| width + gap).sum::<f32>();
        // The tools reach from the tabs to the buttons after them, and sit at the right of that.
        let room = (bar.right() - after - x).max(0.0);
        let tools = self.strip_width(ui, self.tab, self.strip_fold(ui, room)).min(room);
        x = bar.right() - after - tools;
        for (item, width) in right.into_iter().zip(widths) {
            let width = if item == Item::Tools { tools } else { width };
            self.bar_item(ui, item, fold, egui::Rect::from_min_size(egui::pos2(x, bar.top()), vec2(width, height)));
            x += width + gap;
        }
    }

    /// How wide a part of the bar is at this fold. The tools are as wide as the widest tab's, so that changing tabs
    /// folds nothing else.
    fn item_width(&self, ui: &egui::Ui, item: Item, fold: Fold) -> f32 {
        let icon = look::icon_button_size(ui).x;
        let or_icon = |name: &str| if fold < Fold::Icons { button_width(ui, name) } else { icon };
        match item {
            Item::Panel | Item::Focus | Item::More => icon,
            Item::File => button_width(ui, text::menu_file()),
            Item::Edit => button_width(ui, text::menu_edit()),
            Item::Menu => or_icon(text::menu()),
            Item::Name => NAME_ROOM.0,
            Item::Tabs if fold < Fold::Tabs => tabs_width(ui),
            // Room on both sides of the name for the arrow after it.
            Item::Tabs => widest(Tab::ALL.iter().map(|tab| look::text_width(ui, tab.name()))) + 44.0,
            Item::Tools => widest(Tab::ALL.iter().map(|tab| self.strip_width(ui, *tab, fold))),
            Item::Code => button_width(ui, text::maze_code()),
            Item::View => or_icon(text::menu_view()),
            Item::Fit => {
                let height = look::control_height(ui);
                let fit = if fold < Fold::Icons { quiet_width(ui, text::fit()) } else { height };
                group_width(&[fit, height])
            }
        }
    }

    fn bar_item(&mut self, ui: &mut egui::Ui, item: Item, fold: Fold, rect: egui::Rect) {
        let place = egui::UiBuilder::new()
            .id_salt(item)
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center));
        ui.scope_builder(place, |ui| match item {
            Item::Panel => self.panel_button(ui),
            Item::File => {
                let button = bar_button(ui, &self.style.scheme, text::menu_file(), false, true);
                menu_from(&button, |ui| self.file_menu(ui));
            }
            Item::Edit => {
                let button = bar_button(ui, &self.style.scheme, text::menu_edit(), false, true);
                menu_from(&button, |ui| self.edit_menu(ui));
            }
            Item::Menu => {
                let button = if fold < Fold::Icons {
                    bar_button(ui, &self.style.scheme, text::menu(), false, true)
                } else {
                    let icon = (look::Icon::Menu, text::menu());
                    bar_icon(ui, &self.style.scheme, icon, false, true).on_hover_text(text::menu())
                };
                menu_from(&button, |ui| self.one_menu(ui, fold));
            }
            Item::Name => self.bar_name(ui),
            Item::Tabs if fold < Fold::Tabs => self.tab_row(ui),
            Item::Tabs => self.tab_button(ui, rect.width()),
            Item::Tools => self.tool_strip(ui, rect.width()),
            Item::Code => self.code_button(ui),
            Item::View => self.view_button(ui, fold),
            Item::Fit => self.fit_button(ui, fold),
            Item::Focus => self.focus_button(ui),
            Item::More => {
                let icon = (look::Icon::Dots, text::more());
                let button = bar_icon(ui, &self.style.scheme, icon, false, true).on_hover_text(text::more());
                menu_from(&button, |ui| self.more_menu(ui, fold));
            }
        });
    }

    /// The maze's name, cut short when it must be, and a dot while it has unsaved changes.
    fn bar_name(&mut self, ui: &mut egui::Ui) {
        ui.separator();
        let (Some(whole), Some(file)) = (self.title(), self.file_name()) else {
            return;
        };
        let Some(session) = &self.session else { return };
        let dot = if session.unsaved() { 10.0 } else { 0.0 };
        let name = ui
            .scope(|ui| {
                ui.set_max_width((ui.available_width() - dot).max(0.0));
                ui.add(egui::Label::new(file).truncate())
            })
            .inner;
        if dot > 0.0 {
            let at = name.rect.right_center() + vec2(6.0, 0.0);
            ui.painter().circle_filled(at, 2.5, ui.visuals().text_color());
        }
        name.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &whole));
        let path = session.path().map(|path| path.display().to_string());
        name.on_hover_text(path.map_or(whole.clone(), |path| format!("{whole}\n{path}")));
    }

    fn panel_button(&mut self, ui: &mut egui::Ui) {
        let (locked, open) = (self.view_locked(), self.page_shown().is_some());
        let panel = bar_icon(ui, &self.style.scheme, (look::Icon::Panel, text::settings()), open, !locked);
        let panel = panel.on_disabled_reason(text::locked_recording());
        if panel.on_hover_text(text::settings_hint()).clicked() {
            self.toggle_panel();
        }
    }

    fn view_button(&mut self, ui: &mut egui::Ui, fold: Fold) {
        let locked = self.view_locked();
        let (scheme, shown, name) = (&self.style.scheme, self.view_shown(), text::menu_view());
        let view = if fold < Fold::Icons {
            bar_button(ui, scheme, name, shown, !locked)
        } else {
            bar_icon(ui, scheme, (look::Icon::Eye, name), shown, !locked)
        };
        let view = view.on_disabled_reason(text::locked_recording());
        if view.on_hover_text(text::view_hint()).clicked() {
            self.toggle_view();
        }
    }

    /// Enters Focus from the top bar, or leaves it from the bottom one.
    pub(super) fn focus_button(&mut self, ui: &mut egui::Ui) {
        let locked = self.view_locked();
        let (icon, hint) = if self.style.focus {
            ((look::Icon::Unfocus, text::focus_leave()), text::focus_leave_hint())
        } else {
            ((look::Icon::Focus, text::focus()), text::focus_hint())
        };
        let button = bar_icon(ui, &self.style.scheme, icon, false, !locked);
        let button = button.on_disabled_reason(text::locked_recording());
        if button.on_hover_text(hint).clicked() {
            self.toggle_focus();
        }
    }

    /// Whether the maze can be fitted, and why not.
    fn fit_refusal(&self) -> Option<&'static str> {
        if self.view_locked() {
            Some(text::locked_recording())
        } else {
            self.on_canvas().is_none().then(text::no_maze)
        }
    }

    /// Fit, and an arrow that lists it with **Fill the canvas**.
    fn fit_button(&mut self, ui: &mut egui::Ui, fold: Fold) {
        let refusal = self.fit_refusal();
        self.group(ui, |app, ui| {
            let name = text::fit();
            let fit = if fold < Fold::Icons {
                ui.add_enabled(refusal.is_none(), quiet_button(ui, name))
            } else {
                quiet_icon(ui, (look::Icon::Fit, name), refusal.is_none())
            };
            let fit = fit.on_disabled_reason(refusal.unwrap_or_default());
            let hint = if app.style.touch { text::fit_screen_hint() } else { text::fit_hint() };
            if fit.on_hover_text(hint).clicked() {
                app.fit();
            }
            // Its list would lie over the maze in the video.
            let locked = app.view_locked();
            let more = quiet_icon(ui, (look::Icon::More, text::fit_or_fill()), !locked);
            let more = more
                .on_disabled_reason(text::locked_recording())
                .on_hover_text(text::fit_or_fill());
            egui::Popup::menu(&more).gap(MENU_GAP).show(|ui| app.fit_menu(ui));
        });
    }

    /// Two ways to a maze as large as the canvas: move the view, or change the maze's rows and columns.
    fn fit_menu(&mut self, ui: &mut egui::Ui) {
        let touch = self.style.touch;
        let item = |ui: &mut egui::Ui, name: &str, key: &str, refusal: Option<&'static str>| {
            let button = egui::Button::new(name);
            let button = if touch { button } else { button.shortcut_text(key) };
            let button = ui.add_enabled(refusal.is_none(), button);
            button.on_disabled_reason(refusal.unwrap_or_default())
        };
        let fit = if touch { text::fit_screen_hint() } else { text::keys_fit() };
        if item(ui, fit, "0", self.fit_refusal()).clicked() {
            self.fit();
        }
        let fill = item(ui, text::fill_canvas(), "F", self.fill_refusal());
        if fill.on_hover_text(text::fill_hint()).clicked() {
            self.fill_canvas(ui.ctx());
        }
    }

    /// File and Edit in one menu; in an upright window, all that has no button in its bar too.
    fn one_menu(&mut self, ui: &mut egui::Ui, fold: Fold) {
        let upright = self.style.layout == Layout::Portrait;
        if upright || fold >= Fold::Icons {
            self.name_in_menu(ui);
        }
        ui.menu_button(text::menu_file(), |ui| self.file_menu(ui));
        ui.menu_button(text::menu_edit(), |ui| self.edit_menu(ui));
        if upright {
            self.view_in_menu(ui);
            self.rest_of_menu(ui, fold);
        }
    }

    /// What the bar has no room for, the shortcuts and the languages.
    fn more_menu(&mut self, ui: &mut egui::Ui, fold: Fold) {
        if fold >= Fold::Tabs {
            self.one_menu(ui, fold);
        }
        if fold >= Fold::Code && ui.button(text::maze_code_menu()).clicked() {
            self.open_code();
        }
        if fold >= Fold::View {
            self.view_in_menu(ui);
        }
        self.rest_of_menu(ui, fold);
    }

    fn view_in_menu(&mut self, ui: &mut egui::Ui) {
        let locked = self.view_locked();
        let view = ui.add_enabled(!locked, egui::Button::selectable(self.view_shown(), text::view_settings()));
        if view.on_disabled_reason(text::locked_recording()).clicked() {
            self.toggle_view();
        }
    }

    fn rest_of_menu(&mut self, ui: &mut egui::Ui, fold: Fold) {
        if fold >= Fold::Fit {
            self.fit_menu(ui);
        }
        if fold >= Fold::Focus {
            let focus = ui.add_enabled(!self.view_locked(), egui::Button::new(text::focus()));
            let focus = focus.on_disabled_reason(text::locked_recording());
            if focus.on_hover_text(text::focus_hint()).clicked() {
                self.toggle_focus();
            }
        }
        if self.style.layout == Layout::Portrait || fold >= Fold::Code {
            ui.separator();
        }
        if ui.button(text::shortcuts()).clicked() {
            self.window = Some(Window::Help);
        }
        ui.menu_button(text::language_menu(), |ui| self.language_menu(ui));
    }

    fn name_in_menu(&self, ui: &mut egui::Ui) {
        if let Some(title) = self.title() {
            ui.add(egui::Label::new(egui::RichText::new(title).weak()).truncate());
            ui.separator();
        }
    }

    /// The languages, each by its own name.
    fn language_menu(&mut self, ui: &mut egui::Ui) {
        for (id, name) in text::languages() {
            if ui.add(egui::Button::selectable(text::language() == id, name)).clicked() && text::set_language(id) {
                self.settings.language = Some(id.to_owned());
                ui.ctx().request_repaint();
            }
        }
    }

    /// Leaves Solve once its maze is gone, as after a code that made none: Build is where to make another.
    fn keep_tab_open(&mut self) {
        if self.tab == Tab::Solve && self.maze_refusal().is_some() {
            self.tab = Tab::Build;
            self.enter_tab();
        }
    }

    /// Why each tab cannot be opened now. Mouse opens without a maze, to make or open one there.
    fn tab_refusals(&self) -> [Option<&'static str>; 4] {
        Tab::ALL.map(|tab| match tab {
            Tab::Solve | Tab::Snake => self.maze_refusal(),
            Tab::Mouse if self.build_watched() => Some(text::play_needs_still()),
            _ => None,
        })
    }

    /// Goes to a tab and shows its settings.
    pub(super) fn choose_tab(&mut self, tab: Tab) {
        self.style.page = Page::Tab;
        if tab != self.tab {
            self.tab = tab;
            self.enter_tab();
        }
    }

    /// The tabs, all the way across an upright window.
    pub(super) fn tab_row(&mut self, ui: &mut egui::Ui) {
        self.keep_tab_open();
        let names = Tab::ALL.map(Tab::name);
        let chosen = Tab::ALL.iter().position(|tab| *tab == self.tab).unwrap_or(0);
        let most = if self.style.layout == Layout::Portrait {
            f32::INFINITY
        } else {
            look::SEGMENT_WIDTH
        };
        let refusals = self.tab_refusals();
        if let Some(index) = look::segmented_or(ui, &self.style.scheme, &names, chosen, &refusals, most) {
            self.choose_tab(Tab::ALL[index]);
        }
    }

    /// The tabs folded: the open one, on a button that lists them all.
    fn tab_button(&mut self, ui: &mut egui::Ui, width: f32) {
        let button = look::button(ui, &self.style.scheme, self.tab.name(), true, true, vec2(width, 0.0));
        let at = button.rect.right_center() - vec2(13.0, 0.0);
        let colour = ui.visuals().selection.stroke.color;
        look::draw_icon(ui.painter(), at, 6.0, look::Icon::More, colour);
        menu_from(&button, |ui| {
            for (tab, refusal) in Tab::ALL.into_iter().zip(self.tab_refusals()) {
                let choice = egui::Button::selectable(tab == self.tab, tab.name());
                let choice = ui.add_enabled(refusal.is_none(), choice);
                if choice.on_disabled_reason(refusal.unwrap_or_default()).clicked() {
                    self.choose_tab(tab);
                }
            }
        });
    }

    /// The tools of the open tab. Only Build changes cells; Snake takes clicks for food, and Mouse none.
    pub(super) fn tools(&self) -> impl Iterator<Item = (Tool, &'static str, egui::Key)> + use<> {
        Self::tools_of(self.tab)
    }

    fn tools_of(tab: Tab) -> impl Iterator<Item = (Tool, &'static str, egui::Key)> + use<> {
        Tool::ALL
            .into_iter()
            .filter(move |(tool, ..)| tab == Tab::Build || (tab == Tab::Solve && !tool.edits()))
            .map(|(tool, name, key)| (tool, name(), key))
    }

    /// Picking the ends and drawing are two groups of tools.
    fn tool_groups(tab: Tab) -> (Tools, Tools) {
        Self::tools_of(tab).partition(|(tool, ..)| !tool.edits())
    }

    /// How wide a tab's tools are at this fold.
    fn strip_width(&self, ui: &egui::Ui, tab: Tab, fold: Fold) -> f32 {
        let height = look::control_height(ui);
        let widths = |tools: &Tools| -> Vec<f32> { tools.iter().map(|(_, name, _)| tool_width(ui, name)).collect() };
        // One tool, as wide as the widest so that picking another moves nothing, and the arrow.
        let folded = |tools: &Tools| group_width(&[widest(widths(tools).into_iter()), height]);
        match tab {
            Tab::Mouse => 0.0,
            Tab::Snake => {
                let [clear, random] = [text::snake_clear(), text::snake_random()].map(|name| quiet_width(ui, name));
                group_width(&if fold < Fold::Tools { [clear, random] } else { [random, height] })
            }
            Tab::Build | Tab::Solve if fold >= Fold::Tools => folded(&Self::tools_of(tab).collect()),
            Tab::Build | Tab::Solve => {
                let (ends, drawing) = Self::tool_groups(tab);
                let drawing = match drawing.is_empty() {
                    true => return group_width(&widths(&ends)),
                    false if fold < Fold::Drawing => group_width(&widths(&drawing)),
                    false => folded(&drawing),
                };
                group_width(&widths(&ends)) + ui.spacing().item_spacing.x + drawing
            }
        }
    }

    /// The least fold at which the open tab's tools take no more than `room` points.
    fn strip_fold(&self, ui: &egui::Ui, room: f32) -> Fold {
        let fits = |fold: &Fold| self.strip_width(ui, self.tab, *fold) <= room + 0.5;
        [Fold::Nothing, Fold::Drawing].into_iter().find(fits).unwrap_or(Fold::Tools)
    }

    /// The tab's tools, in `room` points across: without room for all, the drawing tools fold behind one button, and
    /// then all of them.
    pub(super) fn tool_strip(&mut self, ui: &mut egui::Ui, room: f32) {
        // A tool left over from another tab gives way to Start.
        if !self.tools().any(|(tool, ..)| tool == self.tool) {
            self.tool = Tool::Start;
        }
        let fold = self.strip_fold(ui, room);
        match self.tab {
            // Mouse has nothing to pick.
            Tab::Mouse => return,
            // Snake has no tools; its strip drops food at random.
            Tab::Snake => return self.food_strip(ui, fold),
            Tab::Build | Tab::Solve => {}
        }
        // The cells belong to a build being watched.
        let free = !self.build_watched();
        ui.add_enabled_ui(free, |ui| {
            if fold >= Fold::Tools {
                let all: Tools = self.tools().collect();
                self.folded_tools(ui, &all);
                return;
            }
            let (ends, drawing) = Self::tool_groups(self.tab);
            self.tool_group(ui, &ends);
            if fold == Fold::Drawing {
                self.folded_tools(ui, &drawing);
            } else if !drawing.is_empty() {
                self.tool_group(ui, &drawing);
            }
        });
        if self.tool.edits() {
            self.style.paint = self.tool;
        }
    }

    /// Buttons side by side in one frame.
    fn group(&mut self, ui: &mut egui::Ui, add: impl FnOnce(&mut Self, &mut egui::Ui)) {
        look::segment_frame(&self.style.scheme).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GROUP_GAP;
                add(self, ui);
            });
        });
    }

    fn tool_group(&mut self, ui: &mut egui::Ui, tools: &Tools) {
        self.group(ui, |app, ui| {
            ui.spacing_mut().button_padding.x = TOOL_PADDING;
            for &(tool, name, key) in tools {
                app.tool_button(ui, tool, name, key, 0.0);
            }
        });
    }

    /// Tools folded: the one in hand, or else the one last drawn with, and a button listing them all.
    fn folded_tools(&mut self, ui: &mut egui::Ui, tools: &Tools) {
        let find = |hand: Tool| tools.iter().find(|(tool, ..)| *tool == hand);
        let Some(&(tool, name, key)) = find(self.tool).or_else(|| find(self.style.paint)).or(tools.first()) else {
            return;
        };
        let width = widest(tools.iter().map(|(_, name, _)| tool_width(ui, name)));
        self.group(ui, |app, ui| {
            ui.spacing_mut().button_padding.x = TOOL_PADDING;
            app.tool_button(ui, tool, name, key, width);
            let more = other_button(ui);
            egui::Popup::menu(&more).gap(MENU_GAP).show(|ui| {
                for &(tool, name, key) in tools {
                    app.tool_button(ui, tool, name, key, 0.0);
                }
            });
        });
    }

    /// Snake's buttons in the tools' place; folded, clearing is behind the other.
    fn food_strip(&mut self, ui: &mut egui::Ui, fold: Fold) {
        self.group(ui, |app, ui| {
            if fold < Fold::Tools {
                app.clear_food(ui);
            }
            let random = ui
                .add_enabled(app.snake.takes_food(), quiet_button(ui, text::snake_random()))
                .on_hover_text(text::snake_random_hint());
            if random.clicked() {
                app.snake_update(super::SnakeMsg::DropRandom);
            }
            if fold >= Fold::Tools {
                let more = other_button(ui);
                egui::Popup::menu(&more).gap(MENU_GAP).show(|ui| app.clear_food(ui));
            }
        });
    }

    fn clear_food(&mut self, ui: &mut egui::Ui) {
        let clear = ui
            .add_enabled(self.snake.run.is_some(), quiet_button(ui, text::snake_clear()))
            .on_hover_text(text::snake_clear_hint());
        if clear.clicked() {
            self.snake_update(super::SnakeMsg::ClearFood);
        }
    }

    /// One tool of the strip, at least `width` wide: raised and coloured when chosen, quiet otherwise, with a dot in
    /// its colour.
    fn tool_button(&mut self, ui: &mut egui::Ui, tool: Tool, name: &'static str, key: egui::Key, width: f32) {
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
            .min_size(vec2(width, look::control_height(ui)));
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
}

/// The arrow after a folded group, which lists the rest of it.
fn other_button(ui: &mut egui::Ui) -> egui::Response {
    quiet_icon(ui, (look::Icon::More, text::other_tools()), true).on_hover_text(text::other_tools())
}

/// A square button of a group showing `icon`; `name` is what a screen reader hears.
fn quiet_icon(ui: &mut egui::Ui, (icon, name): (look::Icon, &str), enabled: bool) -> egui::Response {
    let height = look::control_height(ui);
    let button = egui::Button::new("")
        .corner_radius(look::RAISED_ROUNDING)
        .frame_when_inactive(false)
        .min_size(vec2(height, height));
    let response = ui.add_enabled(enabled, button);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, name));
    let colour = if enabled {
        ui.style().interact(&response).fg_stroke.color
    } else {
        ui.visuals().weak_text_color()
    };
    look::draw_icon(ui.painter(), response.rect.center(), height * 0.3, icon, colour);
    response
}

/// A button of a group: quiet until the pointer is on it.
fn quiet_button(ui: &egui::Ui, name: &'static str) -> egui::Button<'static> {
    egui::Button::new(name)
        .corner_radius(look::RAISED_ROUNDING)
        .frame_when_inactive(false)
        .min_size(vec2(quiet_width(ui, name), look::control_height(ui)))
}

fn quiet_width(ui: &egui::Ui, name: &str) -> f32 {
    look::text_width(ui, name) + 2.0 * ui.spacing().button_padding.x
}
