//! The app's side of the recorder: starting with a watched run, holding the run through the
//! lead-in, capturing the screen, locking the view, the controls and the settings window.

use super::recorder::{self, Area, Phase, Quality, Resolution, Shape, sink};
use super::{App, Session, lighting};
use eframe::egui::{self, Rect};

impl App {
    /// Whether a run or a race is going.
    fn run_going(&self) -> bool {
        self.race.as_ref().is_some_and(|race| race.is_running())
            || self.session.as_ref().is_some_and(Session::is_running)
    }

    /// Whether pan, zoom, Fit, the View panel and the side panels' sizes are locked.
    pub(super) fn view_locked(&self) -> bool {
        self.recorder.is_recording()
    }

    /// Pauses or plays the run on screen, for the lead-in.
    fn hold_run(&mut self, hold: bool) {
        if let Some(race) = &mut self.race {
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
        let area = self.record_area().size() * ctx.pixels_per_point();
        let format = self.recorder.format(area, self.style.scheme.color_bg);
        let name = recorder::file_name(&self.video_words());
        match sink::Sink::start(format, &name) {
            Ok(sink) => {
                self.recorder.name = name;
                self.recorder.folder = self
                    .session
                    .as_ref()
                    .and_then(|session| session.path.as_ref())
                    .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
                    .or_else(|| Some(std::path::PathBuf::from(&self.library.folder)));
                self.recorder.begin(sink);
                self.prompts.notice = None;
            }
            Err(error) => self.prompts.error = Some(error),
        }
    }

    /// What the video shows, for its file name: the run, the algorithms, the shape and the size.
    fn video_words(&self) -> String {
        let Some(session) = &self.session else { return "amazeing".to_owned() };
        let maze = &session.canvas.maze;
        let grid = format!("{} {}x{}", maze.unit_shape, maze.rows(), maze.cols());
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
        self.prompts.notice = Some("Recording aborted".to_owned());
    }

    /// Offers the finished video for saving.
    fn keep_video(&mut self, done: recorder::Finished) {
        let dropped = self.recorder.dropped();
        let note = if dropped > 0 {
            format!(" ({dropped} frames repeated: the encoder fell behind)")
        } else {
            String::new()
        };
        match done {
            #[cfg(not(target_arch = "wasm32"))]
            Ok(file) => {
                let mut dialog = rfd::FileDialog::new()
                    .add_filter("MP4 video", &["mp4"])
                    .set_file_name(format!("{}.mp4", self.recorder.name));
                if let Some(folder) = self.recorder.folder.as_ref().filter(|folder| folder.is_dir()) {
                    dialog = dialog.set_directory(folder);
                }
                match dialog.save_file() {
                    Some(path) => match sink::keep(&file, &path) {
                        Ok(()) => self.prompts.notice = Some(format!("Saved {}{note}", path.display())),
                        Err(error) => self.prompts.error = Some(error),
                    },
                    None => {
                        let _ = std::fs::remove_file(&file);
                        self.prompts.notice = Some("Video not saved".to_owned());
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            Ok(file) => self.prompts.notice = Some(format!("Downloaded {}{note}", file.display())),
            Err(error) => self.prompts.error = Some(error),
        }
    }

    /// The record toggle, and while recording the Stop and Abort buttons and the time recorded.
    pub(super) fn recorder_controls(&mut self, ui: &mut egui::Ui) {
        let phase = self.recorder.phase();
        let recording = self.recorder.is_recording();
        let enabled = self.session.is_some() && !self.recorder.is_busy();
        let compact = self.style.layout.compact();
        let button = recorder::record_button(ui, self.recorder.on, recording, enabled, compact);
        let tip = if self.recorder.on && compact {
            "Recorder on: Watch records the run; the chip beside opens its settings"
        } else if self.recorder.on {
            "Recorder on: Watch records the run; its settings are in the side panel"
        } else {
            "Record watched runs as videos"
        };
        let button = button.on_hover_text(tip).on_disabled_hover_text(if self.session.is_none() {
            "Make or open a maze first"
        } else {
            "Stop or abort the recording first"
        });
        if button.clicked() {
            self.recorder.on = !self.recorder.on;
        }
        if !self.recorder.on {
            self.style.sheet_video = false;
        }
        // A phone's video settings open from a chip naming the size and frame.
        if compact && self.recorder.on && !recording && phase != Phase::Finishing {
            let settings = &self.recorder.settings;
            let name = format!("{} · {}", settings.resolution.label(), settings.shape.label());
            let chip = egui::Button::selectable(self.video_page_shown(), name);
            let chip = ui.add_enabled(!self.recorder.is_busy(), chip);
            if chip.on_hover_text("Video settings").clicked() {
                self.toggle_video_page();
            }
        }
        if recording {
            if recorder::icon_button(ui, "Stop", false)
                .on_hover_text("Stop and save the video (Ctrl+R)")
                .clicked()
            {
                self.stop_recording();
            }
            if recorder::icon_button(ui, "Abort", true)
                .on_hover_text("Stop and throw the video away (Esc)")
                .clicked()
            {
                self.abort_recording();
            }
            match phase {
                Phase::LeadIn(left) => ui.label(format!("Starting in {}", left.ceil() as u32)),
                _ => ui.label(format!("REC {}", super::status::clock(self.recorder.clock() as f32))),
            };
        } else if phase == Phase::Finishing {
            ui.label("Finishing the video…");
        }
        if !compact {
            ui.separator();
        }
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
            ui.label("Abort the recording? It will not be saved.");
            ui.horizontal(|ui| {
                if ui.button("Abort").clicked() {
                    answer = Some(true);
                }
                if ui.button("Keep recording").clicked() {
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

    /// The video settings, at the bottom of the side panel above the main button while the
    /// recorder is on. They wait while a recording is made.
    pub(super) fn video_section(&mut self, ui: &mut egui::Ui) {
        if !self.recorder.on {
            return;
        }
        let busy = self.recorder.is_busy();
        let before = self.recorder.settings;
        let area = self.record_area().size() * ui.ctx().pixels_per_point();
        let fade = self.fade_seconds();
        ui.strong("Video");
        ui.separator();
        ui.add_enabled_ui(!busy, |ui| {
            let settings = &mut self.recorder.settings;
            ui.spacing_mut().item_spacing.y = 2.0;
            // A drop-down filling its column.
            fn pick<T: Copy + PartialEq>(
                ui: &mut egui::Ui,
                id: &str,
                value: &mut T,
                all: &[T],
                label: fn(T) -> &'static str,
            ) {
                egui::ComboBox::from_id_salt(id)
                    .selected_text(label(*value))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for &choice in all {
                            ui.selectable_value(value, choice, label(choice));
                        }
                    });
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
                ui.add(egui::Slider::new(value, range).step_by(step).suffix(suffix));
            }
            // Two settings side by side, each name above its choice.
            ui.columns(2, |columns| {
                columns[0].label("Size");
                pick(&mut columns[0], "video size", &mut settings.resolution, &Resolution::ALL, Resolution::label);
                columns[1].label("Quality");
                pick(&mut columns[1], "video quality", &mut settings.quality, &Quality::ALL, Quality::label);
            });
            ui.separator();
            ui.columns(2, |columns| {
                columns[0].label("Frame");
                pick(&mut columns[0], "video frame", &mut settings.shape, &Shape::ALL, Shape::label);
                columns[1].label("Frame rate");
                columns[1].horizontal(|ui| {
                    ui.selectable_value(&mut settings.fps, 30, "30");
                    ui.selectable_value(&mut settings.fps, 60, "60");
                });
            });
            ui.separator();
            ui.label("Area");
            ui.horizontal(|ui| {
                for choice in [Area::Maze, Area::Canvas] {
                    ui.selectable_value(&mut settings.area, choice, choice.label());
                }
            });
            ui.separator();
            ui.label("Margin");
            let mut percent = settings.margin * 100.0;
            slide(ui, &mut percent, 0.0..=20.0, 1.0, "%");
            settings.margin = percent / 100.0;
            ui.separator();
            ui.label("Lead-in pause");
            slide(ui, &mut settings.lead_in, 0.0..=recorder::MAX_PAUSE, 0.5, " s");
            ui.separator();
            ui.label("End pause");
            slide(ui, &mut settings.end_pause, 0.0..=recorder::MAX_PAUSE, 0.5, " s");
        });
        let settings = self.recorder.settings;
        let (width, height) = settings.frame_size(area);
        let rate = self.recorder.format(area, 0).bit_rate() as f32 / 1e6;
        ui.weak(format!("{:.0}×{:.0} px into {width}×{height}, {rate} Mbps", area.x, area.y));
        if settings.enlargement(area) > recorder::SOFT_ENLARGEMENT {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "Soft: the area is much smaller than the video. Enlarge the window or pick a smaller size.",
            );
        }
        if settings.resolution == Resolution::P2160 && settings.fps == 60 {
            ui.weak("4K at 60 fps may repeat frames on a slower computer; 30 fps is safer.");
        }
        if self.race.is_some() && settings.area == Area::Maze {
            ui.weak("A race records the whole canvas, with every lane.");
        }
        if fade > 0.0 && f64::from(settings.end_pause) < fade {
            ui.weak(format!("The effects take {fade:.0} s to fade; a shorter end pause cuts them off."));
        }
        if busy {
            ui.weak("Settings wait until the recording ends.");
        }
        if self.recorder.settings != before {
            #[cfg(target_arch = "wasm32")]
            if let Err(error) = super::settings::store(&self.current_settings()) {
                self.prompts.error = Some(error);
            }
        }
        ui.separator();
    }

    /// How long the effects take to fade after a run, with the effects shown.
    fn fade_seconds(&self) -> f64 {
        let shown = self.style.effects.shown();
        if !shown.any() {
            return 0.0;
        }
        let mut seconds = lighting::FADE_OUT_SECONDS;
        if shown.along.flow {
            seconds += lighting::AFTER_HOLD_SECONDS + lighting::AFTER_FADE_SECONDS;
        }
        f64::from(seconds)
    }
}
