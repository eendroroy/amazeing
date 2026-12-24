//! The view settings: theme, walls, heatmap and effects. They sit in a panel beside the canvas on a
//! wide screen, and in the sheet's View tab on a narrow one.

use super::canvas::color;
use super::look::heading;
use super::reasons::DisabledReason;
use super::text::{self, Digits};
use super::{App, Tab, app_icon, look, themes};
use crate::cli::ColorScheme;
use crate::engine::HeatKind;
use crate::geometry::walls::WALL_WIDTHS;
use crate::gui::effects::STRENGTHS;
use crate::gui::lighting::{Along, EffectMode, Effects};
use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke, StrokeKind, vec2};

/// How wide the view panel starts, in points.
pub(super) const VIEW_WIDTH: f32 = 240.0;
/// How many theme strips sit side by side.
const STRIP_COLUMNS: usize = 2;
/// How many rows of strips show at once; the rest scroll.
const STRIP_ROWS_SHOWN: f32 = 4.0;
/// Room around the strips for the chosen one's outline, which the scroll area would otherwise clip.
const STRIP_MARGIN: i8 = 3;
/// How wide the closed section's strip of the chosen theme is, in points.
const HEADER_STRIP_WIDTH: f32 = 64.0;

/// Something the user does in the view settings, sent to [`App::view_update`].
#[derive(Debug, Clone, PartialEq)]
pub(super) enum ViewMsg {
    ToggleThemes,
    /// Opens a theme group, or closes them all.
    ThemeGroup(Option<themes::Category>),
    Theme(String),
    Colours,
    /// Every floor, or one.
    Floor(Option<usize>),
    Perimeter(bool),
    ThinWalls(bool),
    WallsOnly(bool),
    SeamMarks(bool),
    WallWidth(f32),
    Heatmap(Option<HeatKind>),
    EffectMode(EffectMode),
    Strength(f32),
    /// The effects as set by hand.
    Effects(Effects),
    /// Reveal on Mouse.
    MouseReveal(bool),
    /// Whether the app's icon follows the theme and the maze.
    IconFollows(bool),
}

/// What a view message leaves for the window, once the look has taken it in.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum ViewThen {
    Nothing,
    /// A choice a browser keeps at once, as it never closes the app.
    Keep,
    Theme(String),
    Colours,
    Floor(Option<usize>),
    Heatmap(Option<HeatKind>),
}

impl super::Style {
    /// Takes a view message into the look by its rules. No egui: tested alone.
    pub(super) fn view_update(&mut self, msg: ViewMsg) -> ViewThen {
        match msg {
            ViewMsg::ToggleThemes => {
                let open = !self.themes_open;
                self.themes_open = open;
                self.scroll_to_theme = open;
                // Opening opens the chosen theme's group and shows its strip.
                if open {
                    self.theme_group = themes::category(&self.theme);
                }
                return ViewThen::Keep;
            }
            // Opening a group only changes what shows; the theme stays.
            ViewMsg::ThemeGroup(group) => self.theme_group = group,
            ViewMsg::Theme(name) => return ViewThen::Theme(name),
            ViewMsg::Colours => return ViewThen::Colours,
            ViewMsg::Floor(floor) => return ViewThen::Floor(floor),
            ViewMsg::Perimeter(on) => self.show_perimeter = on,
            // Thin walls and walls only are drawn one way or the other, never both.
            ViewMsg::ThinWalls(on) => {
                self.thin_walls = on;
                self.walls_only &= !on;
            }
            ViewMsg::WallsOnly(on) => {
                self.walls_only = on;
                self.thin_walls &= !on;
            }
            ViewMsg::SeamMarks(on) => self.seam_marks = on,
            ViewMsg::WallWidth(width) => self.wall_width = width,
            ViewMsg::Heatmap(kind) => return ViewThen::Heatmap(kind),
            // A mode switches on what it allows, or for Custom keeps the effects as they are.
            ViewMsg::EffectMode(mode) => {
                self.effects_mode = mode;
                self.effects = Effects::of_mode(mode).unwrap_or(Effects { calm: false, ..self.effects });
            }
            ViewMsg::Strength(strength) => self.effect_strength = strength,
            ViewMsg::Effects(effects) => {
                let before = std::mem::replace(&mut self.effects, effects);
                self.set_by_hand(before);
            }
            ViewMsg::MouseReveal(on) => {
                self.mouse_reveal = on;
                return ViewThen::Keep;
            }
            ViewMsg::IconFollows(on) => {
                self.icon_follows = on;
                return ViewThen::Keep;
            }
        }
        ViewThen::Nothing
    }

