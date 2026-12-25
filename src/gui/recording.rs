//! The app's side of the recorder: starting with a watched run, holding the run through the
//! lead-in, capturing the screen, locking the view, the controls and the settings window.

use super::pages::Page;
use super::reasons::DisabledReason;
use super::recorder::{self, Area, Phase, Quality, Resolution, Shape, sink};
use super::text::{self, Digits};
use super::{App, Layout, Session, effects, lighting, look};
use eframe::egui::{self, Rect};

impl App {
    /// Whether a run or a race is going.
    pub(super) fn run_going(&self) -> bool {
        self.race.as_ref().is_some_and(|race| race.is_running())
            || self.session.as_ref().is_some_and(Session::is_running)
            || self.walker_started()
    }

    /// Whether pan, zoom, Fit, the View panel and the side panels' sizes are locked.
    pub(super) fn view_locked(&self) -> bool {
        self.recorder.is_recording()
    }

    /// Whether the canvas keeps its size, and with it the video's frame: from the click that starts a recorded run
    /// to the end of its recording.
    pub(super) fn frame_held(&self) -> bool {
        self.recorder.is_recording() || self.recorder.about_to_start(self.run_going())
    }

    /// Pauses or plays the run on screen, for the lead-in.
    fn hold_run(&mut self, hold: bool) {
        if self.walker_started() {
            self.hold_walker(hold);
        } else if let Some(race) = &mut self.race {
            race.paused = hold;
        } else if let Some(session) = &mut self.session
            && session.is_running()
            && session.is_paused() != hold
        {
            session.toggle_pause();
        }
    }

    /// Moves the recorder on. Called each frame before the run moves, so a run that has just
    /// started is held before its first step.
    pub(super) fn record(&mut self, ctx: &egui::Context) {
        #[cfg(not(target_arch = "wasm32"))]
        while let Ok((picture, time)) = self.recorder.inbox.1.try_recv() {
            // A picture asked for just before the recording ended has nowhere to go.
            if self.recorder.is_recording() {
                self.recorder.send(picture, time);
            }
        }
        let elapsed = self.recorder.elapsed();
        let running = self.run_going();
        if self.recorder.starts(running) {
            self.begin_recording(ctx);
        }
        let step = self.recorder.step(elapsed, running, self.frozen());
        if step.hold {
            self.hold_run(true);
        }
        if step.release {
            self.hold_run(false);
        }
        if step.capture {
            self.capture(ctx);
        }
        if step.finish {
            self.recorder.finish();
        }
        if let Some(done) = self.recorder.finished() {
            self.keep_video(done);
        }
        if self.recorder.is_busy() {
            ctx.request_repaint();
        }
    }

    fn begin_recording(&mut self, ctx: &egui::Context) {
        // A watched build has just made its maze, which no frame has laid out yet.
        if let Some(session) = &mut self.session {
            session.canvas.lay_out(self.snapshot.area, Some(self.recorder.settings.margin));
        }
        let area = self.record_area().size() * ctx.pixels_per_point();
        let format = self.recorder.format(area, self.style.scheme.color_bg);
        let name = recorder::file_name(&self.video_words());
        match sink::Sink::start(format, &name) {
            Ok(sink) => {
                self.recorder.name = name;
                self.recorder.folder = self
                    .session
                    .as_ref()
                    .and_then(|session| session.path())
                    .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
                    .or_else(|| Some(std::path::PathBuf::from(&self.library.folder)));
                self.recorder.begin(sink);
                self.prompts.notice = None;
            }
            Err(error) => self.prompts.error = Some(error.to_string()),
        }
    }

