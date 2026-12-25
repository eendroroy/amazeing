//! The settings panel: one at a time, showing the open tab's settings, the view's or the video's. It is docked beside
//! the canvas, or lies over it: from the left in a window too low for that, from the bottom in one too narrow.

use super::reasons::DisabledReason;
use super::*;
use eframe::egui::vec2;

/// How much of the canvas's height an upright window's settings take: half open, with the whole maze in sight above them,
/// and at their tallest.
const HALF: f32 = 0.45;
const FULL: f32 = 0.9;

/// How tall they are at least, half open, in points: their pages and Build's four main settings. They never take more
/// than this share of the canvas for it.
const HALF_LEAST: f32 = 240.0;
const HALF_MOST: f32 = 0.55;

/// How much of a canvas `height` points tall they take half open.
fn half(height: f32) -> f32 {
    (HALF_LEAST / height.max(1.0)).clamp(HALF, HALF_MOST)
}

/// How far they must be pulled to go on that way when let go, in points.
const PULL: f32 = 24.0;

/// How tall the strip above their pages is, with the grip that is pulled, in points.
const GRIP: f32 = 16.0;

/// How wide their contents are at most, in points: a slider across a tablet would be hard to set.
const SHEET_WIDTH: f32 = 520.0;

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

/// An upright window's settings, which come up from the bottom.
#[derive(Debug, Default)]
pub(super) struct Sheet {
    /// At their tallest, rather than half open.
    pub(super) full: bool,
    /// How much of the canvas's height they take while pulled, as a share.
    held: Option<f32>,
}

impl Sheet {
    /// The share of a canvas `height` points tall they rest at.
    fn stop(&self, height: f32) -> f32 {
        if self.full { FULL } else { half(height) }
    }

    fn share(&self, height: f32) -> f32 {
        self.held.unwrap_or(self.stop(height))
    }
}

/// Where settings let go at `share` of the canvas come to rest, from `from`: at the next stop the way they were pulled,
/// 0 being closed, or back where they were after less than `pull`. `half` is how much they take half open.
fn rest(from: f32, share: f32, pull: f32, half: f32) -> f32 {
    let stops = [0.0, half, FULL];
    if share > from + pull {
        stops.into_iter().find(|stop| *stop >= share).unwrap_or(FULL)
    } else if share < from - pull {
        stops.into_iter().rev().find(|stop| *stop <= share).unwrap_or(0.0)
    } else {
        from
    }
}

impl App {
    /// The page that shows, if the panel is open.
    pub(super) fn page_shown(&self) -> Option<Page> {
        let open = if self.style.layout.compact() {
            !self.style.folded
        } else {
            self.style.panel_open
        };
        (open && !self.style.focus).then_some(self.style.page)
    }