    /// A change by hand from `before` makes the mode Custom, keeping the controls as they now are.
    pub(super) fn set_by_hand(&mut self, before: Effects) {
        if self.effects != before {
            self.effects_mode = EffectMode::Custom;
            self.effects.calm = false;
        }
    }
}

impl App {
    /// Does what the user asked in the view settings: the look's rules first, then what they leave for the window.
    pub(super) fn view_update(&mut self, msg: ViewMsg) {
        match self.style.view_update(msg) {
            ViewThen::Nothing => {}
            ViewThen::Keep =>
            {
                #[cfg(target_arch = "wasm32")]
                if let Err(error) = super::settings::store(&self.current_settings()) {
                    self.prompts.error = Some(error.to_string());
                }
            }
            ViewThen::Theme(name) => self.set_theme(&name),
            ViewThen::Colours => self.window = Some(super::menus::Window::Colours),
            ViewThen::Floor(floor) => {
                if let Some(session) = &mut self.session {
                    session.canvas.show_floor(floor);
                }
            }
            ViewThen::Heatmap(kind) => {
                if kind != self.forms.solve.heatmap {
                    self.forms.solve.heatmap = kind;
                    self.resolve();
                }
            }
        }
    }
}

impl App {
    /// Opens or closes the view settings: the panel on a wide screen, the sheet's View tab on a narrow one.
    pub(super) fn toggle_view(&mut self) {
        // The canvas keeps its size while a video is recorded.
        if self.view_locked() {
            return;
        }
        if self.style.layout.compact() {
            // The video settings give way to the view's.
            let video = std::mem::take(&mut self.style.sheet_video);
            self.style.sheet_view = video || !self.style.sheet_view;
            self.style.folded = false;
        } else {
            self.style.view_open = !self.style.view_open;
            // A browser never closes the app, so it keeps the choice as soon as it changes.
            #[cfg(target_arch = "wasm32")]
            if let Err(error) = super::settings::store(&self.current_settings()) {
                self.prompts.error = Some(error.to_string());
            }
        }
    }

    /// Whether the view settings are showing.
    pub(super) fn view_shown(&self) -> bool {
        if self.style.layout.compact() {
            self.style.sheet_view && !self.video_page_shown()
        } else {
            self.style.view_open
        }
    }

    /// Every view section, top to bottom.
    pub(super) fn view_sections(&mut self, ui: &mut egui::Ui) {
        // Short enough that a slider, its value and its name fit the panel.
        ui.spacing_mut().slider_width = 80.0;
        // Room for the first widget's hover outline, which the scroll area would otherwise clip.
        ui.add_space(3.0);
        self.theme_part(ui);
        ui.add_space(6.0);
        egui::CollapsingHeader::new(egui::RichText::new(text::effects()).strong())
            .id_salt("view-effects")
            .default_open(true)
            .show_unindented(ui, |ui| self.effects_section(ui))
            .header_response
            .on_hover_text(text::effects_hint());
        if self.session.as_ref().is_some_and(|s| s.canvas.maze().floors() > 1) {
            ui.add_space(6.0);
            heading(ui, text::floors());
            self.floors_section(ui);
        }
        ui.add_space(6.0);
        heading(ui, text::walls());
        self.walls_section(ui);
        // The snake and the mouse walk no search, so they have no heatmap.
        if !self.tab.has_walker() {
            ui.add_space(6.0);
            heading(ui, text::heatmap());
            self.heatmap_section(ui);
        }
        if app_icon::can_change() {
            ui.add_space(6.0);
            heading(ui, text::app_icon()).on_hover_text(text::app_icon_hint());
            self.icon_section(ui);
        }
    }