    /// What the video shows, for its file name: the run, the algorithms, the shape and the size.
    fn video_words(&self) -> String {
        let Some(session) = &self.session else { return "amazeing".to_owned() };
        let maze = session.canvas.maze();
        let grid = format!("{} {}x{}", maze.unit_shape, maze.rows(), maze.cols());
        if let Some(run) = self.mouse.run.as_ref().filter(|_| self.mouse_started()) {
            let explorer = self
                .mouse
                .explorer
                .solver()
                .map_or_else(|| "auto".to_owned(), |solver| solver.to_string());
            return format!("mouse {explorer} {}x{}", run.rooms.height, run.rooms.width);
        }
        if self.snake_started() {
            return format!("snake {} {grid}", self.snake.solver);
        }
        if self.race.is_some() {
            let solvers: Vec<String> = std::iter::once(self.forms.solve.contender())
                .chain(self.forms.compare.iter().cloned())
                .map(|contender| contender.to_string())
                .collect();
            return format!("race {} {grid}", solvers.join(" vs "));
        }
        if session.is_solving() {
            return format!("solve {} {grid}", self.forms.solve.contender());
        }
        let create = &self.forms.create;
        let heuristic = if create.generator.row().heuristic {
            format!(" {}", create.heuristic)
        } else {
            String::new()
        };
        let seed = session.seed.map(|seed| format!(" seed {seed}")).unwrap_or_default();
        format!("generate {}{heuristic} {grid}{seed}", create.generator)
    }

    /// The part of the screen recorded, in points.
    pub(super) fn record_area(&self) -> Rect {
        let maze = self
            .session
            .as_ref()
            .filter(|_| self.race.is_none())
            .map(|session| session.canvas.maze_rect(self.snapshot.area));
        recorder::area(&self.recorder.settings, self.snapshot.area, maze)
    }

    /// Copies this frame's recorded area into the video, as the browser paints it.
    #[cfg(target_arch = "wasm32")]
    fn capture(&mut self, ctx: &egui::Context) {
        let (area, canvas) = (self.record_area(), self.snapshot.area);
        self.recorder.draw_page(area, canvas, ctx.pixels_per_point());
    }

