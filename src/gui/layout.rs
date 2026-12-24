//! How the window is laid out by its size: side panel, phone rows, race lanes, and the speed slider.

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

/// How much taller an upright phone's bottom bar is than its rows, and the gap between them, in points.
pub(super) const BAR_MARGIN: f32 = 8.0;
pub(super) const ROW_GAP: f32 = 4.0;

/// Below this width, in points, the side panel becomes a sheet along the bottom, as on a phone.
pub(super) const NARROW: f32 = 700.0;

/// How tall an upright phone's status row is, in points.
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

/// The animation speed. The track takes the rest of the row, beside its value while there is room for both; none shows
/// where there is no room for a track. True when the user moved it.
pub(super) fn speed_slider(ui: &mut egui::Ui, speed: &mut f32) -> bool {
    let room = ui.available_width();
    let valued = room >= SPEED_VALUE_WIDTH + 60.0;
    let track = room - if valued { SPEED_VALUE_WIDTH } else { SPEED_BARE_MARGIN };
    if track < 24.0 {
        return false;
    }
    ui.spacing_mut().slider_width = track;
    let (range, name) = (1.0..=20_000.0, text::speed_hint());
    let slider = egui::Slider::new(speed, range.clone())
        .logarithmic(true)
        .integer()
        .show_value(false);
    let slider = ui.add(slider).on_hover_text(name);
    if !valued {
        return slider.changed();
    }
    let pace = f64::from(*speed) * 0.01;
    let value = egui::DragValue::new(speed).range(range).max_decimals(0).speed(pace).digits();
    let value = ui.add(value).on_hover_text(name);
    slider.changed() || value.changed()
}

/// About how wide the speed slider's value is, beside its track where it has no name.
pub(super) const SPEED_VALUE_WIDTH: f32 = 64.0;

/// The room kept beside the speed slider's track where its value does not show, in points.
pub(super) const SPEED_BARE_MARGIN: f32 = 8.0;

/// How long a phone's status row shows a new hint, in seconds.
pub(super) const HINT_SECONDS: f64 = 4.0;