    /// The Theme section, which opens and closes like the others. Closed, its title shows the chosen
    /// theme's colours and name, so the choice stays in sight; its name and colours open it too.
    fn theme_part(&mut self, ui: &mut egui::Ui) {
        let open = self.style.themes_open;
        let id = ui.make_persistent_id("view-theme");
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
        state.set_open(open);
        let scheme = self.style.scheme.clone();
        let theme = text::theme_name(scheme.name_key()).to_owned();
        let (toggle, title, _) = state
            .show_header(ui, |ui| {
                let title = ui.add(egui::Label::new(egui::RichText::new(text::theme()).strong()).sense(Sense::click()));
                let mut clicked = title.clicked();
                if !open {
                    let size = vec2(HEADER_STRIP_WIDTH, strip_height(ui) - 4.0);
                    let strip = theme_strip(ui, &scheme, false, look::accent(&scheme), size);
                    let name = ui.add(egui::Label::new(egui::RichText::new(&theme).small()).truncate());
                    clicked |= strip.clicked() || name.clicked();
                }
                clicked
            })
            .body_unindented(|ui| self.theme_section(ui));
        if toggle.clicked() || title.inner {
            self.view_update(ViewMsg::ToggleThemes);
        }
    }

    /// Opens or closes the Theme section.
    #[cfg(test)]
    pub(super) fn toggle_themes(&mut self) {
        self.view_update(ViewMsg::ToggleThemes);
    }

    /// The theme groups that have themes, in menu order, each with its themes: `custom` only with `--colors`.
    pub(super) fn theme_groups(&self) -> Vec<(themes::Category, Vec<(&str, &ColorScheme)>)> {
        let custom = self.style.custom.as_ref().map(|scheme| (themes::CUSTOM, scheme));
        let cards: Vec<(&str, &ColorScheme)> = custom
            .into_iter()
            .chain(themes::all().iter().map(|(name, scheme)| (*name, scheme)))
            .collect();
        themes::Category::ALL
            .into_iter()
            .map(|category| {
                let group = cards
                    .iter()
                    .copied()
                    .filter(|(name, _)| themes::category(name) == Some(category));
                (category, group.collect::<Vec<_>>())
            })
            .filter(|(_, group)| !group.is_empty())
            .collect()
    }

