//! The view settings: theme, walls, heatmap and effects. They sit in a panel beside the canvas on a
//! wide screen, and in the sheet's View tab on a narrow one.

use super::canvas::color;
use super::{App, look, themes};
use crate::cli::ColorScheme;
use crate::engine::HeatKind;
use crate::geometry::walls::WALL_WIDTHS;
use crate::gui::effects::STRENGTHS;
use crate::gui::lighting::{Lamp, Lens, Ripple};
use eframe::egui::{self, Color32, CornerRadius, Sense, Stroke, StrokeKind, vec2};

/// How wide the view panel starts, in points.
pub(super) const VIEW_WIDTH: f32 = 240.0;
/// How tall a theme card's preview is, in points.
const PREVIEW_HEIGHT: f32 = 34.0;
/// How many theme cards sit side by side.
const CARD_COLUMNS: usize = 2;

impl App {
    /// Opens or closes the view settings: the panel on a wide screen, the sheet's View tab on a narrow one.
    pub(super) fn toggle_view(&mut self) {
        if self.style.narrow {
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
        if self.style.narrow {
            self.style.sheet_view
        } else {
            self.style.view_open
        }
    }

    /// Every view section, top to bottom.
    pub(super) fn view_sections(&mut self, ui: &mut egui::Ui) {
        // Room for the first card's hover outline, which the scroll area would otherwise clip.
        ui.add_space(3.0);
        egui::CollapsingHeader::new(egui::RichText::new("Theme").strong())
            .id_salt("view-theme")
            .default_open(true)
            .show_unindented(ui, |ui| self.theme_section(ui));
        ui.add_space(6.0);
        egui::CollapsingHeader::new(egui::RichText::new("Effects").strong())
            .id_salt("view-effects")
            .default_open(true)
            .show_unindented(ui, |ui| self.effects_section(ui))
            .header_response
            .on_hover_text("Shown while a run is watched, and not while comparing solvers");
        ui.add_space(6.0);
        heading(ui, "Walls");
        self.walls_section(ui);
        ui.add_space(6.0);
        heading(ui, "Heatmap");
        self.heatmap_section(ui);
    }

    /// A card per theme, `custom` first when there is one.
    fn theme_section(&mut self, ui: &mut egui::Ui) {
        let custom = self.style.custom.as_ref().map(|scheme| (themes::CUSTOM, scheme));
        let cards: Vec<(&str, &ColorScheme)> = custom
            .into_iter()
            .chain(themes::all().iter().map(|(name, scheme)| (*name, scheme)))
            .collect();
        let gap = ui.spacing().item_spacing.x;
        let width = ((ui.available_width() - gap * (CARD_COLUMNS - 1) as f32) / CARD_COLUMNS as f32).floor();
        let accent = look::accent(&self.style.scheme);
        let mut picked = None;
        for row in cards.chunks(CARD_COLUMNS) {
            ui.horizontal(|ui| {
                for &(name, scheme) in row {
                    if theme_card(ui, name, scheme, name == self.style.theme, accent, width).clicked() {
                        picked = Some(name.to_owned());
                    }
                }
            });
        }
        if let Some(name) = picked {
            self.set_theme(&name);
        }
    }

    fn walls_section(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.style.show_perimeter, "Perimeter");
        ui.checkbox(&mut self.style.thin_walls, "Thin walls")
            .on_hover_text("Draw passages as cells and walls as lines between them");
        ui.add_enabled(
            self.style.thin_walls,
            egui::Slider::new(&mut self.style.wall_width, WALL_WIDTHS)
                .step_by(0.5)
                .text("Thickness"),
        )
        .on_hover_text("How thick thin walls are, in pixels at 100% zoom")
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

    fn effects_section(&mut self, ui: &mut egui::Ui) {
        ui.add(
            egui::Slider::new(&mut self.style.effect_strength, STRENGTHS)
                .step_by(0.1)
                .text("Strength"),
        )
        .on_hover_text(
            "How far the effects reach and how strong they are. Their size follows the canvas, not the cells; \
                 with very many cells in reach, the ones that move cells pause",
        );
        let scheme = self.style.scheme.clone();
        let effects = &mut self.style.effects;
        ui.checkbox(&mut effects.calm, "Calm").on_hover_text(
            "Keeps the light, and the effects that only change colours where cells stand. Leaves out the lens, \
                 ripples, pop and flow, which move",
        );
        let calm = effects.calm;
        ui.add_space(4.0);
        subheading(ui, "Around the newest cell");
        const LAMPS: [Lamp; 3] = [Lamp::Off, Lamp::Torch, Lamp::Glow];
        choice(ui, &scheme, "Light", &["Off", "Torch", "Glow"], &LAMPS, &mut effects.light)
            .on_hover_text("Torch fades cells toward the background away from the newest cell; glow tints the cells near it in the accent");
        ui.add_enabled_ui(!calm, |ui| {
            const LENSES: [Lens; 2] = [Lens::Off, Lens::Magnify];
            choice(ui, &scheme, "Lens", &["Off", "Magnify"], &LENSES, &mut effects.lens)
                .on_hover_text("Draws the cells near the newest cell a little larger");
            const RIPPLES: [Ripple; 3] = [Ripple::Off, Ripple::Colour, Ripple::Shape];
            choice(ui, &scheme, "Ripple", &["Off", "Colour", "Shape"], &RIPPLES, &mut effects.ripple)
                .on_hover_text("Each newly reached cell starts a ring, as light and shade or pushing cells aside. When a watched solve finds the goal a burst runs back along the route; when a watched generation ends a sweep crosses the maze");
        });
        ui.add_space(6.0);
        subheading(ui, "Along the run");
        let along = &mut effects.along;
        // Calm leaves out the effects that move.
        let toggles = [
            (
                &mut along.trail,
                "Trail",
                "Newly reached cells keep a fading glow in the accent, like a comet's tail",
                true,
            ),
            (&mut along.pop, "Pop", "Newly carved or visited cells grow to full size", !calm),
            (
                &mut along.reveal,
                "Reveal",
                "Cells the run has not reached yet sit dimmed, as under fog, until it ends",
                true,
            ),
            (&mut along.flow, "Flow", "A bright band travels along the found route, again and again", !calm),
            (
                &mut along.frontier,
                "Frontier",
                "The cells a solve may grow from next glow softly. Only while solving: a generation has no frontier to show",
                true,
            ),
            (
                &mut along.backtrack,
                "Backtrack",
                "Cells the run steps back past turn a muted grey, so dead ends stand out",
                true,
            ),
        ];
        for (on, name, hint, enabled) in toggles {
            ui.add_enabled(enabled, egui::Checkbox::new(on, name)).on_hover_text(hint);
        }
    }
}

/// A group's name within a section: smaller and quieter than the section's.
fn subheading(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).small().weak());
}

