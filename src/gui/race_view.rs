//! Drawing a race: its lanes side by side, or one overlay.

use super::text;
use super::*;

impl App {
    /// Builds or drops the overlay to match the choice on Solve.
    pub(super) fn sync_overlay(&mut self) {
        let (Some(race), Some(session)) = (&mut self.race, &self.session) else {
            return;
        };
        race.set_overlay(self.forms.overlay, session.selection(), &self.style.scheme);
    }

    /// A strip naming what is shown below it, so the name never covers the maze.
    pub(super) fn lane_title(&self, ui: &mut egui::Ui, width: f32, title: &str) {
        let background = canvas::color(self.style.scheme.color_bg);
        ui.spacing_mut().item_spacing.y = 0.0;
        let strip = ui.allocate_space(egui::vec2(width, LANE_TITLE_HEIGHT)).1;
        ui.painter().rect_filled(strip, 0.0, background);
        ui.painter().text(
            strip.left_center() + egui::vec2(6.0, 0.0),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(16.0),
            canvas::contrast(background),
        );
    }

    /// A race lane's own light, around its solver's newest cell, as the session's view gives it.
    pub(super) fn lane_view(&self, lane: &race::Lane, view: &canvas::View) -> canvas::View {
        let effects = self.effects_shown().for_race();
        let light = lane.fade.fading().map(|cell| Light {
            cell,
            time: self.run_time,
            motion: self.motion_time,
            accent: look::accent(&self.style.scheme),
            trail: None,
            background: canvas::color(self.style.scheme.color_bg),
            finale: None,
            fade: lane.fade.level,
            breath: self.breath(),
        });
        canvas::View {
            effects: effects.options(self.style.effect_strength),
            light,
            covered: 0.0,
            ..view.clone()
        }
    }

    /// The lanes of a race in a grid whose shape shows each lane's maze largest, so they stack on a
    /// tall canvas and sit side by side on a wide one; or the overlay of two of them.
    pub(super) fn show_race(&mut self, ui: &mut egui::Ui, view: &canvas::View) -> canvas::Pointed {
        self.sync_overlay();
        let mut pointed = canvas::Pointed::default();
        let Some(mut race) = self.race.take() else { return pointed };
        if let Some(overlay) = &mut race.overlay {
            let title =
                text::race_overlay(&race.lanes[0].contender.title(), &race.lanes[overlay.with].contender.title());
            let width = ui.available_width();
            self.lane_title(ui, width, &title);
            pointed = overlay.canvas.show(ui, view);
            self.race = Some(race);
            return pointed;
        }
        let area = ui.available_rect_before_wrap();
        let area = area.with_max_y((area.bottom() - view.covered).max(area.top() + 1.0));
        let world = race.lanes.first().map_or(egui::Vec2::splat(1.0), |lane| lane.canvas.extent());
        let columns = lane_columns(race.lanes.len(), area.size(), world);
        let rows = race.lanes.len().div_ceil(columns);
        let size = egui::vec2(area.width() / columns as f32, area.height() / rows as f32);
        for (index, lane) in race.lanes.iter_mut().enumerate() {
            let corner = area.min + egui::vec2((index % columns) as f32, (index / columns) as f32) * size;
            let cell = egui::Rect::from_min_size(corner, size).shrink(2.0);
            let builder = egui::UiBuilder::new().max_rect(cell).id_salt(("lane", index));
            ui.scope_builder(builder, |ui| {
                self.lane_title(ui, cell.width(), &lane.contender.title());
                // The lanes share one maze, so a cell picked in any of them counts.
                let view = self.lane_view(lane, view);
                let here = lane.canvas.show(ui, &view);
                pointed.clicked = pointed.clicked.or(here.clicked);
                pointed.hovered = pointed.hovered.or(here.hovered);
            });
        }
        self.race = Some(race);
        pointed
    }
}