    /// The themes in groups, one open at a time, each a named strip of colours per theme, in a box that
    /// shows a few rows and scrolls through the rest. The chosen theme's group shows its strip while closed.
    fn theme_section(&mut self, ui: &mut egui::Ui) {
        let accent = look::accent(&self.style.scheme);
        let gap = ui.spacing().item_spacing;
        let margin = f32::from(STRIP_MARGIN);
        // A card is its name in small type over its strip.
        let strip = strip_height(ui);
        let card = ui.text_style_height(&egui::TextStyle::Small) + gap.y + strip;
        let scroll = std::mem::take(&mut self.style.scroll_to_theme);
        let groups = self.theme_groups();
        let header = ui.text_style_height(&egui::TextStyle::Body).max(strip) + gap.y;
        let shown =
            STRIP_ROWS_SHOWN * card + (STRIP_ROWS_SHOWN - 1.0) * gap.y + groups.len() as f32 * header + 2.0 * margin;
        let mut picked = None;
        let mut toggled = None;
        egui::ScrollArea::vertical()
            .id_salt("themes")
            .max_height(shown)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                egui::Frame::NONE.inner_margin(STRIP_MARGIN).show(ui, |ui| {
                    // Rows only as tall as the cards, so that the box shows as many rows as it means to.
                    ui.spacing_mut().interact_size.y = strip;
                    let width =
                        ((ui.available_width() - gap.x * (STRIP_COLUMNS - 1) as f32) / STRIP_COLUMNS as f32).floor();
                    for (category, group) in &groups {
                        let open = self.style.theme_group == Some(*category);
                        let id = ui.make_persistent_id(("theme-category", *category));
                        let mut state =
                            egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
                        state.set_open(open);
                        let holds_chosen = group.iter().any(|(name, _)| *name == self.style.theme);
                        let (toggle, title, _) = state
                            .show_header(ui, |ui| {
                                let heading = format!("{} · {}", text::theme_category(*category), group.len());
                                let label =
                                    egui::Label::new(egui::RichText::new(heading).strong()).sense(Sense::click());
                                let mut clicked = ui.add(label).clicked();
                                if !open && holds_chosen {
                                    let size = vec2(HEADER_STRIP_WIDTH, strip_height(ui) - 4.0);
                                    let strip = theme_strip(ui, &self.style.scheme, false, accent, size);
                                    let name =
                                        egui::RichText::new(text::theme_name(self.style.scheme.name_key())).small();
                                    let name = ui.add(egui::Label::new(name).truncate().sense(Sense::click()));
                                    clicked |= strip.clicked() || name.clicked();
                                }
                                clicked
                            })
                            .body_unindented(|ui| {
                                for row in group.chunks(STRIP_COLUMNS) {
                                    ui.horizontal(|ui| {
                                        for &(name, scheme) in row {
                                            let chosen = name == self.style.theme;
                                            let layout = egui::Layout::top_down(egui::Align::Min);
                                            let shown = |ui: &mut egui::Ui| {
                                                theme_card(ui, scheme, width, (chosen, chosen && scroll), accent)
                                            };
                                            if ui.allocate_ui_with_layout(vec2(width, card), layout, shown).inner {
                                                picked = Some(name.to_owned());
                                            }
                                        }
                                    });
                                }
                            });
                        if toggle.clicked() || title.inner {
                            toggled = Some(if open { None } else { Some(*category) });
                        }
                    }
                });
            });
        if let Some(group) = toggled {
            self.view_update(ViewMsg::ThemeGroup(group));
        }
        if ui.button(text::colours_button()).on_hover_text(text::colours_hint()).clicked() {
            self.view_update(ViewMsg::Colours);
        }
        if let Some(name) = picked {
            self.view_update(ViewMsg::Theme(name));
        }
    }

    /// Every floor at once, or one with the floor below it ghosted.
    fn floors_section(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let floors = session.canvas.maze().floors();
        let mut shown = session.canvas.floor();
        let title = |floor: Option<usize>| match floor {
            None => text::all_floors().to_owned(),
            Some(floor) => text::floor(floor + 1),
        };
        let choices: Vec<Option<usize>> = std::iter::once(None).chain((0..floors).map(Some)).collect();
        let before = shown;
        look::drop_down(ui, egui::ComboBox::from_id_salt("floor shown"), &mut shown, &choices, |&floor| title(floor))
            .0
            .on_hover_text(text::floor_hint());
        if shown != before {
            self.view_update(ViewMsg::Floor(shown));
        }
    }

    fn walls_section(&mut self, ui: &mut egui::Ui) {
        let wrapped = self
            .session
            .as_ref()
            .is_some_and(|s| s.canvas.maze().wrap() != crate::maze::Wrap::None);
        let text = self.mouse_text().is_some();
        for msg in walls_view(ui, &self.style, wrapped, text) {
            self.view_update(msg);
        }
    }

    /// Off, visit order or distance; a change solves again to colour the cells.
    fn heatmap_section(&mut self, ui: &mut egui::Ui) {
        const KINDS: [Option<HeatKind>; 3] = [None, Some(HeatKind::Order), Some(HeatKind::Distance)];
        let chosen = KINDS.iter().position(|kind| *kind == self.forms.solve.heatmap).unwrap_or(0);
        let clicked = look::segmented(
            ui,
            &self.style.scheme,
            &[text::heat_off(), text::heat_order(), text::heat_distance()],
            chosen,
        );
        if let Some(index) = clicked {
            self.view_update(ViewMsg::Heatmap(KINDS[index]));
        }
    }

    /// The app's icon: that of the theme and the maze, or always the same.
    fn icon_section(&mut self, ui: &mut egui::Ui) {
        let names = [text::app_icon_follows(), text::app_icon_fixed()];
        let chosen = usize::from(!self.style.icon_follows);
        if let Some(index) = look::segmented(ui, &self.style.scheme, &names, chosen) {
            self.view_update(ViewMsg::IconFollows(index == 0));
        }
    }

    /// The effects' mode.
    #[cfg(test)]
    pub(super) fn effect_mode(&self) -> EffectMode {
        self.style.effects_mode
    }

    /// Picks a mode: it switches on what it allows, or for Custom keeps the effects as they are.
    #[cfg(test)]
    pub(super) fn set_effect_mode(&mut self, mode: EffectMode) {
        self.view_update(ViewMsg::EffectMode(mode));
    }

    fn effects_section(&mut self, ui: &mut egui::Ui) {
        let racing = self.tab == Tab::Solve && self.race.is_some();
        for msg in effects_view(ui, &self.style, self.tab, racing) {
            self.view_update(msg);
        }
    }

    /// A change by hand from `before` makes the mode Custom, keeping the controls as they now are.
    #[cfg(test)]
    pub(super) fn effects_set_by_hand(&mut self, before: Effects) {
        self.style.set_by_hand(before);
    }
}

