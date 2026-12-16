//! The view settings: theme, walls, heatmap and effects. They sit in a panel beside the canvas on a
//! wide screen, and in the sheet's View tab on a narrow one.

use super::canvas::color;
use super::look::heading;
use super::{App, Tab, look, themes};
use crate::cli::ColorScheme;
use crate::engine::HeatKind;
use crate::geometry::walls::WALL_WIDTHS;
use crate::gui::effects::STRENGTHS;
use crate::gui::lighting::{Along, EffectMode, Effects};
use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke, StrokeKind, vec2};

/// How wide the view panel starts, in points.
pub(super) const VIEW_WIDTH: f32 = 240.0;
/// How tall a theme's strip of colours is, in points.
const STRIP_HEIGHT: f32 = 16.0;
/// How many theme strips sit side by side.
const STRIP_COLUMNS: usize = 2;
/// How many rows of strips show at once; the rest scroll.
const STRIP_ROWS_SHOWN: f32 = 4.0;
/// Room around the strips for the chosen one's outline, which the scroll area would otherwise clip.
const STRIP_MARGIN: i8 = 3;
/// How wide the closed section's strip of the chosen theme is, in points.
const HEADER_STRIP_WIDTH: f32 = 64.0;

impl App {
    /// Opens or closes the view settings: the panel on a wide screen, the sheet's View tab on a narrow one.
    pub(super) fn toggle_view(&mut self) {
        // The canvas keeps its size while a video is recorded.
        if self.view_locked() {
            return;
        }
        if self.style.layout.compact() {
            self.style.sheet_view = !self.style.sheet_view;
            self.style.folded = false;
        } else {
            self.style.view_open = !self.style.view_open;
            // A browser never closes the app, so it keeps the choice as soon as it changes.
            #[cfg(target_arch = "wasm32")]
            if let Err(error) = super::settings::store(&self.current_settings()) {
                self.prompts.error = Some(error);
            }
        }
    }

