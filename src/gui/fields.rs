//! The rows of a settings page: each setting's name at the left and its control in one column at the right, and groups
//! that fold under a heading that says what has changed.

use super::{look, text};
use eframe::egui::{self, Response, vec2};

/// The names' column: this share of the page's width, and at most this many points.
const NAMES: (f32, f32) = (0.42, 130.0);

/// The narrowest a drop-down beside its name gets, in points, however long its value.
pub(super) const LIST: f32 = 84.0;

/// How wide a number's box is at least, in points.
const NUMBER: f32 = 44.0;

/// The room below an open group's settings, in points.
const BELOW: f32 = 4.0;

/// The longest a slider's value gets, and the shortest its track, in points.
const VALUE: &str = "100%";
const TRACK: f32 = 40.0;

/// A setting: its name, what it does, and whether it can be changed now.
#[derive(Clone, Copy)]
pub(super) struct Field<'a> {
    name: &'a str,
    hint: &'a str,
    enabled: bool,
}

impl<'a> Field<'a> {
    pub(super) fn new(name: &'a str) -> Self {
        Self { name, hint: "", enabled: true }
    }

    /// The tooltip of the name and the control.
    pub(super) fn hint(self, hint: &'a str) -> Self {
        Self { hint, ..self }
    }

    pub(super) fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    /// The name, then whatever `add` puts in the rest of the row; it gets the name's id. Where that is less than `wants`
    /// points, the column gives way as far as the name lets it, and where it is still less than `least`, the name goes
    /// above.
    pub(super) fn row<R>(
        self,
        ui: &mut egui::Ui,
        wants: f32,
        least: f32,
        add: impl FnOnce(&mut egui::Ui, egui::Id) -> R,
    ) -> R {
        let (width, gap) = (ui.available_width(), ui.spacing().item_spacing.x);
        let named = look::text_width(ui, self.name) + gap;
        let from = (width * NAMES.0).min(NAMES.1).min(width - wants).max(named);
        let name = |ui: &mut egui::Ui| {
            let name = ui.label(self.name);
            if self.hint.is_empty() { name } else { name.on_hover_text(self.hint) }.id
        };
        let control = |ui: &mut egui::Ui, id| ui.add_enabled_ui(self.enabled, |ui| add(ui, id)).inner;
        if width - from < least {
            let id = name(ui);
            return ui.horizontal(|ui| control(ui, id)).inner;
        }
        ui.horizontal(|ui| {
            let left = ui.cursor().left();
            let id = name(ui);
            ui.add_space((left + from - ui.cursor().left()).max(0.0));
            control(ui, id)
        })
        .inner
    }

    /// One control, which `add` makes as wide as the room it finds.
    fn control(
        self,
        ui: &mut egui::Ui,
        wants: f32,
        least: f32,
        add: impl FnOnce(&mut egui::Ui) -> Response,
    ) -> Response {
        let control = self.row(ui, wants, least, |ui, name| add(ui).labelled_by(name));
        if self.hint.is_empty() {
            control
        } else {
            control.on_hover_text(self.hint)
        }
    }

    /// A drop-down that shows `value`, cut short where it must be, and lists `items`.
    pub(super) fn list(
        self,
        ui: &mut egui::Ui,
        id: impl std::hash::Hash + std::fmt::Debug,
        value: &str,
        items: impl FnOnce(&mut egui::Ui),
    ) -> Response {
        let wants = list_width(ui, value);
        self.control(ui, wants, wants.min(LIST), |ui| list(ui, id, value, ui.available_width(), items))
    }

    /// A drop-down of `values`, each shown by `title`. Also returns whether the choice changed.
    pub(super) fn pick<T: Clone + PartialEq>(
        self,
        ui: &mut egui::Ui,
        id: impl std::hash::Hash + std::fmt::Debug,
        value: &mut T,
        values: &[T],
        title: impl Fn(&T) -> String,
    ) -> (Response, bool) {
        let before = value.clone();
        let shown = title(value);
        let response = self.list(ui, id, &shown, |ui| {
            for option in values {
                ui.selectable_value(value, option.clone(), title(option));
            }
        });
        let changed = *value != before;
        (response, changed)
    }

    /// A number in a box across the column.
    pub(super) fn number(self, ui: &mut egui::Ui, number: egui::DragValue<'_>) -> Response {
        self.control(ui, NUMBER, NUMBER, |ui| {
            let size = vec2(ui.available_width(), look::control_height(ui));
            ui.add_sized(size, number)
        })
    }

    /// A slider with its value at the right, all values of a page as wide.
    pub(super) fn slider(self, ui: &mut egui::Ui, slider: egui::Slider<'_>) -> Response {
        let value = look::value_width(ui, &text::number(VALUE));
        let beside = value + ui.spacing().item_spacing.x;
        self.control(ui, TRACK + beside, TRACK + beside, |ui| {
            ui.spacing_mut().interact_size.x = value;
            ui.spacing_mut().slider_width = (ui.available_width() - beside).max(TRACK);
            ui.add(slider)
        })
    }
}