/// The wall boxes and thickness drawn from the look: only what the user changed comes back. All are off while `text`
/// stands in for the walls.
fn walls_view(ui: &mut egui::Ui, style: &super::Style, wrapped: bool, text: bool) -> Vec<ViewMsg> {
    let mut msgs = vec![];
    let (mut perimeter, mut thin, mut only, mut seams, mut width) =
        (style.show_perimeter, style.thin_walls, style.walls_only, style.seam_marks, style.wall_width);
    // Three boxes do not fit on one line of the panel; they wrap.
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!text, egui::Checkbox::new(&mut perimeter, text::perimeter()))
            .on_disabled_reason(text::walls_as_text())
            .changed()
        {
            msgs.push(ViewMsg::Perimeter(perimeter));
        }
        if ui
            .add_enabled(!text, egui::Checkbox::new(&mut thin, text::thin_walls()))
            .on_hover_text(text::thin_walls_hint())
            .on_disabled_reason(text::walls_as_text())
            .changed()
        {
            msgs.push(ViewMsg::ThinWalls(thin));
        }
        if ui
            .add_enabled(!text, egui::Checkbox::new(&mut only, text::walls_only()))
            .on_hover_text(text::walls_only_hint())
            .on_disabled_reason(text::walls_as_text())
            .changed()
        {
            msgs.push(ViewMsg::WallsOnly(only));
        }
    });
    if ui
        .add_enabled(wrapped, egui::Checkbox::new(&mut seams, text::seam_marks()))
        .on_hover_text(text::seam_marks_hint())
        .on_disabled_reason(text::seam_marks_needs_wrap())
        .changed()
    {
        msgs.push(ViewMsg::SeamMarks(seams));
    }
    if ui
        .add_enabled(
            !text && (style.thin_walls || style.walls_only),
            egui::Slider::new(&mut width, WALL_WIDTHS)
                .digits()
                .step_by(0.5)
                .text(text::thickness()),
        )
        .on_hover_text(text::thickness_hint())
        .on_disabled_reason(if text { text::walls_as_text() } else { text::thickness_needs_thin() })
        .changed()
    {
        msgs.push(ViewMsg::WallWidth(width));
    }
    msgs
}

/// The four modes, then every control, each enabled as the mode allows, drawn from the look. A control the mode
/// disables is off, as is one a race on screen has no use for. The toggles are set on a copy, which comes back if the
/// user changed it.
fn effects_view(ui: &mut egui::Ui, style: &super::Style, tab: Tab, racing: bool) -> Vec<ViewMsg> {
    let mut msgs = vec![];
    let names = EffectMode::ALL.map(EffectMode::name);
    let chosen = EffectMode::ALL.iter().position(|m| *m == style.effects_mode).unwrap_or(0);
    if let Some(index) = look::segmented(ui, &style.scheme, &names, chosen) {
        let mode = EffectMode::ALL[index];
        msgs.push(ViewMsg::EffectMode(mode));
        // Picked here these switch on all that Mouse lists; a preset or a pick on another tab leaves its own Reveal be.
        if tab == Tab::Mouse && matches!(mode, EffectMode::Calm | EffectMode::All) {
            msgs.push(ViewMsg::MouseReveal(true));
        }
    }
    let mode = style.effects_mode;
    // What the mode does, under it.
    ui.add(egui::Label::new(egui::RichText::new(mode.summary()).small().weak()).wrap());
    let mut strength = style.effect_strength;
    if ui
        .add_enabled(
            mode != EffectMode::None,
            egui::Slider::new(&mut strength, STRENGTHS)
                .digits()
                .step_by(0.1)
                .text(text::strength()),
        )
        .on_hover_text(text::strength_hint())
        .changed()
    {
        msgs.push(ViewMsg::Strength(strength));
    }
    let mut effects = style.effects;
    // Mouse has a Reveal of its own in the place of a solve's.
    let own = style.mouse_reveal && mode != EffectMode::None;
    if tab == Tab::Mouse {
        effects.along.reveal = own;
    }
    ui.add_space(4.0);
    effect_toggles(ui, &mut effects, mode, tab, racing);
    if tab == Tab::Mouse {
        let set = std::mem::replace(&mut effects.along.reveal, style.effects.along.reveal);
        if set != own {
            msgs.push(ViewMsg::MouseReveal(set));
        }
    }
    if effects != style.effects {
        msgs.push(ViewMsg::Effects(effects));
    }
    msgs
}

