//! The bottom bar: the main buttons, playback, the status and the recorder on one line of one height; in an upright
//! window a dock instead: the status, the tabs, and a row with the buttons of the moment. In Focus it is the only bar,
//! without the tabs and settings, and with the button that brings the rest back.

use super::playback::Buttons;
use super::*;
use eframe::egui::{Rect, vec2};

/// How wide the main buttons are together at most beside other parts, and at least in an upright window's last row,
/// where they take what the others leave: as the side panel's contents, in points.
const MAINS_WIDTH: f32 = SIDE_WIDTH - 16.0;

/// The least room, in points, the status is left while anything else can give way: beside both the main buttons and
/// playback, and beside one of them or a recording's buttons. What the main buttons leave of [`MAINS_WIDTH`] is added.
const STATUS_LEAST: (f32, f32) = (170.0, 120.0);

/// The room between two parts of the bar, with a hairline in its middle, in points.
const PART_GAP: f32 = 17.0;

/// The gap between the parts of an upright window's last row, and between main buttons, in points.
const DOCK_GAP: f32 = 6.0;

/// The gap between the buttons of a part, in points.
pub(super) const BUTTON_GAP: f32 = 4.0;

/// The shortest and the longest track of the speed slider, in points.
const TRACK: (f32, f32) = (60.0, 100.0);

/// What the bar gives up when the status, which gives way first, is down to its least.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Fold {
    /// The main buttons and playback both show, or only the one of use: playback during a run, else the main buttons.
    both: bool,
    /// A recording's Stop and Abort show their names, not only their symbols.
    names: bool,
    speed: Speed,
}

/// How much of the speed slider shows.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Speed {
    /// At its longest, with its value.
    Long,
    /// Shorter, with its value.
    Short,
    /// At its shortest, without its value.
    Bare,
    Gone,
}

impl Speed {
    /// The least room it takes after the buttons.
    fn least(self) -> f32 {
        match self {
            Self::Long => BUTTON_GAP + TRACK.1 + SPEED_VALUE_WIDTH,
            Self::Short => BUTTON_GAP + TRACK.0 + SPEED_VALUE_WIDTH,
            Self::Bare => BUTTON_GAP + TRACK.0 + SPEED_BARE_MARGIN,
            Self::Gone => 0.0,
        }
    }
}

impl Fold {
    /// Every step, in order. Names go before the parts share a place, so that a button stays where it was when a
    /// recording starts.
    const ALL: [Self; 9] = [
        Self::new(true, true, Speed::Long),
        Self::new(true, true, Speed::Short),
        Self::new(true, false, Speed::Short),
        Self::new(true, false, Speed::Bare),
        Self::new(false, true, Speed::Long),
        Self::new(false, true, Speed::Short),
        Self::new(false, false, Speed::Short),
        Self::new(false, false, Speed::Bare),
        Self::new(false, false, Speed::Gone),
    ];

    const fn new(both: bool, names: bool, speed: Speed) -> Self {
        Self { both, names, speed }
    }
}

/// The parts of the bar that wait for the canvas to say which cell the pointer is on: the status, and the recorder with
/// whether its buttons show their names.
pub(super) struct Later {
    status: Rect,
    recorder: (Rect, bool),
    /// Where the button that leaves Focus goes.
    leave: Option<Rect>,
}

/// Lays a part of the bar out in `rect`, centred from top to bottom.
fn part(ui: &mut egui::Ui, rect: Rect, layout: egui::Layout, add: impl FnOnce(&mut egui::Ui)) {
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect).layout(layout), |ui| {
        ui.spacing_mut().item_spacing.x = BUTTON_GAP;
        add(ui);
    });
}

/// How wide the main buttons are together beside other parts, the same on every tab, so that playback stays put: as the
/// tab that needs most.
fn mains_width(ui: &egui::Ui) -> f32 {
    App::actions_width(ui, DOCK_GAP).min(MAINS_WIDTH)
}