/// A segmented control picking one of `values`, under its name `label`. The name sits above
/// rather than beside it, since three choices need the panel's whole width.
fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    scheme: &ColorScheme,
    label: &str,
    names: &[&str],
    values: &[T],
    value: &mut T,
) -> egui::Response {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(label);
        let chosen = values.iter().position(|v| v == value).unwrap_or(0);
        if let Some(index) = look::segmented(ui, scheme, names, chosen) {
            *value = values[index];
        }
    })
    .response
}

fn heading(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.label(egui::RichText::new(text).strong())
}

/// A small preview of a theme above its name: a row of open and wall cells on its background,
/// with its start and goal. The chosen card is outlined in the window's accent.
fn theme_card(
    ui: &mut egui::Ui,
    name: &str,
    scheme: &ColorScheme,
    chosen: bool,
    accent: Color32,
    width: f32,
) -> egui::Response {
    let label = ui.text_style_height(&egui::TextStyle::Small);
    let (rect, response) = ui.allocate_exact_size(vec2(width, PREVIEW_HEIGHT + label + 4.0), Sense::click());
    let preview = egui::Rect::from_min_size(rect.min, vec2(width, PREVIEW_HEIGHT));
    let painter = ui.painter();
    let radius = CornerRadius::same(8);
    painter.rect_filled(preview, radius, color(scheme.color_bg));

    // Six cells: open, wall, open, open, wall, open; the start and goal sit in the outer open cells.
    let pattern = [true, false, true, true, false, true];
    let gap = 3.0;
    let side = ((preview.width() - 12.0 - gap * 5.0) / 6.0).min(preview.height() - 12.0);
    let left = preview.center().x - (side * 6.0 + gap * 5.0) / 2.0;
    for (index, open) in pattern.into_iter().enumerate() {
        let min = egui::pos2(left + index as f32 * (side + gap), preview.center().y - side / 2.0);
        let cell = egui::Rect::from_min_size(min, vec2(side, side));
        let fill = if open { scheme.color_open } else { scheme.color_block };
        painter.rect_filled(cell, CornerRadius::same(3), color(fill));
        let end = match index {
            0 => Some(scheme.color_source),
            5 => Some(scheme.color_destination),
            _ => None,
        };
        if let Some(end) = end {
            painter.circle_filled(cell.center(), side * 0.28, color(end));
        }
    }

    let outline = if chosen {
        Stroke::new(2.0, accent)
    } else if response.hovered() {
        ui.visuals().widgets.hovered.bg_stroke
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke
    };
    painter.rect_stroke(preview, radius, outline, StrokeKind::Outside);
    let text = if chosen {
        ui.visuals().strong_text_color()
    } else {
        ui.visuals().text_color()
    };
    painter.text(
        egui::pos2(preview.center().x, preview.max.y + 3.0),
        egui::Align2::CENTER_TOP,
        name,
        egui::TextStyle::Small.resolve(ui.style()),
        text,
    );
    response.on_hover_text(name)
}