    /// Whether the view settings are showing.
    pub(super) fn view_shown(&self) -> bool {
        if self.style.layout.compact() {
            self.style.sheet_view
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
        egui::CollapsingHeader::new(egui::RichText::new("Effects").strong())
            .id_salt("view-effects")
            .default_open(true)
            .show_unindented(ui, |ui| self.effects_section(ui))
            .header_response
            .on_hover_text("Shown while a run is watched, and not while comparing solvers");
        if self.session.as_ref().is_some_and(|s| s.canvas.maze.floors() > 1) {
            ui.add_space(6.0);
            heading(ui, "Floors");
            self.floors_section(ui);
        }
        ui.add_space(6.0);
        heading(ui, "Walls");
        self.walls_section(ui);
        ui.add_space(6.0);
        heading(ui, "Heatmap");
        self.heatmap_section(ui);
    }

    /// The Theme section, which opens and closes like the others. Closed, its title shows the chosen
    /// theme's colours and name, so the choice stays in sight; its name and colours open it too.
    fn theme_part(&mut self, ui: &mut egui::Ui) {
        let open = self.style.themes_open;
        let id = ui.make_persistent_id("view-theme");
        let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
        state.set_open(open);
        let scheme = self.style.scheme.clone();
        let theme = self.style.theme.clone();
        let (toggle, title, _) = state
            .show_header(ui, |ui| {
                let title = ui.add(egui::Label::new(egui::RichText::new("Theme").strong()).sense(Sense::click()));
                let mut clicked = title.clicked();
                if !open {
                    let size = vec2(HEADER_STRIP_WIDTH, STRIP_HEIGHT - 4.0);
                    let strip = theme_strip(ui, &scheme, false, look::accent(&scheme), size);
                    let name = ui.add(egui::Label::new(egui::RichText::new(&theme).small()).truncate());
                    clicked |= strip.clicked() || name.clicked();
                }
                clicked
            })
            .body_unindented(|ui| self.theme_section(ui));
        if toggle.clicked() || title.inner {
            self.style.themes_open = !open;
            // Opening shows the chosen theme, wherever it sits in the list.
            self.style.scroll_to_theme = !open;
            #[cfg(target_arch = "wasm32")]
            if let Err(error) = super::settings::store(&self.current_settings()) {
                self.prompts.error = Some(error);
            }
        }
    }

    /// A named strip of colours per theme, `custom` first when there is one, in a box that shows a few rows
    /// and scrolls through the rest.
    fn theme_section(&mut self, ui: &mut egui::Ui) {
        let custom = self.style.custom.as_ref().map(|scheme| (themes::CUSTOM, scheme));
        let cards: Vec<(&str, &ColorScheme)> = custom
            .into_iter()
            .chain(themes::all().iter().map(|(name, scheme)| (*name, scheme)))
            .collect();
        let accent = look::accent(&self.style.scheme);
        let gap = ui.spacing().item_spacing;
        let margin = f32::from(STRIP_MARGIN);
        // A card is its name in small type over its strip.
        let card = ui.text_style_height(&egui::TextStyle::Small) + gap.y + STRIP_HEIGHT;
        let shown = STRIP_ROWS_SHOWN * card + (STRIP_ROWS_SHOWN - 1.0) * gap.y + 2.0 * margin;
        let scroll = std::mem::take(&mut self.style.scroll_to_theme);
        let mut picked = None;
        egui::ScrollArea::vertical()
            .id_salt("themes")
            .max_height(shown)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                egui::Frame::NONE.inner_margin(STRIP_MARGIN).show(ui, |ui| {
                    // Rows only as tall as the cards, so that the box shows as many rows as it means to.
                    ui.spacing_mut().interact_size.y = STRIP_HEIGHT;
                    let width =
                        ((ui.available_width() - gap.x * (STRIP_COLUMNS - 1) as f32) / STRIP_COLUMNS as f32).floor();
                    let (light, dark): (Vec<_>, Vec<_>) = cards.iter().partition(|(_, scheme)| scheme.is_light());
                    for (heading, group) in [("Dark", dark), ("Light", light)] {
                        if group.is_empty() {
                            continue;
                        }
                        subheading(ui, heading);
                        for row in group.chunks(STRIP_COLUMNS) {
                            ui.horizontal(|ui| {
                                for &&(name, scheme) in row {
                                    let chosen = name == self.style.theme;
                                    let layout = egui::Layout::top_down(egui::Align::Min);
                                    ui.allocate_ui_with_layout(vec2(width, card), layout, |ui| {
                                        ui.set_width(width);
                                        let mut text = egui::RichText::new(name).small();
                                        text = if chosen { text.color(accent) } else { text.weak() };
                                        let label = ui.add(egui::Label::new(text).truncate().sense(Sense::click()));
                                        let strip = theme_strip(ui, scheme, chosen, accent, vec2(width, STRIP_HEIGHT));
                                        if chosen && scroll {
                                            strip.scroll_to_me(Some(egui::Align::Center));
                                        }
                                        if label.clicked() || strip.on_hover_text(name).clicked() {
                                            picked = Some(name.to_owned());
                                        }
                                    });
                                }
                            });
                        }
                    }
                });
            });
        if ui
            .small_button("Colours…")
            .on_hover_text("Every colour of this theme and what it paints")
            .clicked()
        {
            self.window = Some(super::menus::Window::Colours);
        }
        if let Some(name) = picked {
            self.set_theme(&name);
        }
    }

    /// Every floor at once, or one with the floor below it ghosted.
    fn floors_section(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &mut self.session else { return };
        let floors = session.canvas.maze.floors();
        let mut shown = session.canvas.floor();
        let title = |floor: Option<usize>| match floor {
            None => "All floors".to_owned(),
            Some(floor) => format!("Floor {}", floor + 1),
        };
        egui::ComboBox::from_id_salt("floor shown")
            .selected_text(title(shown))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut shown, None, title(None));
                for floor in 0..floors {
                    ui.selectable_value(&mut shown, Some(floor), title(Some(floor)));
                }
            })
            .response
            .on_hover_text("Show one floor, the floor below it faint underneath (Page Up and Page Down), or all");
        session.canvas.show_floor(shown);
    }

    fn walls_section(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.style.show_perimeter, "Perimeter");
            ui.checkbox(&mut self.style.thin_walls, "Thin walls")
                .on_hover_text("Draw passages as cells and walls as lines between them");
        });
        let wrapped = self
            .session
            .as_ref()
            .is_some_and(|s| s.canvas.maze.wrap() != crate::maze::Wrap::None);
        ui.add_enabled(wrapped, egui::Checkbox::new(&mut self.style.seam_marks, "Seam marks"))
            .on_hover_text("Mark each passage across a wrapped grid's edges, a colour per passage, on both sides")
            .on_disabled_hover_text("Only a wrapped grid has seams");
        ui.add_enabled(
            self.style.thin_walls,
            egui::Slider::new(&mut self.style.wall_width, WALL_WIDTHS)
                .step_by(0.5)
                .text("Thickness"),
        )
        .on_hover_text("How thick thin walls are, as exports draw them")
        .on_disabled_hover_text("Needs thin walls");
    }

    /// Off, visit order or distance; a change solves again to colour the cells.
    fn heatmap_section(&mut self, ui: &mut egui::Ui) {
        const KINDS: [Option<HeatKind>; 3] = [None, Some(HeatKind::Order), Some(HeatKind::Distance)];
        let chosen = KINDS.iter().position(|kind| *kind == self.forms.solve.heatmap).unwrap_or(0);
        let clicked = look::segmented(ui, &self.style.scheme, &["Off", "Order", "Distance"], chosen);
        if let Some(index) = clicked.filter(|index| *index != chosen) {
            self.forms.solve.heatmap = KINDS[index];
            self.resolve();
        }
    }

    /// The effects' mode.
    #[cfg(test)]
    pub(super) fn effect_mode(&self) -> EffectMode {
        self.style.effects_mode
    }

    /// Picks a mode: it switches on what it allows, or for Custom keeps the effects as they are.
    pub(super) fn set_effect_mode(&mut self, mode: EffectMode) {
        self.style.effects_mode = mode;
        self.style.effects = match Effects::of_mode(mode) {
            Some(effects) => effects,
            None => Effects {
                calm: false,
                ..self.style.effects
            },
        };
    }

    /// The four modes, then every control, each enabled as the mode allows. A control the mode
    /// disables is off.
    fn effects_section(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.style.reduce_motion, "Reduce motion").on_hover_text(
            "Turns every effect off, whatever the mode, a preset or a run asks, and keeps it off; remembered",
        );
        if self.style.reduce_motion {
            ui.add(
                egui::Label::new(egui::RichText::new("Effects are off while Reduce motion is on").small().weak())
                    .wrap(),
            );
            return;
        }
        let names = EffectMode::ALL.map(EffectMode::name);
        let chosen = EffectMode::ALL.iter().position(|m| *m == self.style.effects_mode).unwrap_or(0);
        if let Some(index) = look::segmented(ui, &self.style.scheme, &names, chosen) {
            self.set_effect_mode(EffectMode::ALL[index]);
        }
        let mode = self.style.effects_mode;
        let allowed = mode.allows();
        // What the mode does, under it.
        ui.add(egui::Label::new(egui::RichText::new(mode.summary()).small().weak()).wrap());
        ui.add_enabled(
            mode != EffectMode::None,
            egui::Slider::new(&mut self.style.effect_strength, STRENGTHS)
                .step_by(0.1)
                .text("Strength"),
        )
        .on_hover_text(
            "How far the effects reach and how strong they are. Their size follows the canvas, not the cells; \
                 with very many cells in reach, the ones that move cells pause",
        );
        let before = self.style.effects;
        let effects = &mut self.style.effects;
        ui.add_space(4.0);
        // Which toggles the mode leaves enabled, and why the others are not.
        // The Build tab lists only the effects a build shows; the others keep their state.
        let listed = if self.tab == Tab::Build {
            Along::for_build()
        } else {
            Along::every(true)
        };
        let open = Along {
            pop: allowed.moving,
            flow: allowed.moving,
            ..Along::every(allowed.colours)
        }
        .and(listed);
        let (torch_open, ripple_open) = (allowed.light, allowed.moving);
        let why = if mode == EffectMode::None {
            "None turns every effect off"
        } else {
            "Calm leaves out the effects that move"
        };
        let on = effects.along.and(open).count()
            + usize::from(torch_open && effects.torch)
            + usize::from(ripple_open && effects.ripple);
        let total = open.count() + usize::from(torch_open) + usize::from(ripple_open);
        let along = &mut effects.along;
        let toggles = [
            (&mut effects.torch, "Torch", "Cells fade toward the background away from the newest cell", torch_open),
            (
                &mut effects.ripple,
                "Ripple",
                "Each newly reached cell starts a ring of light that pushes cells gently aside. When a watched solve \
                 finds the goal a burst runs back along the route",
                ripple_open,
            ),
            (
                &mut along.trail,
                "Trail",
                "Newly reached cells keep a fading glow in the accent, like a comet's tail",
                open.trail,
            ),
            (&mut along.pop, "Pop", "Newly carved or visited cells grow to full size", open.pop),
            (
                &mut along.reveal,
                "Reveal",
                "Cells the run has not reached yet sit dimmed, as under fog, until it ends",
                open.reveal,
            ),
            (
                &mut along.flow,
                "Flow",
                "A bright band travels along the found route, start to goal, at the run's speed; after a build, one wave floods the maze from the start",
                open.flow,
            ),
            (
                &mut along.frontier,
                "Frontier",
                "Cells a solve is done with that still have an unreached open cell beside them show a breathing door, \
                 lighter or darker than the cells around it: the open doors it left behind. Only while solving; \
                 breadth-first solves leave few",
                open.frontier,
            ),
            (
                &mut along.backtrack,
                "Backtrack",
                "Cells the run steps back past turn a muted grey, so dead ends stand out",
                open.backtrack,
            ),
            (
                &mut along.beacon,
                "Beacon",
                "A soft halo around the start and the goal, so they are found at a glance",
                open.beacon,
            ),
        ];
        let listed = [
            true,
            true,
            listed.trail,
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
        egui::Grid::new("effects").num_columns(2).show(ui, |ui| {
            let all = egui::Checkbox::new(&mut every, "All").indeterminate(on > 0 && on < total);
            all_changed = ui
                .add_enabled(total > 0, all)
                .on_hover_text("Switch every enabled effect on, or off")
                .on_disabled_hover_text(why)
                .changed();
            for (index, (on, name, hint, enabled)) in toggles.enumerate() {
                if index % 2 == 1 {
                    ui.end_row();
                }
                ui.add_enabled(enabled, egui::Checkbox::new(on, name))
                    .on_hover_text(hint)
                    .on_disabled_hover_text(why);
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
        self.effects_set_by_hand(before);
    }

    /// A change by hand from `before` makes the mode Custom, keeping the controls as they now are.
    pub(super) fn effects_set_by_hand(&mut self, before: Effects) {
        if self.style.effects != before {
            self.style.effects_mode = EffectMode::Custom;
            self.style.effects.calm = false;
        }
    }
}

/// A group's name within a section: smaller and quieter than the section's.
fn subheading(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).small().weak());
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
