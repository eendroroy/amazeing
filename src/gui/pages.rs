//! The settings panel: one at a time, showing the open tab's settings, the view's or the video's. It is docked beside
//! the canvas, or lies over the canvas in a window too low or too narrow for that.

use super::reasons::DisabledReason;
use super::*;

/// How much of the canvas's height an upright phone's settings cover while open.
const SHEET_SHARE: f32 = 0.6;

/// How wide the settings over the canvas of a low window are, in points, and the most of its width they take.
const SLIDE_WIDTH: f32 = 280.0;
const SLIDE_SHARE: f32 = 0.7;

/// For how many frames nothing lies over the canvas once a picture of it is asked for: the picture is taken at the
/// end of the next one.
pub(super) const PICTURE_FRAMES: u8 = 3;

/// What the settings panel shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Page {
    /// The open tab's settings.
    #[default]
    Tab,
    View,
    /// The video's, while the recorder is on.
    Video,
}

impl App {
    /// The page that shows, if the panel is open.
    pub(super) fn page_shown(&self) -> Option<Page> {
        let open = if self.style.layout.compact() {
            !self.style.folded
        } else {
            self.style.panel_open
        };
        open.then_some(self.style.page)
    }

    /// Whether the view settings show, in the panel or in one of their own.
    pub(super) fn view_shown(&self) -> bool {
        if self.style.two_panels {
            self.style.view_open
        } else {
            self.page_shown() == Some(Page::View)
        }
    }

    /// Brings the panel in line with the window and what goes on, before each frame.
    pub(super) fn settle_page(&mut self, ctx: &egui::Context) {
        let compact = self.style.layout.compact();
        let going = self.run_going() || self.game.is_some();
        let starts = going && !self.style.ran;
        self.style.ran = going;
        if self.snapshot.clear > 0 {
            self.snapshot.clear -= 1;
            ctx.request_repaint();
        }
        if self.style.page == Page::Video && !self.recorder.on {
            self.style.page = Page::Tab;
            self.style.folded = true;
        }
        // A run has the whole canvas.
        self.style.folded |= starts && compact;
        // With room for two panels, the view settings have their own.
        if self.style.two_panels && self.style.page == Page::View {
            self.style.view_open |= self.style.panel_open;
            self.style.page = Page::Tab;
        }
        if !compact {
            self.note_panel();
        }
    }

    /// Remembers the docked panel for the next run of the app.
    fn note_panel(&mut self) {
        self.settings.panel = Some(match self.style.page {
            _ if !self.style.panel_open => settings::Panel::Closed,
            Page::View => settings::Panel::View,
            Page::Tab | Page::Video => settings::Panel::Tab,
        });
    }

    /// Keeps the panels as they now are. A browser never closes the app, so it writes them down at once.
    fn keep_panels(&mut self) {
        if !self.style.layout.compact() {
            self.note_panel();
            #[cfg(target_arch = "wasm32")]
            if let Err(error) = settings::store(&self.current_settings()) {
                self.prompts.error = Some(error.to_string());
            }
        }
    }

    /// Opens the panel at `page`.
    pub(super) fn open_page(&mut self, page: Page) {
        self.style.page = page;
        if self.style.layout.compact() {
            self.style.folded = false;
        } else {
            self.style.panel_open = true;
        }
        self.keep_panels();
    }

    fn close_panel(&mut self) {
        if self.style.layout.compact() {
            self.style.folded = true;
        } else {
            self.style.panel_open = false;
        }
        self.keep_panels();
    }

    /// Closes the panel, whatever it shows, or opens it at the tab's settings. Locked while recording: beside the
    /// canvas it would resize the video's frame, and over it it would be in the video.
    pub(super) fn toggle_panel(&mut self) {
        if self.view_locked() {
            return;
        }
        if self.page_shown().is_some() {
            self.close_panel();
        } else {
            self.open_page(Page::Tab);
        }
    }

    /// Opens the panel at `page`, or leaves it: for the tab's settings beside the canvas, for the canvas itself where
    /// the panel lies over it.
    pub(super) fn toggle_page(&mut self, page: Page) {
        if self.view_locked() {
            return;
        }
        if self.page_shown() != Some(page) {
            self.open_page(page);
        } else if self.style.layout.compact() {
            self.close_panel();
        } else {
            self.open_page(Page::Tab);
        }
    }

    /// Shows or hides the view settings.
    pub(super) fn toggle_view(&mut self) {
        if !self.style.two_panels {
            self.toggle_page(Page::View);
        } else if !self.view_locked() {
            self.style.view_open = !self.style.view_open;
            self.keep_panels();
        }
    }

    /// Closes the panel where it lies over the canvas; true when it did.
    pub(super) fn close_over(&mut self) -> bool {
        let over = self.style.layout.compact() && self.page_shown().is_some();
        if over {
            self.close_panel();
        }
        over
    }

