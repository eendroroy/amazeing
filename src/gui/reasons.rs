//! Why a control is off, for a finger as well as a mouse. A mouse hovers and sees the tooltip; a finger has no
//! hover, so pressing an off control keeps its reason, and a phone's status row shows it for a while.

use eframe::egui;

/// Where the last pressed off control's reason is kept, with the time it was pressed.
fn kept() -> egui::Id {
    egui::Id::unique("disabled reason")
}

pub(super) trait DisabledReason {
    /// The tooltip of an off control, and the reason a press on it gives.
    fn on_disabled_reason(self, text: impl Into<egui::WidgetText>) -> Self;
}

impl DisabledReason for egui::Response {
    fn on_disabled_reason(self, text: impl Into<egui::WidgetText>) -> Self {
        let text = text.into();
        if !self.enabled() && self.contains_pointer() && self.ctx.input(|i| i.pointer.any_pressed()) {
            let now = self.ctx.input(|i| i.time);
            let reason = text.text().to_owned();
            self.ctx.data_mut(|data| data.insert_temp(kept(), (reason, now)));
        }
        self.on_disabled_hover_text(text)
    }
}

/// Where what the app said last is kept, with the time it said it.
fn spoken() -> egui::Id {
    egui::Id::unique("said")
}

/// Has the status show `text` for a while: why a key did nothing, or a tip.
pub(super) fn say(ctx: &egui::Context, text: &str) {
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|data| data.insert_temp(spoken(), (text.to_owned(), now)));
}

/// Takes back what the app said last, once it is done.
pub(super) fn hush(ctx: &egui::Context) {
    ctx.data_mut(|data| data.remove::<(String, f64)>(spoken()));
}

/// What the app said last, while it is younger than `seconds`.
pub(super) fn said(ctx: &egui::Context, seconds: f64) -> Option<String> {
    young(ctx, spoken(), seconds)
}

/// The reason of the off control pressed last, while it is younger than `seconds`.
pub(super) fn pressed(ctx: &egui::Context, seconds: f64) -> Option<String> {
    young(ctx, kept(), seconds)
}

fn young(ctx: &egui::Context, id: egui::Id, seconds: f64) -> Option<String> {
    let (reason, since) = ctx.data(|data| data.get_temp::<(String, f64)>(id))?;
    let left = seconds - (ctx.input(|i| i.time) - since);
    (left > 0.0).then(|| {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        reason
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frames of an off button and an on one, side by side; returns their places.
    fn frame(ctx: &egui::Context, time: f64, events: Vec<egui::Event>) -> (egui::Rect, egui::Rect) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut rects = (egui::Rect::NOTHING, egui::Rect::NOTHING);
        ctx.run_ui(input, |ui| {
            ui.horizontal(|ui| {
                rects.0 = ui
                    .add_enabled(false, egui::Button::new("Off"))
                    .on_disabled_reason("Why not")
                    .rect;
                rects.1 = ui
                    .add_enabled(true, egui::Button::new("On"))
                    .on_disabled_reason("Never shown")
                    .rect;
            });
        })
        .textures_delta
        .clear();
        rects
    }

    fn press(at: egui::Pos2) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    #[test]
    fn pressing_an_off_control_keeps_its_reason_for_a_while() {
        let ctx = egui::Context::default();
        let (off, on) = frame(&ctx, 0.0, vec![]);
        frame(&ctx, 0.1, press(on.center()));
        assert_eq!(pressed(&ctx, 4.0), None, "an on control gives no reason");
        frame(&ctx, 0.2, press(off.center()));
        assert_eq!(pressed(&ctx, 4.0).as_deref(), Some("Why not"));
        frame(&ctx, 5.0, vec![]);
        assert_eq!(pressed(&ctx, 4.0), None, "gone after a while");
    }
}