/// The least room between the settings and the recorder in an upright window's last row, with the gaps beside them: for
/// the main buttons and Reset.
fn dock_least(ui: &egui::Ui) -> f32 {
    MAINS_WIDTH + look::icon_button_size(ui).x + 3.0 * DOCK_GAP
}

/// Takes room for a button that leaves Focus from the right end of `row`: what is left, and the button's.
fn leave_at_end(ui: &egui::Ui, row: Rect) -> (Rect, Rect) {
    let button = row.with_min_x(row.right() - look::icon_button_size(ui).x);
    (row.with_max_x(button.left() - DOCK_GAP), button)
}

/// Whether an upright window's tabs share the row of its main buttons.
fn shares_row(ui: &egui::Ui, width: f32) -> bool {
    let icon = look::icon_button_size(ui).x;
    width >= ONE_ROW && width >= bars::tabs_width(ui) + DOCK_GAP + 2.0 * icon + dock_least(ui)
}

impl App {
    /// Keeps the bottom bar's room, before the side panel and the canvas so that it reaches the window's left edge.
    /// Its controls are made after them, so that the Tab key takes the tools, the side panel, the canvas, then the bar.
    pub(super) fn reserve_bottom_bar(&self, ui: &mut egui::Ui) -> Rect {
        let mut frame = egui::Frame::side_top_panel(ui.style());
        (frame.inner_margin.top, frame.inner_margin.bottom) = (0, 0);
        frame.fill = super::canvas::color(self.style.scheme.color_bg);
        let height = if self.style.layout == Layout::Portrait {
            let width = ui.available_width() - frame.total_margin().sum().x;
            let rows = if self.style.focus || shares_row(ui, width) { 1.0 } else { 2.0 };
            STATUS_ROW + rows * (look::segmented_height(ui) + ROW_GAP)
        } else {
            bars::bar_height(ui)
        };
        let mut bar = Rect::NOTHING;
        egui::Panel::bottom("bottom")
            .resizable(false)
            .frame(frame)
            .exact_size(height)
            .show(ui, |ui| bar = ui.max_rect());
        bar
    }