    /// The panels beside the canvas, where the window has room for them.
    pub(super) fn docked_panels(&mut self, ui: &mut egui::Ui) {
        if self.style.layout.compact() {
            return;
        }
        let locked = self.view_locked();
        if self.style.two_panels {
            let mut open = self.style.view_open;
            egui::Panel::right("view")
                .default_size(view_panel::VIEW_WIDTH)
                .size_range(200.0..=360.0)
                .resizable(!locked)
                .show_collapsible(ui, &mut open, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink(false)
                        .show(ui, |ui| self.view_sections(ui));
                });
            // Dragging a panel's edge can close it, or open it again.
            if open != self.style.view_open {
                self.toggle_view();
            }
        }
        let mut open = self.style.panel_open;
        egui::Panel::left("side")
            .default_size(SIDE_WIDTH)
            .resizable(!locked)
            .show_collapsible(ui, &mut open, |ui| {
                self.settings_area(ui);
            });
        if open != self.style.panel_open {
            self.toggle_panel();
        }
    }

    /// The page, scrolling in the panel's room. It widens the panel where it needs to, but not while a recording
    /// holds the canvas, and with it the video's frame, at its size.
    fn settings_area(&mut self, ui: &mut egui::Ui) {
        let room = ui.available_rect_before_wrap();
        let mut area = ui.new_child(egui::UiBuilder::new().max_rect(room));
        egui::ScrollArea::vertical()
            .id_salt(self.style.page as u8)
            .auto_shrink(false)
            .show(&mut area, |ui| self.settings_page(ui));
        let used = if self.frame_held() { room } else { room.union(area.min_rect()) };
        ui.advance_cursor_after_rect(used);
    }

    /// What the open page holds.
    pub(super) fn settings_page(&mut self, ui: &mut egui::Ui) {
        // Short enough that a slider, its value and its name fit the panel.
        if self.style.layout != Layout::Portrait {
            ui.spacing_mut().slider_width = 80.0;
        }
        match self.style.page {
            Page::Tab => self.tab_form(ui),
            Page::View => self.view_sections(ui),
            Page::Video => self.video_section(ui),
        }
    }

    /// An upright phone's button for the tab's settings.
    pub(super) fn settings_toggle(&mut self, ui: &mut egui::Ui) {
        let (locked, open) = (self.view_locked(), self.page_shown().is_some());
        let shown = ui.add_enabled(!locked, egui::Button::new(text::settings()).selected(open));
        let shown = shown.on_disabled_reason(text::locked_recording());
        if shown.on_hover_text(text::settings_hint()).clicked() {
            self.toggle_panel();
        }
    }

    /// The panel over the canvas in `over`: along its left in a low window, over its lower part on an upright phone.
    /// A click or tap on the rest of the maze closes it.
    pub(super) fn panel_over(&mut self, ctx: &egui::Context, over: egui::Rect) {
        let hidden = self.view_locked() || self.snapshot.clear > 0 || !over.is_positive();
        if hidden || !self.style.layout.compact() || self.page_shown().is_none() {
            return;
        }
        let low = self.style.layout == Layout::Low;
        // The two parts never overlap: a click brings the one it lands on to the front.
        let (rect, beside) = if low {
            over.split_left_right_at_x(over.left() + SLIDE_WIDTH.min(over.width() * SLIDE_SHARE).round())
        } else {
            let (beside, rect) = over.split_top_bottom_at_y(over.bottom() - (over.height() * SHEET_SHARE).round());
            (rect, beside)
        };
        // Beside the slid-over panel the maze keeps its colours, to see a theme or an effect as it is picked.
        let shade = if low { 0 } else { 60 };
        let rest = egui::Area::new(egui::Id::unique("sheet veil"))
            .order(egui::Order::Middle)
            .fixed_pos(beside.min)
            .show(ctx, |ui| {
                let (_, response) = ui.allocate_exact_size(beside.size(), egui::Sense::click_and_drag());
                ui.painter().rect_filled(beside, 0.0, egui::Color32::from_black_alpha(shade));
                response
            })
            .inner;
        if rest.clicked() || rest.drag_started() {
            self.close_panel();
        }
        egui::Area::new(egui::Id::unique("sheet settings"))
            .order(egui::Order::Middle)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                let fill = ctx.global_style().visuals.panel_fill;
                let stroke = ctx.global_style().visuals.widgets.noninteractive.bg_stroke;
                let frame = egui::Frame::NONE.fill(fill).stroke(stroke).inner_margin(8);
                let inner = rect.size() - frame.total_margin().sum();
                frame.show(ui, |ui| {
                    ui.set_min_size(inner);
                    ui.set_max_size(inner);
                    egui::ScrollArea::vertical()
                        .id_salt(self.style.page as u8)
                        .auto_shrink(false)
                        .show(ui, |ui| self.settings_page(ui));
                });
            });
    }
}
