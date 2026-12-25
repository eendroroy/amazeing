//! **Keep changing**, as Play and Snake offer it: the checkbox, the rate, and why a maze cannot change.

use super::fields::Field;
use super::reasons::DisabledReason;
use super::text::{self, Digits};
use crate::maze::living::LivingRefusal;
use eframe::egui;

/// Changes a second the slider offers, and the usual rate.
const RATES: std::ops::RangeInclusive<f64> = 1.0..=30.0;
pub(super) const USUAL_RATE: f64 = 5.0;

/// What the user set.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Asked {
    pub(super) on: Option<bool>,
    pub(super) rate: Option<f64>,
}

/// A rate the slider offers.
pub(super) fn within(rate: f64) -> f64 {
    rate.clamp(*RATES.start(), *RATES.end())
}

/// How long a window may wait before it draws the next change.
pub(super) fn wait(rate: f64) -> std::time::Duration {
    std::time::Duration::from_secs_f64((1.0 / rate).min(0.25))
}

/// Why a maze cannot keep changing, in words.
fn refusal_text(refusal: LivingRefusal) -> &'static str {
    match refusal {
        LivingRefusal::NotRooms => text::play_changing_needs_rooms(),
        LivingRefusal::Loops => text::play_changing_needs_no_loops(),
        LivingRefusal::Apart => text::play_changing_needs_one_piece(),
    }
}

/// The checkbox, greyed with the reason on a maze that cannot change, and the rate.
pub(super) fn controls(ui: &mut egui::Ui, mut on: bool, mut rate: f64, refusal: Option<LivingRefusal>) -> Asked {
    let mut asked = Asked::default();
    let reason = refusal.map(refusal_text);
    on &= reason.is_none();
    if ui
        .add_enabled(reason.is_none(), egui::Checkbox::new(&mut on, text::play_changing()))
        .on_hover_text(text::play_changing_hint())
        .on_disabled_reason(reason.unwrap_or_default())
        .changed()
    {
        asked.on = Some(on);
    }
    let slider = egui::Slider::new(&mut rate, RATES).digits().step_by(1.0).fixed_decimals(0);
    let row = Field::new(text::play_changing_rate()).enabled(on);
    if row.slider(ui, slider).changed() {
        asked.rate = Some(rate);
    }
    asked
}