/// What the effects that differ between the tabs do on one of them.
struct Hints {
    torch: &'static str,
    ripple: &'static str,
    trail: &'static str,
    reveal: &'static str,
    transitions: &'static str,
    flow: &'static str,
}

impl Hints {
    fn of(tab: Tab, racing: bool) -> Self {
        let run = Self {
            torch: text::torch_about(),
            ripple: text::ripple_about(),
            trail: text::trail_about(),
            reveal: text::reveal_about(),
            transitions: text::cell_transitions_about(),
            flow: text::flow_about(),
        };
        match tab {
            Tab::Build => Self {
                transitions: text::cell_transitions_build_about(),
                flow: text::flow_build_about(),
                ..run
            },
            // No burst crosses a race.
            Tab::Solve if racing => run,
            Tab::Solve => Self {
                ripple: text::ripple_solve_about(),
                ..run
            },
            Tab::Snake => Self {
                torch: text::torch_snake_about(),
                ripple: text::ripple_snake_about(),
                trail: text::trail_snake_about(),
                ..run
            },
            Tab::Mouse => Self {
                torch: text::torch_mouse_about(),
                ripple: text::ripple_mouse_about(),
                trail: text::trail_mouse_about(),
                reveal: text::reveal_mouse_about(),
                ..run
            },
        }
    }
}

/// The effects along a run that `tab` lists, those that show there; the others keep their state.
fn listed_on(tab: Tab) -> Along {
    match tab {
        Tab::Build => Along::for_build(),
        Tab::Snake => Along::for_snake(),
        Tab::Mouse => Along {
            reveal: true,
            ..Along::for_snake()
        },
        Tab::Solve => Along::every(true),
    }
}

/// All, then a toggle for every effect `tab` shows, enabled as `mode` allows and a race on screen, if `racing`, shows it.
fn effect_toggles(ui: &mut egui::Ui, effects: &mut Effects, mode: EffectMode, tab: Tab, racing: bool) {
    let allowed = mode.allows();
    // Which toggles the mode leaves enabled, and why the others are not.
    let listed = listed_on(tab);
    let left = if racing { Along::for_race() } else { Along::every(true) };
    let open = Along {
        pop: allowed.moving,
        flow: allowed.moving,
        ..Along::every(allowed.colours)
    }
    .and(listed)
    .and(left);
    let (torch_open, ripple_open) = (allowed.light, allowed.moving);
    let why = if mode == EffectMode::None {
        text::effects_off_by_none()
    } else {
        text::effects_off_by_calm()
    };
    let on = effects.along.and(open).count()
        + usize::from(torch_open && effects.torch)
        + usize::from(ripple_open && effects.ripple);
    let total = open.count() + usize::from(torch_open) + usize::from(ripple_open);
    // What a race leaves out keeps its state for the next single solver.
    let without = |kept: bool| if kept { why } else { text::effects_off_by_race() };
    let hints = Hints::of(tab, racing);
    let along = &mut effects.along;
    let toggles = [
        (&mut effects.torch, text::torch(), hints.torch, torch_open, why),
        (&mut effects.ripple, text::ripple(), hints.ripple, ripple_open, why),
        (&mut along.trail, text::trail(), hints.trail, open.trail, why),
        (&mut along.transitions, text::cell_transitions(), hints.transitions, open.transitions, why),
        (&mut along.pop, text::pop(), text::pop_about(), open.pop, why),
        (&mut along.reveal, text::reveal(), hints.reveal, open.reveal, why),
        (&mut along.flow, text::flow(), hints.flow, open.flow, without(left.flow)),
        (&mut along.frontier, text::frontier(), text::frontier_about(), open.frontier, without(left.frontier)),
        (&mut along.backtrack, text::backtrack(), text::backtrack_about(), open.backtrack, why),
        (&mut along.beacon, text::beacon(), text::beacon_about(), open.beacon, why),
    ];
    let listed = [
        true,
        true,
        listed.trail,
        listed.transitions,
        listed.pop,
        listed.reveal,
        listed.flow,
        listed.frontier,
        listed.backtrack,
        listed.beacon,
    ];
    let toggles = toggles
        .into_iter()
        .zip(listed)
        .filter_map(|(toggle, listed)| listed.then_some(toggle));
    let mut every = total > 0 && on == total;
    let mut all_changed = false;
    // All, then the effects listed, two to a row.
    let column = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
    egui::Grid::new("effects").num_columns(2).max_col_width(column).show(ui, |ui| {
        let all = egui::Checkbox::new(&mut every, text::all_effects()).indeterminate(on > 0 && on < total);
        all_changed = ui
            .add_enabled(total > 0, all)
            .on_hover_text(text::all_effects_hint())
            .on_disabled_reason(why)
            .changed();
        for (index, (on, name, hint, enabled, why)) in toggles.enumerate() {
            if index % 2 == 1 {
                ui.end_row();
            }
            ui.add_enabled(enabled, egui::Checkbox::new(on, name))
                .on_hover_text(hint)
                .on_disabled_reason(why);
        }
        ui.end_row();
    });
    if all_changed {
        effects.along = effects.along.with(open, every);
        if torch_open {
            effects.torch = every;
        }
        if ripple_open {
            effects.ripple = every;
        }
    }
}