    /// Fills the bottom bar but for what [`Self::finish_bottom_bar`] adds.
    pub(super) fn bottom_bar(&mut self, ui: &mut egui::Ui, bar: Rect) -> Later {
        if self.style.layout == Layout::Portrait {
            return self.dock(ui, bar);
        }
        let (bar, leave) = if self.style.focus {
            let (bar, leave) = leave_at_end(ui, bar);
            (bar, Some(leave))
        } else {
            (bar, None)
        };
        let line = self.line(ui, bar);
        if let Some(rect) = line.mains {
            self.mains(ui, rect);
        }
        part(ui, line.playback, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            self.playback(ui, line.buttons);
        });
        let hairline = ui.visuals().widgets.noninteractive.bg_stroke;
        for x in line.hairlines {
            ui.painter().vline(x, bar.shrink2(vec2(0.0, 10.0)).y_range(), hairline);
        }
        Later {
            status: line.status,
            recorder: (line.recorder, line.names),
            leave,
        }
    }

    /// The status, once the canvas has said which cell the pointer is on, then the recorder after it.
    pub(super) fn finish_bottom_bar(&mut self, ui: &mut egui::Ui, later: &Later, cell: Option<(usize, usize)>) {
        let stats = self.session.as_mut().and_then(Session::maze_stats);
        let difficulty = self.session.as_mut().and_then(Session::maze_difficulty);
        ui.scope_builder(egui::UiBuilder::new().max_rect(later.status), |ui| {
            self.status_row(ui, cell, stats, difficulty);
        });
        // From the right, so that the record button stays put as the others come and go.
        let (rect, names) = later.recorder;
        part(ui, rect, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            self.recorder_controls(ui, names);
        });
        if let Some(rect) = later.leave {
            part(ui, rect, egui::Layout::left_to_right(egui::Align::Center), |ui| self.focus_button(ui));
        }
    }

    /// The main buttons, over the whole of `rect`.
    fn mains(&mut self, ui: &mut egui::Ui, rect: Rect) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.spacing_mut().item_spacing.x = DOCK_GAP;
            self.tab_actions(ui, rect.height());
        });
    }

    /// How wide playback's buttons are, without the speed.
    fn playback_width(&self, ui: &egui::Ui) -> f32 {
        let count = if self.race.is_some() { 2 } else { 4 };
        count as f32 * (look::icon_button_size(ui).x + BUTTON_GAP) - BUTTON_GAP
    }

    /// The least room between the settings and the recorder in an upright window's last row, with the gaps beside them,
    /// for the main buttons and all of playback; as wide whatever goes on.
    fn dock_both(ui: &egui::Ui) -> f32 {
        let buttons = 4.0 * (look::icon_button_size(ui).x + BUTTON_GAP) - BUTTON_GAP;
        mains_width(ui) + buttons + Speed::Bare.least() + 3.0 * DOCK_GAP
    }

    /// An upright window's bar: the status, the tabs, then a row with the settings at one end, the recorder at the other,
    /// and between them the main buttons and playback, or without room for both what the moment needs: the main buttons,
    /// a run's playback, or Pause beside a recording's buttons. Every row keeps its height, so the canvas never moves.
    fn dock(&mut self, ui: &mut egui::Ui, bar: Rect) -> Later {
        let height = look::segmented_height(ui);
        let status = bar.with_max_y(bar.top() + STATUS_ROW);
        let first = Rect::from_min_size(status.left_bottom(), vec2(bar.width(), height));
        let icon = look::icon_button_size(ui).x;
        let (rest, leave) = if self.style.focus {
            let (row, leave) = leave_at_end(ui, first);
            // The main buttons begin at the very left, as there are no settings before them.
            (row.with_min_x(row.left() - DOCK_GAP), Some(leave))
        } else {
            (self.tabs_and_settings(ui, first), None)
        };

        // A recording needs the room for Stop, Abort and the time.
        let busy = self.recorder.is_busy();
        let both = rest.width() - icon >= Self::dock_both(ui);
        let beside = if both { mains_width(ui) + DOCK_GAP } else { 0.0 };
        let names = rest.width() - 2.0 * DOCK_GAP - beside - icon >= self.recorder_width(ui, true);
        let recorder = rest.with_min_x(rest.right() - self.recorder_width(ui, names));
        let middle = Rect::from_x_y_ranges(rest.left() + DOCK_GAP..=recorder.left() - DOCK_GAP, rest.y_range());
        // The main buttons stay beside playback, but for a recording that leaves them no room.
        if both && middle.width() >= beside + icon {
            let (mains, playback) = middle.split_left_right_at_x(middle.left() + beside);
            self.mains(ui, mains.with_max_x(mains.right() - DOCK_GAP));
            let most = self.playback_width(ui) + Speed::Long.least();
            let playback = playback.with_max_x(playback.right().min(playback.left() + most));
            let buttons = if busy { Buttons::Pause } else { Buttons::All };
            part(ui, playback, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                self.playback(ui, buttons);
            });
            return Later {
                status,
                recorder: (recorder, names),
                leave,
            };
        }
        let buttons = match (busy, self.run_going()) {
            (true, _) => Buttons::Pause,
            (_, true) => Buttons::All,
            _ => Buttons::Reset,
        };
        let playback = if buttons == Buttons::Reset {
            // Reset stays beside the main buttons, for the traces of the last run.
            let (mains, reset) = middle.split_left_right_at_x(middle.right() - icon);
            let mains = mains.with_max_x(mains.right() - DOCK_GAP);
            self.mains(ui, mains);
            reset
        } else {
            middle
        };
        part(ui, playback, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            self.playback(ui, buttons);
        });
        Later {
            status,
            recorder: (recorder, names),
            leave,
        }
    }

    /// An upright window's tabs in the row `first`, then its settings button in the same row or the next: what is left
    /// of that row.
    fn tabs_and_settings(&mut self, ui: &mut egui::Ui, first: Rect) -> Rect {
        let (tabs, row) = if shares_row(ui, first.width()) {
            let (tabs, row) = first.split_left_right_at_x(first.left() + bars::tabs_width(ui));
            (tabs, row.with_min_x(row.left() + DOCK_GAP))
        } else {
            (first, first.translate(vec2(0.0, first.height() + ROW_GAP)))
        };
        part(ui, tabs, egui::Layout::left_to_right(egui::Align::Center), |ui| self.tab_row(ui));

        let icon = look::icon_button_size(ui).x;
        let named = bars::button_width(ui, text::settings());
        // The name gives way to playback beside the main buttons.
        let both = row.width() - 2.0 * icon >= Self::dock_both(ui);
        let least = if both { Self::dock_both(ui) } else { dock_least(ui) };
        let shows_name = row.width() >= named + icon + least;
        let width = if shows_name { named } else { icon };
        let (settings, rest) = row.split_left_right_at_x(row.left() + width);
        part(ui, settings, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            self.settings_toggle(ui, shows_name);
        });
        rest
    }

    /// Folds the bar as far as it must be and places its parts.
    fn line(&self, ui: &egui::Ui, bar: Rect) -> Line {
        let icon = look::icon_button_size(ui).x;
        let playback = self.playback_width(ui);
        let mains_width = mains_width(ui);
        let running = self.run_going();
        // Of the two, the one of use, and how wide playback is.
        let shows = |fold: Fold| {
            let mains = fold.both || !running;
            // Reset stays beside the main buttons, for the traces of the last run.
            let playback = if fold.both || running { playback + fold.speed.least() } else { icon };
            (mains, playback)
        };
        let needs = |fold: Fold| {
            let (mains, playback) = shows(fold);
            let mains = if mains { mains_width + PART_GAP } else { 0.0 };
            mains + playback + 2.0 * PART_GAP + self.recorder_width(ui, fold.names)
        };
        // A recording takes room for its own buttons from the status before any other button moves.
        let roomy = !self.recorder.is_recording();
        let saved = MAINS_WIDTH - mains_width;
        let least = |fold: Fold| {
            let least = if fold.both && roomy { STATUS_LEAST.0 } else { STATUS_LEAST.1 };
            least + if shows(fold).0 { saved } else { 0.0 }
        };
        let last = Fold::ALL[Fold::ALL.len() - 1];
        let fold = Fold::ALL
            .into_iter()
            .find(|fold| needs(*fold) + least(*fold) <= bar.width())
            .unwrap_or(last);

        let (mains, playback) = shows(fold);
        let spare = (bar.width() - needs(fold) - least(fold)).max(0.0);
        let track = if fold.speed == Speed::Short { spare.min(TRACK.1 - TRACK.0) } else { 0.0 };
        let (playback, buttons) = if mains && !fold.both {
            (playback, Buttons::Reset)
        } else {
            (playback + track, Buttons::All)
        };
        let mut hairlines = vec![];
        let mut x = bar.left();
        let mut place = |width: f32, height: f32, hairlines: &mut Vec<f32>| {
            let size = vec2(width, height);
            let rect = Rect::from_min_size(egui::pos2(x, bar.center().y - height / 2.0), size);
            x += width + PART_GAP;
            hairlines.push(x - PART_GAP / 2.0);
            rect
        };
        let mains = mains.then(|| place(mains_width, look::segmented_height(ui), &mut hairlines));
        let playback = place(playback, bar.height(), &mut hairlines);
        let recorder = bar.with_min_x(bar.right() - self.recorder_width(ui, fold.names));
        hairlines.push(recorder.left() - PART_GAP / 2.0);
        // The status may be left less than its least, never less than nothing.
        let right = (recorder.left() - PART_GAP).max(x);
        Line {
            mains,
            playback,
            buttons,
            status: Rect::from_x_y_ranges(x..=right, bar.shrink2(vec2(0.0, 1.0)).y_range()),
            recorder,
            names: fold.names,
            hairlines,
        }
    }
}

/// Where the parts of the bar go.
struct Line {
    mains: Option<Rect>,
    playback: Rect,
    buttons: Buttons,
    status: Rect,
    recorder: Rect,
    /// Whether a recording's buttons show their names.
    names: bool,
    hairlines: Vec<f32>,
}