    /// Whether the view settings show, in the panel or in one of their own.
    pub(super) fn view_shown(&self) -> bool {
        if self.style.two_panels {
            self.style.view_open && !self.style.focus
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

    /// Opens the panel at `page`, out of Focus if need be.
    pub(super) fn open_page(&mut self, page: Page) {
        self.style.focus = false;
        self.style.page = page;
        if self.style.layout.compact() {
            if std::mem::take(&mut self.style.folded) {
                self.style.sheet = Sheet::default();
            }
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
            self.style.view_open = !self.view_shown();
            self.style.focus = false;
            self.keep_panels();
        }
    }

    /// Enters Focus, which leaves only the maze and the bottom bar, or brings back the rest as it was. Locked while
    /// recording, since it resizes the video's frame.
    pub(super) fn toggle_focus(&mut self) {
        if !self.view_locked() {
            self.style.focus = !self.style.focus;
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
        if self.style.layout.compact() || self.style.focus {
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

    /// An upright window's button for the settings, showing its name or only its symbol.
    pub(super) fn settings_toggle(&mut self, ui: &mut egui::Ui, named: bool) {
        let (locked, open) = (self.view_locked(), self.page_shown().is_some());
        let name = text::settings();
        let shown = if named {
            bars::bar_button(ui, name, open, !locked)
        } else {
            bars::bar_icon(ui, (look::Icon::Settings, name), open, !locked)
        };
        let shown = shown.on_disabled_reason(text::locked_recording());
        if shown.on_hover_text(text::settings_hint()).clicked() {
            self.toggle_panel();
        }
    }

    /// Whether the panel lies over the canvas in this frame: not in a video, nor in a picture of the maze.
    fn lies_over(&self) -> bool {
        let hidden = self.view_locked() || self.snapshot.clear > 0;
        self.style.layout.compact() && self.page_shown().is_some() && !hidden
    }

    /// How much of the bottom of a canvas this tall an upright window's settings hide, in points. Taller than half open
    /// they are there to be read, and the maze behind them stays as it was.
    pub(super) fn covered(&self, height: f32) -> f32 {
        if self.style.layout == Layout::Portrait && self.lies_over() {
            (height * self.style.sheet.share(height).min(half(height))).round()
        } else {
            0.0
        }
    }

    /// The panel over the canvas in `over`: along its left in a low window, up from its bottom in an upright one. It
    /// slides in and out, but is gone at once from a video or a picture.
    pub(super) fn panel_over(&mut self, ctx: &egui::Context, over: egui::Rect) {
        let (open, upright) = (self.page_shown().is_some(), self.style.layout == Layout::Portrait);
        let to = match (open, upright) {
            (false, _) => 0.0,
            (true, true) => self.style.sheet.share(over.height()),
            (true, false) => 1.0,
        };
        // Out of sight they are where they belong, and so they are when they show again.
        let hidden = !self.style.layout.compact() || self.view_locked() || self.snapshot.clear > 0;
        let held = self.style.sheet.held.is_some();
        let share = look::slid(ctx, egui::Id::unique("settings over"), to, hidden || held);
        if hidden || share <= 0.0 || !over.is_positive() {
            return;
        }
        if upright {
            self.sheet(ctx, over, share, open);
            return;
        }
        // The two parts never overlap: a click brings the one it lands on to the front.
        let (rect, beside) =
            over.split_left_right_at_x(over.left() + SLIDE_WIDTH.min(over.width() * SLIDE_SHARE).round());
        // Beside the slid-over panel the maze keeps its colours, to see a theme or an effect as it is picked.
        if open && pressed_beside(ctx, beside, 0) {
            self.close_panel();
        }
        // From the edge of the screen, with what is in it clear of a notch there.
        let notch = ctx.input(|input| input.safe_area_insets()).0.left;
        let rect = rect.with_min_x(rect.left() - notch);
        let rect = rect.translate(vec2((share - 1.0) * rect.width(), 0.0));
        let mut margin = egui::Margin::same(8);
        margin.left += notch as i8;
        area_over(ctx, rect, open, egui::Frame::NONE.inner_margin(margin), |ui| {
            egui::ScrollArea::vertical()
                .id_salt(self.style.page as u8)
                .auto_shrink(false)
                .show(ui, |ui| self.settings_page(ui));
        });
    }

    /// An upright window's settings over the lower `share` of the canvas in `over`. Half open, the maze above them keeps
    /// its colours and takes taps; at their tallest, it is dimmed and a tap on it closes them. Unless `open` they are on
    /// their way out, and take no taps.
    fn sheet(&mut self, ctx: &egui::Context, over: egui::Rect, share: f32, open: bool) {
        let half = half(over.height());
        let (beside, rect) = over.split_top_bottom_at_y(over.bottom() - (over.height() * share).round());
        let shade = ((share - half) / (FULL - half)).max(0.0) * SHADE;
        if open && shade > 0.0 && pressed_beside(ctx, beside, shade as u8) {
            self.close_panel();
        }
        let frame = egui::Frame::NONE
            .corner_radius(egui::CornerRadius {
                nw: SHEET_ROUNDING,
                ne: SHEET_ROUNDING,
                ..egui::CornerRadius::ZERO
            })
            .inner_margin(egui::Margin::symmetric(8, 0));
        area_over(ctx, rect, open, frame, |ui| {
            self.sheet_head(ui, over.height());
            egui::ScrollArea::vertical()
                .id_salt(self.style.page as u8)
                .auto_shrink(false)
                .show(ui, |ui| {
                    let spare = (ui.available_width() - SHEET_WIDTH).max(0.0);
                    ui.horizontal_top(|ui| {
                        ui.add_space(spare / 2.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(ui.available_width().min(SHEET_WIDTH));
                            self.settings_page(ui);
                        });
                    });
                });
        });
    }

    /// The top of an upright window's settings: a grip to pull them by, the pages, and a button that closes them. The
    /// canvas is `height` points tall.
    fn sheet_head(&mut self, ui: &mut egui::Ui, height: f32) {
        let row = look::segmented_height(ui);
        let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), GRIP + row), egui::Sense::hover());
        // All of the head can be pulled, also by its buttons; a tap beside them makes it taller or shorter.
        let grip = ui.interact(head, ui.scope_id().with("grip"), egui::Sense::click_and_drag());
        let name = if self.style.sheet.full {
            text::sheet_shorter()
        } else {
            text::sheet_taller()
        };
        grip.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        let bar = egui::Rect::from_center_size(head.center_top() + vec2(0.0, GRIP / 2.0), vec2(36.0, 4.0));
        ui.painter()
            .rect_filled(bar, 2.0, ui.style().interact(&grip).fg_stroke.color.gamma_multiply(0.6));
        let grip = grip.on_hover_cursor(egui::CursorIcon::ResizeVertical);

        let pages = head.with_min_y(head.top() + GRIP);
        let close = look::icon_button_size(ui).x;
        let (names, close) = pages.split_left_right_at_x(pages.right() - close);
        let centred = egui::Layout::left_to_right(egui::Align::Center);
        let names = egui::UiBuilder::new()
            .max_rect(names.with_max_x(names.right() - 6.0))
            .layout(centred);
        ui.scope_builder(names, |ui| self.page_row(ui));
        ui.scope_builder(egui::UiBuilder::new().max_rect(close).layout(centred), |ui| {
            let button = look::icon_button(ui, look::Icon::Close, true);
            button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text::close()));
            if button.on_hover_text(text::close()).clicked() {
                self.close_panel();
            }
        });

