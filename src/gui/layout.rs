//! How the window is laid out by its size: side panel, phone rows, race lanes, and the hint and speed rows.

use super::*;

/// Height of the strip naming the solver above each race lane.
pub(super) const LANE_TITLE_HEIGHT: f32 = 24.0;

/// How many columns of race lanes show each lane's maze largest in `area`, given the maze's size
/// `world`. Each lane loses a title strip and a margin. The usual grid (two to a row, three above four
/// lanes) is kept unless another is clearly better, so the lanes do not jump about on small changes.
pub(super) fn lane_columns(lanes: usize, area: egui::Vec2, world: egui::Vec2) -> usize {
    let lanes = lanes.max(1);
    let usual = if lanes > 4 { 3 } else { 2 }.min(lanes);
    let scale = |columns: usize| {
        let rows = lanes.div_ceil(columns);
        let cell = egui::vec2(area.x / columns as f32 - 4.0, area.y / rows as f32 - 4.0 - LANE_TITLE_HEIGHT);
        (cell.x / world.x.max(1e-3)).min(cell.y / world.y.max(1e-3)).max(0.0)
    };
    let best = (1..=lanes).max_by(|a, b| scale(*a).total_cmp(&scale(*b))).unwrap_or(usual);
    if scale(usual) >= scale(best) * LANE_GRID_STICKINESS {
        usual
    } else {
        best
    }
}

/// How close to the best grid the usual one must come to be kept.
pub(super) const LANE_GRID_STICKINESS: f32 = 0.9;

/// Starting width of the side panel; it can be dragged wider.
pub(super) const SIDE_WIDTH: f32 = 220.0;

/// How much taller the bottom bar is than its controls, in points.
pub(super) const BAR_MARGIN: f32 = 8.0;

/// Below this width, in points, the side panel becomes a sheet along the bottom, as on a phone.
pub(super) const NARROW: f32 = 700.0;

/// How tall the status row is, in points: there is nothing in it to tap.
pub(super) const STATUS_ROW: f32 = 24.0;

/// The smallest cell the start grid has on a touch screen, in points, so a finger can pick one.
pub(super) const TOUCH_CELL: f32 = 12.0;

/// Below this height, a window as wide as [`LANDSCAPE_WIDTHS`] is laid out as a phone on its side.
pub(super) const SHORT: f32 = 500.0;

/// The narrowest and the widest window laid out as a phone on its side.
pub(super) const LANDSCAPE_WIDTHS: std::ops::Range<f32> = 560.0..1000.0;

/// How the window is laid out, from its size.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Layout {
    /// Side panels beside the maze.
    #[default]
    Desktop,
    /// A phone held upright: the maze across the width, the settings in a sheet along the bottom.
    Portrait,
    /// A phone on its side: one row along the top, the settings in a drawer at the side.
    Landscape,
}

impl Layout {
    pub(super) fn of(size: egui::Vec2) -> Self {
        if size.y < SHORT.min(size.x) && LANDSCAPE_WIDTHS.contains(&size.x) {
            Self::Landscape
        } else if size.x < NARROW {
            Self::Portrait
        } else {
            Self::Desktop
        }
    }

    /// Whether this is a phone's layout, with bigger buttons and folded menus.
    pub(super) fn compact(self) -> bool {
        self != Self::Desktop
    }
}

/// The hint at the end of the playback row: quiet, cut short when the row is, and whole on hover.
/// Too little room left on the row would leave only a few letters, so it goes on a line of its own.
pub(super) fn hint_ui(ui: &mut egui::Ui, hint: Option<&str>) {
    let Some(hint) = hint else { return };
    if ui.available_size_before_wrap().x < HINT_LEAST_WIDTH {
        ui.end_row();
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.add(egui::Label::new(egui::RichText::new(hint).weak()).truncate())
            .on_hover_text(hint);
    });
}

/// The least room, in points, the hint takes at the end of the playback row before it moves to a line
/// of its own.
pub(super) const HINT_LEAST_WIDTH: f32 = 160.0;

/// About how much wider the speed slider is than its track, with its value and name.
pub(super) const SPEED_LABELS_WIDTH: f32 = 210.0;

/// The animation speed. In a wrapping row it starts a new line when the rest of this one is too
/// short, since a row only wraps a widget that does not fit as a whole.
/// True when the user moved it.
pub(super) fn speed_slider(ui: &mut egui::Ui, speed: &mut f32, compact: bool, named: bool) -> bool {
    let needed = ui.spacing().slider_width + if named { SPEED_LABELS_WIDTH } else { SPEED_VALUE_WIDTH };
    if ui.layout().main_wrap && ui.available_size_before_wrap().x < needed {
        ui.end_row();
    }
    let slider = egui::Slider::new(speed, 1.0..=20_000.0).digits().logarithmic(true).integer();
    if compact {
        // The track takes what the buttons leave, beside its value while there is room for both.
        let room = ui.available_width();
        let valued = room >= SPEED_VALUE_WIDTH + 60.0;
        let track = if valued { room - SPEED_VALUE_WIDTH } else { room - 8.0 };
        ui.spacing_mut().slider_width = track.max(24.0);
        ui.add(slider.show_value(valued)).on_hover_text(text::speed_hint()).changed()
    } else if named {
        ui.add(slider.text(text::speed())).changed()
    } else {
        ui.add(slider).on_hover_text(text::speed_hint()).changed()
    }
}

/// About how wide the speed slider's value is, beside its track where it has no name.
pub(super) const SPEED_VALUE_WIDTH: f32 = 64.0;

/// How long a phone's status row shows a new hint, in seconds.
pub(super) const HINT_SECONDS: f64 = 4.0;