    /// Asks for this frame's picture of the recorded area.
    #[cfg(not(target_arch = "wasm32"))]
    fn capture(&mut self, ctx: &egui::Context) {
        let (area, canvas) = (self.record_area(), self.snapshot.area);
        let pixels_per_point = ctx.pixels_per_point();
        let time = self.recorder.clock();
        let send = self.recorder.inbox.0.clone();
        let wake = ctx.clone();
        let shot = egui::ScreenshotCallback::new(move |shot| {
            let [width, height] = shot.resolution();
            if let Some(picture) = recorder::picture(shot.pixels(), [width, height], area, canvas, pixels_per_point) {
                let _ = send.send((picture, time));
            }
            wake.request_repaint();
        });
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(shot));
    }

    /// Ends the recording and saves what was recorded. In the lead-in nothing was, and the run plays.
    pub(super) fn stop_recording(&mut self) {
        if !self.recorder.is_recording() {
            return;
        }
        let held = matches!(self.recorder.phase(), Phase::LeadIn(_));
        self.recorder.finish();
        if held {
            self.hold_run(false);
        }
    }

    /// Ends the recording and throws it away; the run plays on.
    pub(super) fn abort_recording(&mut self) {
        if !self.recorder.is_recording() {
            return;
        }
        let held = matches!(self.recorder.phase(), Phase::LeadIn(_));
        self.recorder.abort();
        if held {
            self.hold_run(false);
        }
        self.prompts.notice = Some(text::recording_aborted().to_owned());
    }

    /// Offers the finished video for saving.
    fn keep_video(&mut self, done: recorder::Finished) {
        let dropped = self.recorder.dropped();
        let note = if dropped > 0 { text::frames_repeated(dropped) } else { String::new() };
        match done {
            #[cfg(not(target_arch = "wasm32"))]
            Ok(file) => {
                let mut dialog = rfd::FileDialog::new()
                    .add_filter(text::filter_video(), &["mp4"])
                    .set_file_name(format!("{}.mp4", self.recorder.name));
                if let Some(folder) = self.recorder.folder.as_ref().filter(|folder| folder.is_dir()) {
                    dialog = dialog.set_directory(folder);
                }
                if let Some(path) = dialog.save_file() {
                    match sink::keep(&file, &path) {
                        Ok(()) => self.prompts.notice = Some(text::video_saved(&path, &note)),
                        Err(error) => self.prompts.error = Some(error.to_string()),
                    }
                } else {
                    let _ = std::fs::remove_file(&file);
                    self.prompts.notice = Some(text::video_not_saved().to_owned());
                }
            }
            #[cfg(target_arch = "wasm32")]
            Ok(file) => self.prompts.notice = Some(text::video_downloaded(&file.display(), &note)),
            Err(error) => self.prompts.error = Some(error.to_string()),
        }
    }

    /// The record toggle, and while recording the Stop and Abort buttons, as symbols alone without `names`, and the
    /// time recorded. As wide as [`Self::recorder_width`] says.
    pub(super) fn recorder_controls(&mut self, ui: &mut egui::Ui, names: bool) {
        let recording = self.recorder.is_recording();
        let enabled = self.session.is_some() && !self.recorder.is_busy();
        let button = recorder::record_button(ui, self.recorder.on, recording, enabled);
        let tip = match self.video_chip() {
            _ if !self.recorder.on => text::recorder_off(),
            Some(_) => text::recorder_on(),
            None => text::recorder_on_alone(),
        };
        let button = button.on_hover_text(tip).on_disabled_reason(if self.session.is_none() {
            text::recorder_needs_maze()
        } else {
            text::recorder_busy()
        });
        if button.clicked() {
            self.recorder.on = !self.recorder.on;
            // Its settings show at once, but wait for the chip where they would lie over the maze's middle, and in Focus.
            if self.recorder.on && self.style.layout != Layout::Low && !self.style.focus {
                self.open_page(Page::Video);
            }
        }
        // The video settings open from a chip naming the size and frame.
        if let Some(name) = self.video_chip() {
            let shown = self.page_shown() == Some(Page::Video);
            let chip = if shown {
                look::chosen(ui, egui::Button::new(look::chosen_name(ui, name)))
            } else {
                egui::Button::selectable(false, name)
            };
            let chip = ui.add_enabled(!self.recorder.is_busy(), chip);
            if chip.on_hover_text(text::video_settings()).clicked() {
                self.toggle_page(Page::Video);
            }
        }
        if recording {
            if recorder::icon_button(ui, text::recording_stop(), false, names)
                .on_hover_text(text::recording_stop_hint())
                .clicked()
            {
                self.stop_recording();
            }
            if recorder::icon_button(ui, text::recording_abort(), true, names)
                .on_hover_text(text::recording_abort_hint())
                .clicked()
            {
                self.abort_recording();
            }
        }
        if let Some(says) = self.recorder_says(self.recorder.phase()) {
            ui.label(says);
        }
    }

    /// The name of the button for the video's settings, while it shows. An upright window has a tab for them in its
    /// settings instead, and Focus has no settings.
    fn video_chip(&self) -> Option<String> {
        let room = self.style.layout != Layout::Portrait && !self.style.focus;
        let shown = room && self.recorder.on && !self.recorder.is_busy();
        let settings = &self.recorder.settings;
        shown.then(|| format!("{} · {}", settings.resolution.label(), settings.shape.label()))
    }

    /// What the recorder says after its buttons.
    fn recorder_says(&self, phase: Phase) -> Option<String> {
        match phase {
            Phase::Idle => None,
            Phase::LeadIn(left) => Some(text::starting_in(left.ceil() as u32)),
            Phase::Recording | Phase::Tail(_) => {
                Some(text::recording_for(&super::status::clock(self.recorder.clock() as f32)))
            }
            Phase::Finishing => Some(text::finishing_video().to_owned()),
        }
    }

    /// How wide the recorder's part of the bar is. It stays the same from the lead-in to the end of a recording.
    pub(super) fn recorder_width(&self, ui: &egui::Ui, names: bool) -> f32 {
        let (icon, gap) = (look::icon_button_size(ui).x, super::bottom::BUTTON_GAP);
        let mut width = icon;
        if let Some(name) = self.video_chip() {
            width += gap + look::text_width(ui, &name) + 2.0 * ui.spacing().button_padding.x;
        }
        if self.recorder.is_recording() {
            for name in [text::recording_stop(), text::recording_abort()] {
                width += gap + if names { recorder::icon_button_width(ui, name) } else { icon };
            }
            // Digits differ a little in width, so the time is measured as noughts.
            let noughts = if self.recorder.clock() < 600.0 { 0.0 } else { 600.0 };
            let longest = (self.recorder.settings.lead_in.ceil() as u32).max(1);
            let says = [text::starting_in(longest), text::recording_for(&super::status::clock(noughts))];
            width += gap + says.iter().map(|says| look::text_width(ui, says)).fold(0.0, f32::max);
        } else if let Some(says) = self.recorder_says(self.recorder.phase()) {
            width += gap + look::text_width(ui, &says);
        }
        width
    }

    /// Asks before throwing a recording away from the keyboard.
    pub(super) fn abort_dialog(&mut self, ctx: &egui::Context) {
        if !self.recorder.asking_abort {
            return;
        }
        if !self.recorder.is_recording() {
            self.recorder.asking_abort = false;
            return;
        }
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("abort recording")).show(ctx, |ui| {
            ui.label(text::abort_ask());
            ui.horizontal(|ui| {
                if ui.button(text::recording_abort()).clicked() {
                    answer = Some(true);
                }
                if ui.button(text::keep_recording()).clicked() {
                    answer = Some(false);
                }
            });
        });
        if modal.should_close() {
            answer = answer.or(Some(false));
        }
        match answer {
            Some(true) => self.abort_recording(),
            Some(false) => self.recorder.asking_abort = false,
            None => {}
        }
    }

    /// The recording keys: Ctrl or Cmd+R stops, Esc asks to abort.
    pub(super) fn recording_keys(&mut self, ui: &egui::Ui) {
        if !self.recorder.is_recording() || ui.ctx().egui_wants_keyboard_input() {
            return;
        }
        // A browser keeps Ctrl+R for reloading the page; there, R resets and stops.
        #[cfg(not(target_arch = "wasm32"))]
        if ui.input(|i| i.key_pressed(egui::Key::R) && i.modifiers.command) {
            self.stop_recording();
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.recorder.asking_abort = true;
        }
    }

    /// The border around what is recorded, while the recorder is on.
    pub(super) fn recording_border(&self, ctx: &egui::Context, panel: egui::Color32) {
        if !self.recorder.on || self.session.is_none() {
            return;
        }
        let colour = recorder::border_colour(&self.style.scheme, panel);
        // Around what is captured: a margin past the canvas's edge is background in the video.
        // Half a point clear of what is captured, which rounds to whole pixels; with the border's
        // width it fills the 2 points Fit leaves at no margin.
        let seen = self.record_area().intersect(self.snapshot.area).expand(0.5);
        recorder::draw_border(ctx, seen, colour, self.recorder.is_recording());
    }

    /// What the settings make of `area`, in pixels, and what to look out for.
    fn video_notes(&self, ui: &mut egui::Ui, area: egui::Vec2, busy: bool) {
        let fade = self.fade_seconds();
        let settings = self.recorder.settings;
        let (width, height) = settings.frame_size(area);
        let rate = self.recorder.format(area, 0).bit_rate() as f32 / 1e6;
        ui.weak(text::video_size(area.x, area.y, width, height, rate));
        if settings.enlargement(area) > recorder::SOFT_ENLARGEMENT {
            ui.colored_label(ui.visuals().warn_fg_color, text::video_soft());
        }
        if settings.resolution == Resolution::P2160 && settings.fps == 60 {
            ui.weak(text::video_4k_60());
        }
        if self.race.is_some() && settings.area == Area::Maze {
            ui.weak(text::video_race_area());
        }
        if fade > 0.0 && f64::from(settings.end_pause) < fade {
            ui.weak(text::video_fade(fade));
        }
        if busy {
            ui.weak(text::video_settings_wait());
        }
    }

    /// The name of the video's page, and the button that leaves it.
    fn video_title(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.strong(text::video());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let done = ui.add_enabled(!self.view_locked(), egui::Button::new(text::done()));
                if done.on_disabled_reason(text::locked_recording()).clicked() {
                    self.toggle_page(Page::Video);
                }
            });
        });
    }

    /// The video settings, a page of the settings panel while the recorder is on. They wait while a recording is made.
    pub(super) fn video_section(&mut self, ui: &mut egui::Ui) {
        if !self.recorder.on {
            return;
        }
        let busy = self.recorder.is_busy();
        let before = self.recorder.settings;
        let area = self.record_area().size() * ui.ctx().pixels_per_point();
        // An upright window's settings name their page, and have a button to close them.
        if self.style.layout != Layout::Portrait {
            self.video_title(ui);
            ui.separator();
        }
        ui.add_enabled_ui(!busy, |ui| {
            let (settings, scheme) = (&mut self.recorder.settings, &self.style.scheme);
            ui.spacing_mut().item_spacing.y = 2.0;
            // A drop-down filling its column.
            fn pick<T: Copy + PartialEq>(
                ui: &mut egui::Ui,
                id: &str,
                value: &mut T,
                all: &[T],
                label: fn(T) -> &'static str,
            ) {
                let combo = egui::ComboBox::from_id_salt(id).width(ui.available_width());
                look::drop_down(ui, combo, value, all, |&choice| label(choice));
            }
            // A slider as wide as the panel, its value beside it.
            fn slide(
                ui: &mut egui::Ui,
                value: &mut f32,
                range: std::ops::RangeInclusive<f32>,
                step: f64,
                suffix: &str,
            ) {
                ui.spacing_mut().slider_width = (ui.available_width() - 64.0).max(40.0);
                ui.add(egui::Slider::new(value, range).digits().step_by(step).suffix(suffix));
            }
            // Two settings side by side, each name above its choice.
            ui.columns(2, |columns| {
                columns[0].label(text::video_size_label());
                pick(&mut columns[0], "video size", &mut settings.resolution, &Resolution::ALL, Resolution::label);
                columns[1].label(text::video_quality());
                pick(&mut columns[1], "video quality", &mut settings.quality, &Quality::ALL, Quality::label);
            });
            ui.separator();
            ui.columns(2, |columns| {
                columns[0].label(text::video_frame());
                pick(&mut columns[0], "video frame", &mut settings.shape, &Shape::ALL, Shape::label);
                columns[1].label(text::video_frame_rate());
                let rates = [30, 60];
                let names = rates.map(|rate| text::number(&rate.to_string()));
                let chosen = usize::from(settings.fps == rates[1]);
                if let Some(index) = look::segmented(&mut columns[1], scheme, &[&names[0], &names[1]], chosen) {
                    settings.fps = rates[index];
                }
            });
            ui.separator();
            ui.label(text::video_area());
            let areas = [Area::Maze, Area::Canvas];
            let chosen = usize::from(settings.area == areas[1]);
            if let Some(index) = look::segmented(ui, scheme, &areas.map(Area::label), chosen) {
                settings.area = areas[index];
            }
            ui.separator();
            ui.label(text::video_margin());
            let mut percent = settings.margin * 100.0;
            slide(ui, &mut percent, 0.0..=20.0, 1.0, "%");
            settings.margin = percent / 100.0;
            ui.separator();
            ui.label(text::video_lead_in());
            slide(ui, &mut settings.lead_in, 0.0..=recorder::MAX_PAUSE, 0.5, " s");
            ui.separator();
            ui.label(text::video_end_pause());
            slide(ui, &mut settings.end_pause, 0.0..=recorder::MAX_PAUSE, 0.5, " s");
        });
        self.video_notes(ui, area, busy);
        if self.recorder.settings != before {
            #[cfg(target_arch = "wasm32")]
            if let Err(error) = super::settings::store(&self.current_settings()) {
                self.prompts.error = Some(error.to_string());
            }
        }
        ui.separator();
    }

    /// How long the effects take to fade after a run, with the effects shown.
    fn fade_seconds(&self) -> f64 {
        let shown = self.effects_shown();
        if !shown.any() {
            return 0.0;
        }
        let mut seconds = lighting::FADE_OUT_SECONDS;
        if shown.along.flow {
            seconds += lighting::FLOW_TAIL_SECONDS;
            // The band waits for the burst.
            if shown.ripple {
                seconds += effects::FINALE_SECONDS;
            }
        }
        f64::from(seconds)
    }
}