/// How tall a theme's strip of colours is: 16 for a mouse, 28 for fingers.
fn strip_height(ui: &egui::Ui) -> f32 {
    look::control_height(ui) - 8.0
}

/// A theme's name in small type over its strip, `width` wide; `chosen`, and to be `scrolled` to. Whether it was
/// clicked.
fn theme_card(
    ui: &mut egui::Ui,
    scheme: &ColorScheme,
    width: f32,
    (chosen, scrolled): (bool, bool),
    accent: Color32,
) -> bool {
    ui.set_width(width);
    let shown = text::theme_name(scheme.name_key());
    let text = egui::RichText::new(shown).small();
    let text = if chosen { text.color(accent) } else { text.weak() };
    let label = ui.add(egui::Label::new(text).truncate().sense(Sense::click()));
    let strip = theme_strip(ui, scheme, chosen, accent, vec2(width, strip_height(ui)));
    if scrolled {
        strip.scroll_to_me(Some(egui::Align::Center));
    }
    label.clicked() || strip.on_hover_text(shown).clicked()
}

/// A theme's colours side by side on its background: open, wall, start, goal, route and the cells
/// a run has reached. The chosen one is outlined in the window's accent.
fn theme_strip(
    ui: &mut egui::Ui,
    scheme: &ColorScheme,
    chosen: bool,
    accent: Color32,
    size: egui::Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let radius = CornerRadius::same(4);
    painter.rect_filled(rect, radius, color(scheme.color_bg));
    let colours = [
        scheme.color_open,
        scheme.color_block,
        scheme.color_source,
        scheme.color_destination,
        scheme.color_path,
        scheme.color_visiting,
    ];
    let inner = rect.shrink(3.0);
    let gap = 1.0;
    let side = (inner.width() - gap * (colours.len() - 1) as f32) / colours.len() as f32;
    for (index, hex) in colours.into_iter().enumerate() {
        let min = egui::pos2(inner.min.x + index as f32 * (side + gap), inner.min.y);
        let swatch = egui::Rect::from_min_size(min, vec2(side, inner.height()));
        painter.rect_filled(swatch, CornerRadius::same(2), color(hex));
    }
    let outline = if chosen {
        Stroke::new(2.0, accent)
    } else if response.hovered() || response.has_focus() {
        ui.visuals().widgets.hovered.bg_stroke
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke
    };
    painter.rect_stroke(rect, radius, outline, StrokeKind::Outside);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_tab_says_what_its_own_effects_do() {
        let of = |tab, racing| Hints::of(tab, racing);
        let (build, solve, race) = (of(Tab::Build, false), of(Tab::Solve, false), of(Tab::Solve, true));
        assert_ne!(build.flow, solve.flow, "a build floods, a solve sends a band");
        assert_ne!(build.transitions, solve.transitions, "only a build opens cells from a side");
        assert_ne!(build.ripple, solve.ripple, "only a solve ends in a burst");
        assert_eq!(race.ripple, build.ripple, "and none crosses a race");
        let (snake, mouse) = (of(Tab::Snake, false), of(Tab::Mouse, false));
        for hint in [|hints: &Hints| hints.torch, |hints: &Hints| hints.ripple, |hints: &Hints| hints.trail] {
            assert_ne!(hint(&snake), hint(&mouse));
            assert!(hint(&snake) != hint(&solve) && hint(&mouse) != hint(&solve));
        }
        assert_ne!(mouse.reveal, solve.reveal, "a mouse sees sides, a solve reaches cells");
    }
}