        if self.page_shown().is_none() {
            return;
        }
        let sheet = &mut self.style.sheet;
        if grip.clicked() {
            sheet.full = !sheet.full;
        }
        if grip.dragged() {
            let moved = grip.drag_delta().y / height;
            sheet.held = Some((sheet.share(height) - moved).clamp(0.0, FULL));
        } else if let Some(share) = sheet.held.take() {
            match rest(sheet.stop(height), share, PULL / height, half(height)) {
                0.0 => self.close_panel(),
                stop => sheet.full = stop > half(height),
            }
        }
    }

    /// The pages of an upright window's settings, side by side: the tab's, the view's, and the video's while the recorder
    /// is on.
    fn page_row(&mut self, ui: &mut egui::Ui) {
        let pages = [Page::Tab, Page::View, Page::Video];
        let tab = text::tab_settings(self.tab.name());
        let names = [tab.as_str(), text::tab_view(), text::video()];
        let shown = if self.recorder.on { 3 } else { 2 };
        let chosen = pages.iter().position(|page| *page == self.style.page).unwrap_or(0);
        if let Some(index) = look::segmented(ui, &self.style.scheme, &names[..shown], chosen) {
            self.open_page(pages[index]);
        }
    }
}

/// How dark the maze above an upright window's settings is at their tallest, of 255, and how round their corners are.
const SHADE: f32 = 90.0;
const SHEET_ROUNDING: u8 = 12;

/// Covers the maze beside settings that lie over it, darkened by `shade`; true once it is pressed or dragged on.
fn pressed_beside(ctx: &egui::Context, beside: egui::Rect, shade: u8) -> bool {
    let rest = egui::Area::new(egui::Id::unique("sheet veil"))
        .order(egui::Order::Middle)
        .fixed_pos(beside.min)
        .show(ctx, |ui| {
            let (_, response) = ui.allocate_exact_size(beside.size(), egui::Sense::click_and_drag());
            ui.painter().rect_filled(beside, 0.0, egui::Color32::from_black_alpha(shade));
            response
        })
        .inner;
    rest.clicked() || rest.drag_started()
}

/// Settings over the canvas in `rect`, in `frame`, which take clicks while they are `open`.
fn area_over(ctx: &egui::Context, rect: egui::Rect, open: bool, frame: egui::Frame, add: impl FnOnce(&mut egui::Ui)) {
    egui::Area::new(egui::Id::unique("sheet settings"))
        .order(egui::Order::Middle)
        .fixed_pos(rect.min)
        .interactable(open)
        // egui would keep last frame's size on the screen, and so move settings that just got shorter.
        .constrain(false)
        .show(ctx, |ui| {
            let visuals = &ctx.global_style().visuals;
            let frame = frame.fill(visuals.panel_fill).stroke(visuals.widgets.noninteractive.bg_stroke);
            let inner = (rect.size() - frame.total_margin().sum()).max(egui::Vec2::ZERO);
            // Nearly shut there is less room than what is in it needs.
            ui.set_clip_rect(rect.expand(0.5).intersect(ctx.viewport_rect()));
            frame.show(ui, |ui| {
                ui.set_min_size(inner);
                ui.set_max_size(inner);
                add(ui);
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_let_go_go_on_the_way_they_were_pulled() {
        let at = |from, share| rest(from, share, 0.05, HALF);
        assert_eq!([at(HALF, 0.48), at(HALF, 0.42), at(FULL, 0.88)], [HALF, HALF, FULL], "hardly moved");
        assert_eq!([at(HALF, 0.55), at(HALF, FULL)], [FULL, FULL], "up");
        assert_eq!([at(HALF, 0.35), at(HALF, 0.0), at(FULL, 0.3)], [0.0, 0.0, 0.0], "down past half");
        assert_eq!([at(FULL, 0.8), at(FULL, 0.46)], [HALF, HALF], "down to half");
    }
}