/// How wide a drop-down is that shows `value` whole.
pub(super) fn list_width(ui: &egui::Ui, value: &str) -> f32 {
    let spacing = ui.spacing();
    look::text_width(ui, value) + 2.0 * spacing.button_padding.x + spacing.icon_spacing + spacing.icon_width
}

/// A drop-down `width` points wide without a name beside it. Its value is cut short where it must be, and the whole
/// of it is then its tooltip.
pub(super) fn list(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    value: &str,
    width: f32,
    items: impl FnOnce(&mut egui::Ui),
) -> Response {
    let cut = list_width(ui, value) > width + 0.5;
    let list = egui::ComboBox::from_id_salt(id)
        .width(width)
        .height(super::pickers::LIST_HEIGHT)
        .truncate()
        .selected_text(value)
        .show_ui(ui, items)
        .response;
    if cut { list.on_hover_text(value) } else { list }
}

/// A group of settings under a heading that opens and closes it. What is not as usual in it, in `changed`, stands after
/// the title and opens the group until the user opens or closes it, or changes something in it: `settings` returns what
/// is changed after it. Below the settings is then a **Defaults** link; returns whether it was clicked.
pub(super) fn group(
    ui: &mut egui::Ui,
    id: &str,
    title: &str,
    changed: &str,
    settings: impl FnOnce(&mut egui::Ui) -> String,
) -> bool {
    let id = ui.make_persistent_id(id);
    let chosen = ui.data(|data| data.get_temp::<bool>(id));
    let mut open = chosen.unwrap_or(!changed.is_empty());
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, open);
    if heading(ui, title, changed, open, state.openness(ui.ctx())).clicked() {
        open = !open;
        ui.data_mut(|data| data.insert_temp(id, open));
    }
    state.set_open(open);
    let body = state.show_body_unindented(ui, |ui| {
        let edited = settings(ui) != changed;
        let reset = !changed.is_empty() && defaults(ui);
        ui.add_space(BELOW);
        (edited, reset)
    });
    let (edited, reset) = body.map_or((false, false), |body| body.inner);
    if edited || reset {
        // It stays open under the pointer, though nothing in it may be changed any more.
        ui.data_mut(|data| data.insert_temp(id, true));
    }
    reset
}

/// A group's heading across the page, under a hairline: an arrow, the title, then what is not as usual, cut short where
/// it must be.
fn heading(ui: &mut egui::Ui, title: &str, changed: &str, open: bool, openness: f32) -> Response {
    let size = vec2(ui.available_width(), look::control_height(ui));
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let visuals = ui.visuals();
    let (strong, plain) = (visuals.strong_text_color(), visuals.text_color());
    let hairline = visuals.widgets.noninteractive.bg_stroke;
    ui.painter().hline(rect.x_range(), rect.top(), hairline);

    let icon = ui.spacing().icon_width;
    let mut arrow = response.clone();
    arrow.rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + icon / 2.0, rect.center().y),
        egui::Vec2::splat(ui.spacing().icon_width_inner + 2.0),
    );
    egui::collapsing_header::paint_default_icon(ui, openness, &arrow);

    let mut left = rect.left() + icon + ui.spacing().icon_spacing;
    let mut put = |text: egui::RichText, colour: egui::Color32| {
        let room = (rect.right() - left).max(0.0);
        let text = egui::WidgetText::from(text);
        let galley = text.into_galley(ui, Some(egui::TextWrapMode::Truncate), room, egui::TextStyle::Button);
        let at = egui::pos2(left, rect.center().y - galley.size().y / 2.0);
        left += galley.size().x;
        let cut = galley.elided;
        ui.painter().galley(at, galley, colour);
        cut
    };
    let mut cut = put(look::title(title), strong);
    let says = format!(" · {changed}");
    cut |= !changed.is_empty() && put(look::title(&says), plain);

    let whole = if changed.is_empty() {
        title.to_owned()
    } else {
        format!("{title}{says}")
    };
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &whole));
    ui.ctx().accesskit_node_builder(response.id, |node| node.set_expanded(open));
    if cut { response.on_hover_text(whole) } else { response }
}

/// The link at the right that puts a group's settings back. Returns whether it was clicked.
fn defaults(ui: &mut egui::Ui) -> bool {
    let height = look::control_height(ui);
    let row = vec2(ui.available_width(), height);
    ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let name = egui::WidgetText::from(egui::RichText::new(text::defaults()).small());
        let wide = name
            .clone()
            .into_galley(ui, None, f32::INFINITY, egui::TextStyle::Small)
            .size()
            .x;
        // Small type, but room enough around it to hit.
        ui.add_sized([wide.max(height), height], egui::Link::new(name))
            .on_hover_text(text::defaults_hint())
            .clicked()
    })
    .inner
}
