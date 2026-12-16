//! Recording watched runs as videos for YouTube.
//!
//! With the recorder on, a run that starts records from its first frame: the run waits through a
//! lead-in pause, plays, and recording goes on through an end pause after it ends. The canvas is
//! captured from the screen, so the video shows exactly what the window shows. On the desktop the
//! pictures go to an MP4 encoder on its own thread; in a browser, to the browser's MediaRecorder.

use super::text;
use crate::cli::ColorScheme;
use crate::video::{Format, Picture};
use eframe::egui::{self, Color32, Rect, Stroke, StrokeKind, Vec2};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

/// The longest pause before or after a run, in seconds.
pub(super) const MAX_PAUSE: f32 = 10.0;
/// How long one beat of the record button's pulse lasts, in seconds.
const PULSE_SECONDS: f64 = 1.0;
/// How far a picture may be enlarged before the settings warn that it will look soft.
pub(super) const SOFT_ENLARGEMENT: f32 = 1.5;

/// How many lines the video has; the canvas's own size keeps its pixels as they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Resolution {
    P720,
    P1080,
    P1440,
    P2160,
    Canvas,
}

impl Resolution {
    pub(super) const ALL: [Self; 5] = [Self::P720, Self::P1080, Self::P1440, Self::P2160, Self::Canvas];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::P720 => "720p",
            Self::P1080 => "1080p",
            Self::P1440 => "1440p",
            Self::P2160 => "4K",
            Self::Canvas => text::video_canvas_size(),
        }
    }

    fn lines(self) -> Option<f32> {
        match self {
            Self::P720 => Some(720.0),
            Self::P1080 => Some(1080.0),
            Self::P1440 => Some(1440.0),
            Self::P2160 => Some(2160.0),
            Self::Canvas => None,
        }
    }
}

/// How much detail the video keeps, as a share of YouTube's recommended bit rate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Quality {
    Low,
    Standard,
    High,
}

impl Quality {
    pub(super) const ALL: [Self; 3] = [Self::Low, Self::Standard, Self::High];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Low => text::quality_low(),
            Self::Standard => text::quality_standard(),
            Self::High => text::quality_high(),
        }
    }

    /// How many times YouTube's recommended bit rate.
    fn factor(self) -> f32 {
        match self {
            Self::Low => 0.5,
            Self::Standard => 1.0,
            Self::High => 2.0,
        }
    }
}

/// The video's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Shape {
    /// 16:9, as YouTube shows videos.
    Landscape,
    /// 9:16, for YouTube Shorts.
    Portrait,
    /// The recorded area's own shape.
    Area,
}

impl Shape {
    pub(super) const ALL: [Self; 3] = [Self::Landscape, Self::Portrait, Self::Area];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Landscape => "16:9",
            Self::Portrait => "9:16",
            Self::Area => text::frame_area(),
        }
    }
}

/// What part of the canvas is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Area {
    Canvas,
    Maze,
}

impl Area {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Canvas => text::area_canvas(),
            Self::Maze => text::area_maze(),
        }
    }
}

/// How videos are made, kept between launches.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct VideoSettings {
    pub(super) resolution: Resolution,
    pub(super) quality: Quality,
    pub(super) fps: u32,
    pub(super) shape: Shape,
    pub(super) area: Area,
    /// Room around the maze, as a share of its shorter side.
    pub(super) margin: f32,
    /// Seconds the run waits after recording starts.
    pub(super) lead_in: f32,
    /// Seconds recording goes on after the run ends.
    pub(super) end_pause: f32,
    /// Which defaults these were made with; older ones are dropped for the current defaults.
    pub(super) version: u32,
}

/// Bumped when the defaults change before a release, so earlier test settings give way.
const SETTINGS_VERSION: u32 = 1;

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            resolution: Resolution::P1080,
            quality: Quality::Standard,
            fps: 60,
            shape: Shape::Area,
            area: Area::Maze,
            margin: 0.02,
            lead_in: 2.0,
            end_pause: 2.0,
            version: SETTINGS_VERSION,
        }
    }
}

impl VideoSettings {
    /// Settings read from a file, brought into range.
    pub(super) fn checked(self) -> Self {
        if self.version != SETTINGS_VERSION {
            return Self::default();
        }
        let pause = |value: f32, default: f32| if value.is_finite() { value.clamp(0.0, MAX_PAUSE) } else { default };
        Self {
            fps: if self.fps > 30 { 60 } else { 30 },
            margin: if self.margin.is_finite() { self.margin.clamp(0.0, 0.2) } else { 0.02 },
            lead_in: pause(self.lead_in, 2.0),
            end_pause: pause(self.end_pause, 2.0),
            ..self
        }
    }

    /// The video's size for a recorded area of `area` pixels: even sides, the shape and lines asked
    /// for, never smaller than 16 pixels.
    pub(super) fn frame_size(&self, area: Vec2) -> (usize, usize) {
        let even = |value: f32| ((value / 2.0).round() as usize * 2).max(16);
        let Some(lines) = self.resolution.lines() else {
            // Past 4K, encoders and players give up.
            let area = area * (4096.0 / area.x.max(area.y)).min(1.0);
            return match self.shape {
                Shape::Area => (even(area.x), even(area.y)),
                Shape::Landscape => {
                    (even(area.y * 16.0 / 9.0).max(even(area.x)), even(area.y).max(even(area.x * 9.0 / 16.0)))
                }
                Shape::Portrait => {
                    (even(area.x).max(even(area.y * 9.0 / 16.0)), even(area.y).max(even(area.x * 16.0 / 9.0)))
                }
            };
        };
        let long = lines * 16.0 / 9.0;
        match self.shape {
            Shape::Landscape => (even(long), even(lines)),
            Shape::Portrait => (even(lines), even(long)),
            Shape::Area => {
                // The area's shape, inside the 16:9 or 9:16 box of these lines.
                let (w, h) = if area.x >= area.y { (long, lines) } else { (lines, long) };
                let scale = (w / area.x.max(1.0)).min(h / area.y.max(1.0));
                (even(area.x * scale), even(area.y * scale))
            }
        }
    }

    /// How many times a recorded area of `area` pixels is enlarged to fill its video.
    pub(super) fn enlargement(&self, area: Vec2) -> f32 {
        let (w, h) = self.frame_size(area);
        (w as f32 / area.x.max(1.0)).min(h as f32 / area.y.max(1.0))
    }
}

/// Where a recording is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Phase {
    Idle,
    /// Recording, with the run held back for this many more seconds.
    LeadIn(f64),
    Recording,
    /// The run has ended; recording goes on for this many more seconds.
    Tail(f64),
    /// The video is being finished.
    Finishing,
}

/// What the app should do after a recorder step.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Step {
    /// Keep the run paused: the lead-in is not over.
    pub(super) hold: bool,
    /// Let the run play: the lead-in has just ended.
    pub(super) release: bool,
    /// Capture this frame.
    pub(super) capture: bool,
    /// Recording has ended by itself: finish the video.
    pub(super) finish: bool,
}

/// A captured picture and the time it was asked for.
pub(super) type Captured = (Picture, f64);

/// What a finished recording gives: a file to offer for saving, or why there is none.
pub(super) type Finished = Result<PathBuf, String>;

/// The recorder's switch, settings and current recording.
pub(super) struct Recorder {
    pub(super) on: bool,
    pub(super) settings: VideoSettings,
    phase: Phase,
    /// Seconds recorded, pauses left out.
    clock: f64,
    /// When the next video frame is due, on `clock`.
    due: f64,
    captured: u64,
    /// The name the save dialog suggests, without its extension.
    pub(super) name: String,
    /// Where the save dialog opens.
    pub(super) folder: Option<PathBuf>,
    /// Whether a run was going at the last frame, so a new one can be told apart.
    was_running: bool,
    /// When the last frame was, for the clock.
    last: Option<web_time::Instant>,
    /// Whether the user is being asked to abort.
    pub(super) asking_abort: bool,
    sink: Option<sink::Sink>,
    /// Pictures from screenshots, with the time they were asked for.
    pub(super) inbox: (Sender<Captured>, Receiver<Captured>),
    /// How many pictures the last video could not keep up with.
    dropped: u64,
}

impl Recorder {
    pub(super) fn new(settings: VideoSettings) -> Self {
        Self {
            on: false,
            settings: settings.checked(),
            phase: Phase::Idle,
            clock: 0.0,
            due: 0.0,
            captured: 0,
            name: String::new(),
            folder: None,
            was_running: false,
            last: None,
            asking_abort: false,
            sink: None,
            inbox: channel(),
            dropped: 0,
        }
    }

    pub(super) fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether the screen is being recorded: in the lead-in, the run or the end pause.
    pub(super) fn is_recording(&self) -> bool {
        matches!(self.phase, Phase::LeadIn(_) | Phase::Recording | Phase::Tail(_))
    }

    /// Whether settings and the switch must wait: while recording or finishing.
    pub(super) fn is_busy(&self) -> bool {
        self.phase != Phase::Idle
    }

    /// Seconds recorded so far.
    pub(super) fn clock(&self) -> f64 {
        self.clock
    }

    /// Seconds since the last frame, by the wall clock.
    pub(super) fn elapsed(&mut self) -> f64 {
        let now = web_time::Instant::now();
        let elapsed = self.last.map_or(0.0, |last| now.duration_since(last).as_secs_f64());
        self.last = Some(now);
        elapsed.min(0.5)
    }

    /// Whether a run has just started that should be recorded.
    pub(super) fn starts(&mut self, running: bool) -> bool {
        let started = running && !self.was_running;
        self.was_running = running;
        started && self.on && self.phase == Phase::Idle
    }

    /// Starts recording into `sink`, holding the run for the lead-in.
    pub(super) fn begin(&mut self, sink: sink::Sink) {
        self.sink = Some(sink);
        self.clock = 0.0;
        self.due = 0.0;
        self.captured = 0;
        self.asking_abort = false;
        let lead_in = f64::from(self.settings.lead_in);
        self.phase = if lead_in > 0.0 { Phase::LeadIn(lead_in) } else { Phase::Recording };
    }

    /// Moves the recording on by `elapsed` seconds of wall clock. `running` says whether the run
    /// still goes, `paused` whether the user has paused it.
    pub(super) fn step(&mut self, elapsed: f64, running: bool, paused: bool) -> Step {
        let mut step = Step::default();
        match self.phase {
            Phase::Idle | Phase::Finishing => return step,
            Phase::LeadIn(left) => {
                let left = left - elapsed;
                self.clock += elapsed;
                if left > 0.0 {
                    self.phase = Phase::LeadIn(left);
                    step.hold = true;
                } else {
                    self.phase = Phase::Recording;
                    step.release = true;
                }
            }
            Phase::Recording if paused && running => {
                if let Some(sink) = &mut self.sink {
                    sink.set_paused(true);
                }
                return step;
            }
            Phase::Recording => {
                if let Some(sink) = &mut self.sink {
                    sink.set_paused(false);
                }
                self.clock += elapsed;
                if !running {
                    self.end();
                }
            }
            Phase::Tail(left) => {
                self.clock += elapsed;
                let left = left - elapsed;
                if left > 0.0 {
                    self.phase = Phase::Tail(left);
                } else {
                    step.finish = true;
                }
            }
        }
        if step.finish {
            return step;
        }
        if self.phase == Phase::Tail(0.0) {
            step.finish = true;
            return step;
        }
        // One capture per video frame; a late frame catches up rather than bunching.
        if self.clock + 1e-6 >= self.due {
            step.capture = true;
            let period = 1.0 / f64::from(self.settings.fps);
            while self.due <= self.clock + 1e-6 {
                self.due += period;
            }
        }
        step
    }

    /// The run has ended: record the end pause.
    fn end(&mut self) {
        self.phase = Phase::Tail(f64::from(self.settings.end_pause));
    }

    /// Hands a captured picture, taken at `time`, to the video.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn send(&mut self, picture: Picture, time: f64) {
        if let Some(sink) = &mut self.sink {
            sink.add(picture, time);
            self.captured += 1;
        }
    }

    /// Copies the recorded part of the page into the video once this frame is painted.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn draw_page(&mut self, area: Rect, canvas: Rect, pixels_per_point: f32) {
        let seen = area.intersect(canvas);
        if let Some(sink) = &self.sink
            && seen.width() > 0.0
            && seen.height() > 0.0
        {
            sink.draw_page(area, seen, pixels_per_point);
            self.captured += 1;
        }
    }

    /// Ends recording and has the video finished. Nothing recorded yet is the same as aborting.
    pub(super) fn finish(&mut self) {
        if self.captured == 0 {
            self.abort();
            return;
        }
        if let Some(sink) = &mut self.sink {
            sink.finish(self.clock);
            self.phase = Phase::Finishing;
        } else {
            self.phase = Phase::Idle;
        }
        self.asking_abort = false;
    }

    /// Ends recording and throws it away.
    pub(super) fn abort(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.abort();
        }
        self.phase = Phase::Idle;
        self.asking_abort = false;
    }

    /// The finished video, once it is ready.
    pub(super) fn finished(&mut self) -> Option<Finished> {
        let done = self.sink.as_mut()?.finished()?;
        self.dropped = self.sink.take().map_or(0, |sink| sink.dropped());
        self.phase = Phase::Idle;
        Some(done)
    }

    /// How many pictures the last video could not keep up with, so earlier ones showed longer.
    pub(super) fn dropped(&self) -> u64 {
        self.dropped
    }

    /// The video's format for a recorded area of `area` pixels.
    pub(super) fn format(&self, area: Vec2, background: u32) -> Format {
        let (width, height) = self.settings.frame_size(area);
        Format {
            width,
            height,
            fps: self.settings.fps,
            background,
            quality: self.settings.quality.factor(),
        }
    }
}

/// The area recorded: the canvas, or the maze grown by the margin, in points.
pub(super) fn area(settings: &VideoSettings, canvas: Rect, maze: Option<Rect>) -> Rect {
    match (settings.area, maze) {
        (Area::Maze, Some(maze)) => maze.expand(maze.width().min(maze.height()) * settings.margin),
        _ => canvas,
    }
}

/// The picture of `area` in a screenshot of `size` pixels, cut to what lies on `canvas`; the rest
/// is left to the background. Rectangles are in points.
pub(super) fn picture(
    shot: &[Color32],
    size: [usize; 2],
    area: Rect,
    canvas: Rect,
    pixels_per_point: f32,
) -> Option<Picture> {
    let seen = area.intersect(canvas);
    if seen.width() <= 0.0 || seen.height() <= 0.0 {
        return None;
    }
    let [shot_width, shot_height] = size;
    let pixel = |value: f32, limit: usize| ((value * pixels_per_point).round().max(0.0) as usize).min(limit);
    let (left, right) = (pixel(seen.left(), shot_width), pixel(seen.right(), shot_width));
    let (top, bottom) = (pixel(seen.top(), shot_height), pixel(seen.bottom(), shot_height));
    let (width, height) = (right.checked_sub(left)?, bottom.checked_sub(top)?);
    if width == 0 || height == 0 {
        return None;
    }
    let mut pixels = Vec::with_capacity(width * height * 4);
    for row in top..bottom {
        let start = row * shot_width;
        pixels.extend(shot[start + left..start + right].iter().flat_map(|p| p.to_array()));
    }
    Some(Picture {
        pixels,
        width,
        height,
        offset: (
            (left as f32 / pixels_per_point - area.left()) * pixels_per_point,
            (top as f32 / pixels_per_point - area.top()) * pixels_per_point,
        ),
        area: (area.width() * pixels_per_point, area.height() * pixels_per_point),
    })
}

/// A name for a video file: lower case words joined by hyphens.
pub(super) fn file_name(words: &str) -> String {
    let mut name = String::new();
    for c in words.chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c.to_ascii_lowercase());
        } else if c == '*' {
            name.push_str("star");
        } else if !name.ends_with('-') && !name.is_empty() {
            name.push('-');
        }
    }
    let name = name.trim_end_matches('-');
    if name.is_empty() { "amazeing".to_owned() } else { name.to_owned() }
}

/// The colour of the border around the recorded area: the theme's accent, or the route or goal
/// colour when the accent is too close to the panels behind it.
pub(super) fn border_colour(scheme: &ColorScheme, panel: Color32) -> Color32 {
    let candidates = [
        super::look::accent(scheme),
        super::canvas::color(scheme.color_path),
        super::canvas::color(scheme.color_destination),
    ];
    candidates
        .into_iter()
        .find(|&colour| contrast(colour, panel) >= 3.0)
        .unwrap_or_else(|| {
            let light = contrast(Color32::WHITE, panel) > contrast(Color32::BLACK, panel);
            if light { Color32::WHITE } else { Color32::BLACK }
        })
}

/// The WCAG contrast ratio of two colours, 1 to 21.
pub(super) fn contrast(a: Color32, b: Color32) -> f32 {
    let luminance = |c: Color32| {
        let channel = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.039_28 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    };
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Draws the border just outside `area`, full while recording and thin and dim while waiting. It
/// stays within 2 points of the area, the room Fit leaves at no margin.
pub(super) fn draw_border(ctx: &egui::Context, area: Rect, colour: Color32, recording: bool) {
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("recording border"));
    let (width, colour) = if recording { (1.5, colour) } else { (1.0, colour.gamma_multiply(0.5)) };
    ctx.layer_painter(layer)
        .rect_stroke(area, 0.0, Stroke::new(width, colour), StrokeKind::Outside);
}

/// The record button: a red dot, pulsing while recording, in a toggle.
/// A `compact` button is the dot alone, for a narrow window.
pub(super) fn record_button(
    ui: &mut egui::Ui,
    on: bool,
    recording: bool,
    enabled: bool,
    compact: bool,
) -> egui::Response {
    let response = if compact {
        // A square button as wide as the other icons, the dot in its middle.
        let side = ui.spacing().interact_size.y;
        let button = egui::Button::new("").selected(on).min_size(egui::vec2(side * 1.25, side));
        ui.add_enabled(enabled, button)
    } else {
        ui.add_enabled(enabled, egui::Button::new(text::record()).selected(on))
    };
    let red = Color32::from_rgb(0xe0, 0x30, 0x30);
    let centre = if compact {
        response.rect.center()
    } else {
        response.rect.left_center() + egui::vec2(12.0, 0.0)
    };
    let (radius, colour) = if recording {
        let time = ui.input(|i| i.time);
        let beat = ((time % PULSE_SECONDS) / PULSE_SECONDS) as f32;
        let swell = (beat * std::f32::consts::TAU).sin() * 0.5 + 0.5;
        ui.ctx().request_repaint();
        (3.5 + 1.5 * swell, red.gamma_multiply(0.55 + 0.45 * swell))
    } else if on {
        (4.0, red)
    } else {
        (4.0, ui.visuals().weak_text_color())
    };
    ui.painter().circle_filled(centre, radius, colour);
    response
}

/// A small square or cross drawn before a button's label, since the desktop font has neither.
pub(super) fn icon_button(ui: &mut egui::Ui, label: &str, cross: bool) -> egui::Response {
    let response = ui.button(format!("    {label}"));
    let centre_only = label.is_empty();
    let colour = ui.visuals().text_color();
    let centre = if centre_only {
        response.rect.center()
    } else {
        response.rect.left_center() + egui::vec2(12.0, 0.0)
    };
    let half = 4.0;
    if cross {
        let stroke = Stroke::new(1.6, colour);
        let painter = ui.painter();
        painter.line_segment([centre + egui::vec2(-half, -half), centre + egui::vec2(half, half)], stroke);
        painter.line_segment([centre + egui::vec2(-half, half), centre + egui::vec2(half, -half)], stroke);
    } else {
        ui.painter()
            .rect_filled(Rect::from_center_size(centre, egui::Vec2::splat(2.0 * half)), 1.0, colour);
    }
    response
}

/// Where the pictures go: an MP4 encoder on the desktop, MediaRecorder in a browser.
#[cfg(not(target_arch = "wasm32"))]
pub(super) mod sink {
    use super::Finished;
    use crate::video::{Format, Picture, Video};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel};

    /// Pictures waiting for the encoder; more are dropped, and the last one shows longer.
    const QUEUE: usize = 8;

    enum Message {
        Picture(Picture, f64),
        Finish(f64),
        Abort,
    }

    pub(in crate::gui) struct Sink {
        pictures: SyncSender<Message>,
        done: Receiver<Finished>,
        dropped: Arc<AtomicU64>,
    }

    impl Sink {
        /// Starts an encoder for `format` writing into a scratch file named after `name`.
        pub(in crate::gui) fn start(format: Format, name: &str) -> Result<Self, String> {
            let stamp = web_time::SystemTime::now()
                .duration_since(web_time::UNIX_EPOCH)
                .map_or(0, |time| time.as_millis());
            let folder = std::env::temp_dir();
            let scratch = folder.join(format!("amazeing-{stamp}.samples"));
            let file = folder.join(format!("{name}-{stamp}.mp4"));
            let mut video = Video::new(format, &scratch)?;
            let (pictures, inbox) = sync_channel(QUEUE);
            let (finished, done) = sync_channel(1);
            let dropped = Arc::new(AtomicU64::new(0));
            let skipped = dropped.clone();
            std::thread::spawn(move || {
                let mut failure = None;
                for message in inbox {
                    match message {
                        Message::Picture(picture, time) => {
                            if failure.is_none() {
                                match video.add(picture, time) {
                                    Ok(true) => {}
                                    Ok(false) => {
                                        skipped.fetch_add(1, Ordering::Relaxed);
                                    }
                                    Err(error) => failure = Some(error),
                                }
                            }
                        }
                        Message::Finish(time) => {
                            let result = match failure.take() {
                                Some(error) => {
                                    video.abort();
                                    Err(error)
                                }
                                None => video.finish(time, &file).map(|()| file),
                            };
                            let _ = finished.send(result);
                            return;
                        }
                        Message::Abort => {
                            video.abort();
                            return;
                        }
                    }
                }
                video.abort();
            });
            Ok(Self { pictures, done, dropped })
        }

        pub(in crate::gui) fn add(&mut self, picture: Picture, time: f64) {
            if self.pictures.try_send(Message::Picture(picture, time)).is_err() {
                self.dropped.fetch_add(1, Ordering::Relaxed);
            }
        }

        pub(in crate::gui) fn finish(&mut self, time: f64) {
            let _ = self.pictures.send(Message::Finish(time));
        }

        pub(in crate::gui) fn abort(self) {
            let _ = self.pictures.send(Message::Abort);
        }

        /// The finished file, once the encoder is done.
        pub(in crate::gui) fn finished(&mut self) -> Option<Finished> {
            match self.done.try_recv() {
                Ok(result) => Some(result),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => Some(Err(crate::gui::text::encoder_stopped().to_owned())),
            }
        }

        /// The encoder leaves paused time out by its clock, so it needs no word of a pause.
        pub(in crate::gui) fn set_paused(&mut self, _paused: bool) {}

        /// How many pictures the encoder could not keep up with.
        pub(in crate::gui) fn dropped(&self) -> u64 {
            self.dropped.load(Ordering::Relaxed)
        }
    }

    /// Moves the finished video to where the user chose, copying when a rename cannot.
    pub(in crate::gui) fn keep(from: &std::path::Path, to: &std::path::Path) -> Result<(), String> {
        if std::fs::rename(from, to).is_ok() {
            return Ok(());
        }
        let copied = std::fs::copy(from, to).map(|_| ());
        let _ = std::fs::remove_file(from);
        copied.map_err(|error| crate::gui::text::could_not_save_video(&error))
    }
}

/// Where the pictures go in a browser: the page's canvas is copied onto a hidden canvas that
/// MediaRecorder records. The browser copies it on the graphics card, right after each frame is
/// painted and before it is shown, so no frame is read back into the app.
#[cfg(target_arch = "wasm32")]
pub(super) mod sink {
    use super::Finished;
    use crate::video::Format;
    use eframe::egui::Rect;
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};

    pub(in crate::gui) struct Sink {
        output: web_sys::HtmlCanvasElement,
        drawing: web_sys::CanvasRenderingContext2d,
        /// The canvas the app paints into.
        page: web_sys::HtmlCanvasElement,
        recorder: web_sys::MediaRecorder,
        paused: bool,
        format: Format,
        name: String,
        extension: &'static str,
        done: Rc<RefCell<Option<Finished>>>,
        _on_data: Closure<dyn FnMut(web_sys::BlobEvent)>,
        _on_stop: Closure<dyn FnMut()>,
    }

    fn context(canvas: &web_sys::HtmlCanvasElement) -> Result<web_sys::CanvasRenderingContext2d, JsValue> {
        canvas
            .get_context("2d")?
            .ok_or(JsValue::NULL)?
            .dyn_into::<web_sys::CanvasRenderingContext2d>()
            .map_err(JsValue::from)
    }

    impl Sink {
        pub(in crate::gui) fn start(format: Format, name: &str) -> Result<Self, String> {
            let start = || -> Result<Self, JsValue> {
                let document = web_sys::window().and_then(|w| w.document()).ok_or(JsValue::NULL)?;
                let output = document.create_element("canvas")?.dyn_into::<web_sys::HtmlCanvasElement>()?;
                output.set_width(format.width as u32);
                output.set_height(format.height as u32);
                // Off the page but in it, since some browsers do not record a canvas outside it.
                output.set_attribute("style", "position:fixed;left:-100000px;top:0;pointer-events:none")?;
                document.body().ok_or(JsValue::NULL)?.append_child(&output)?;
                let drawing = context(&output)?;
                let [_, r, g, b] = format.background.to_be_bytes();
                drawing.set_fill_style_str(&format!("rgb({r},{g},{b})"));
                drawing.fill_rect(0.0, 0.0, format.width as f64, format.height as f64);
                let app_canvas = document
                    .get_element_by_id("amazeing")
                    .ok_or(JsValue::NULL)?
                    .dyn_into::<web_sys::HtmlCanvasElement>()?;

                let stream = output.capture_stream_with_frame_request_rate(f64::from(format.fps))?;
                let (mime, extension) = ["video/mp4;codecs=avc1", "video/mp4", "video/webm;codecs=vp9", "video/webm"]
                    .into_iter()
                    .find(|mime| web_sys::MediaRecorder::is_type_supported(mime))
                    .map(|mime| (mime, if mime.starts_with("video/mp4") { "mp4" } else { "webm" }))
                    .ok_or(JsValue::from_str(crate::gui::text::browser_cannot_record()))?;
                let options = web_sys::MediaRecorderOptions::new();
                options.set_mime_type(mime);
                options.set_video_bits_per_second(format.bit_rate());
                let recorder =
                    web_sys::MediaRecorder::new_with_media_stream_and_media_recorder_options(&stream, &options)?;

                let chunks: Rc<RefCell<Vec<web_sys::Blob>>> = Rc::default();
                let done: Rc<RefCell<Option<Finished>>> = Rc::default();
                let kept = chunks.clone();
                let on_data = Closure::<dyn FnMut(web_sys::BlobEvent)>::new(move |event: web_sys::BlobEvent| {
                    if let Some(blob) = event.data() {
                        kept.borrow_mut().push(blob);
                    }
                });
                recorder.set_ondataavailable(Some(on_data.as_ref().unchecked_ref()));
                let finished = done.clone();
                let (file, kind, page) = (format!("{name}.{extension}"), mime.to_owned(), output.clone());
                let on_stop = Closure::<dyn FnMut()>::new(move || {
                    let parts = js_sys::Array::new();
                    for blob in chunks.borrow().iter() {
                        parts.push(blob);
                    }
                    let bag = web_sys::BlobPropertyBag::new();
                    bag.set_type(&kind);
                    let result = web_sys::Blob::new_with_blob_sequence_and_options(&parts, &bag)
                        .map_err(|error| format!("{error:?}"))
                        .and_then(|blob| crate::web::download_blob(&file, &blob))
                        .map(|()| PathBuf::from(&file));
                    page.remove();
                    *finished.borrow_mut() = Some(result);
                });
                recorder.set_onstop(Some(on_stop.as_ref().unchecked_ref()));
                recorder.start()?;
                Ok(Self {
                    output,
                    drawing,
                    page: app_canvas,
                    paused: false,
                    recorder,
                    format,
                    name: name.to_owned(),
                    extension,
                    done,
                    _on_data: on_data,
                    _on_stop: on_stop,
                })
            };
            start().map_err(|error| crate::gui::text::could_not_start_recording(&error))
        }

        /// Copies `seen`, the part of the recorded `area` on the canvas (both in points), into the
        /// video once this frame has been painted.
        pub(in crate::gui) fn draw_page(&self, area: Rect, seen: Rect, pixels_per_point: f32) {
            let (w, h) = (self.format.width as f64, self.format.height as f64);
            let ppp = f64::from(pixels_per_point);
            let (area_w, area_h) = (f64::from(area.width()) * ppp, f64::from(area.height()) * ppp);
            let scale = (w / area_w).min(h / area_h);
            let left = (w - area_w * scale) / 2.0 + f64::from(seen.left() - area.left()) * ppp * scale;
            let top = (h - area_h * scale) / 2.0 + f64::from(seen.top() - area.top()) * ppp * scale;
            let source = [
                f64::from(seen.left()) * ppp,
                f64::from(seen.top()) * ppp,
                f64::from(seen.width()) * ppp,
                f64::from(seen.height()) * ppp,
            ];
            let (drawing, page) = (self.drawing.clone(), self.page.clone());
            // A microtask runs as soon as the frame's paint returns, while the frame is still there.
            let copy = Closure::once_into_js(move || {
                drawing.fill_rect(0.0, 0.0, w, h);
                drawing.set_image_smoothing_enabled(true);
                let _ = drawing.draw_image_with_html_canvas_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                    &page,
                    source[0],
                    source[1],
                    source[2],
                    source[3],
                    left,
                    top,
                    source[2] * scale,
                    source[3] * scale,
                );
            });
            if let Some(window) = web_sys::window() {
                window.queue_microtask(copy.unchecked_ref());
            }
        }

        /// Pauses or resumes the video, so a paused run leaves no frozen stretch.
        pub(in crate::gui) fn set_paused(&mut self, paused: bool) {
            if paused != self.paused {
                self.paused = paused;
                let _ = if paused { self.recorder.pause() } else { self.recorder.resume() };
            }
        }

        pub(in crate::gui) fn finish(&mut self, _time: f64) {
            let _ = self.recorder.stop();
        }

        pub(in crate::gui) fn abort(self) {
            self.recorder.set_onstop(None);
            let _ = self.recorder.stop();
            self.output.remove();
        }

        pub(in crate::gui) fn finished(&mut self) -> Option<Finished> {
            self.done.borrow_mut().take()
        }

        pub(in crate::gui) fn dropped(&self) -> u64 {
            0
        }

        /// The name the download gets.
        #[allow(dead_code)]
        pub(in crate::gui) fn file(&self) -> String {
            format!("{}.{}", self.name, self.extension)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2};

    fn recorder(lead_in: f32, end_pause: f32) -> Recorder {
        let mut recorder = Recorder::new(VideoSettings {
            fps: 30,
            lead_in,
            end_pause,
            ..VideoSettings::default()
        });
        recorder.on = true;
        recorder
    }

    /// Steps the recorder through `seconds` in frames of a sixtieth, telling what it asked for.
    fn run(recorder: &mut Recorder, seconds: f64, running: bool, paused: bool) -> Vec<Step> {
        (0..(seconds * 60.0).round() as usize)
            .map(|_| recorder.step(1.0 / 60.0, running, paused))
            .collect()
    }

    #[test]
    fn a_recording_holds_the_run_through_the_lead_in_then_follows_it_to_the_end_pause() {
        let mut recorder = recorder(2.0, 1.0);
        assert!(!recorder.starts(false));
        assert!(recorder.starts(true), "a run that starts is recorded");
        assert!(!recorder.starts(true), "only once");
        recorder.phase = Phase::LeadIn(2.0);

        let steps = run(&mut recorder, 1.9, true, true);
        assert!(steps.iter().all(|step| step.hold && !step.release));
        assert!(recorder.is_recording());
        let steps = run(&mut recorder, 0.2, true, true);
        assert_eq!(steps.iter().filter(|step| step.release).count(), 1, "the run is let go once");
        assert_eq!(recorder.phase(), Phase::Recording);

        // Paused by the user: no frames and no time.
        let clock = recorder.clock();
        assert!(run(&mut recorder, 1.0, true, true).iter().all(|step| !step.capture));
        assert_eq!(recorder.clock(), clock);
        // Playing: one capture per video frame, at 30 a second.
        let captures = run(&mut recorder, 1.0, true, false).iter().filter(|step| step.capture).count();
        assert!((29..=31).contains(&captures), "{captures}");

        run(&mut recorder, 1.0 / 60.0, false, false);
        assert!(matches!(recorder.phase(), Phase::Tail(_)), "the end pause follows the run");
        let steps = run(&mut recorder, 0.9, false, false);
        assert!(steps.iter().all(|step| !step.finish), "not before the end pause is over");
        let steps = run(&mut recorder, 0.2, false, false);
        assert!(steps.iter().any(|step| step.finish), "and then it stops by itself");
        recorder.finish();
        assert_eq!(recorder.phase(), Phase::Idle);
    }

    #[test]
    fn pauses_of_nothing_skip_their_part() {
        let mut recorder = recorder(0.0, 0.0);
        recorder.phase = Phase::Recording;
        let step = recorder.step(1.0 / 60.0, false, false);
        assert!(step.finish, "no end pause stops at the run's last frame");
    }

    #[test]
    fn an_off_recorder_records_nothing_and_finishing_in_the_lead_in_saves_nothing() {
        let mut recorder = recorder(2.0, 2.0);
        recorder.on = false;
        assert!(!recorder.starts(true));
        recorder.on = true;
        recorder.phase = Phase::LeadIn(2.0);
        recorder.finish();
        assert_eq!(recorder.phase(), Phase::Idle, "nothing captured, nothing to save");
    }

    #[test]
    fn settings_from_older_defaults_give_way_to_the_current_ones() {
        let old = VideoSettings {
            fps: 30,
            version: 0,
            ..VideoSettings::default()
        };
        assert_eq!(old.checked(), VideoSettings::default());
        let kept = VideoSettings {
            fps: 30,
            ..VideoSettings::default()
        };
        assert_eq!(kept.checked().fps, 30);
    }

    #[test]
    fn frames_have_the_shape_and_lines_asked_for() {
        let mut settings = VideoSettings {
            shape: Shape::Landscape,
            ..VideoSettings::default()
        };
        let area = vec2(1000.0, 1000.0);
        assert_eq!(settings.frame_size(area), (1920, 1080));
        settings.shape = Shape::Portrait;
        assert_eq!(settings.frame_size(area), (1080, 1920));
        settings.resolution = Resolution::P2160;
        settings.shape = Shape::Landscape;
        assert_eq!(settings.frame_size(area), (3840, 2160));
        assert!(settings.enlargement(area) > SOFT_ENLARGEMENT, "4K from 1000 pixels is soft");
        settings.shape = Shape::Area;
        settings.resolution = Resolution::P1080;
        assert_eq!(settings.frame_size(vec2(301.0, 151.0)), (1920, 964));
        settings.resolution = Resolution::Canvas;
        assert_eq!(settings.frame_size(vec2(301.0, 151.0)), (302, 152), "even sides");
    }

    #[test]
    fn the_maze_area_has_a_margin_and_the_picture_keeps_what_is_off_the_canvas_as_background() {
        let mut settings = VideoSettings {
            margin: 0.0,
            ..VideoSettings::default()
        };
        let canvas = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 50.0));
        let maze = Rect::from_min_max(pos2(10.0, 10.0), pos2(110.0, 40.0));
        assert_eq!(area(&settings, canvas, Some(maze)), maze, "no margin is the maze itself");
        settings.margin = 0.1;
        let area = area(&settings, canvas, Some(maze));
        assert_eq!(area, maze.expand(3.0), "a tenth of the shorter side");
        let mut canvas_only = settings;
        canvas_only.area = Area::Canvas;
        assert_eq!(super::area(&canvas_only, canvas, Some(maze)), canvas);

        let shot = vec![Color32::RED; 100 * 50];
        let picture = picture(&shot, [100, 50], area, canvas, 1.0).unwrap();
        assert_eq!((picture.width, picture.height), (93, 36), "cut at the canvas's right edge");
        assert_eq!(picture.offset, (0.0, 0.0));
        assert_eq!(picture.area, (106.0, 36.0));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn the_encoder_thread_turns_pictures_into_a_video_and_aborting_leaves_nothing() {
        let mut recorder = recorder(0.0, 0.0);
        let format = recorder.format(vec2(64.0, 36.0), 0x203040);
        recorder.begin(sink::Sink::start(format, "test-video").unwrap());
        for n in 0..10 {
            let picture = Picture {
                pixels: [n * 20, 100, 200, 255].repeat(32 * 18),
                width: 32,
                height: 18,
                offset: (0.0, 0.0),
                area: (32.0, 18.0),
            };
            recorder.send(picture, f64::from(n) / 10.0);
        }
        recorder.step(1.0, true, false);
        recorder.finish();
        assert_eq!(recorder.phase(), Phase::Finishing);
        let start = std::time::Instant::now();
        let done = loop {
            if let Some(done) = recorder.finished() {
                break done;
            }
            assert!(start.elapsed().as_secs() < 30, "the video was never finished");
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        let file = done.unwrap();
        assert!(file.file_name().unwrap().to_string_lossy().starts_with("test-video"));
        let bytes = std::fs::read(&file).unwrap();
        assert_eq!(&bytes[4..8], b"ftyp");
        let target = file.with_extension("kept.mp4");
        sink::keep(&file, &target).unwrap();
        assert!(!file.exists() && target.exists());
        std::fs::remove_file(target).unwrap();
        assert_eq!(recorder.phase(), Phase::Idle);

        recorder.begin(sink::Sink::start(format, "aborted").unwrap());
        recorder.abort();
        assert_eq!(recorder.phase(), Phase::Idle);
        assert!(recorder.finished().is_none());
    }

    #[test]
    fn names_are_plain_words() {
        assert_eq!(file_name("Solve A* (Manhattan) Square 21x21"), "solve-astar-manhattan-square-21x21");
        assert_eq!(file_name(" — "), "amazeing");
    }

    #[test]
    fn every_theme_gets_a_border_that_stands_out() {
        for (name, scheme) in crate::gui::themes::all() {
            let panel = if scheme.is_light() {
                Color32::from_gray(248)
            } else {
                Color32::from_gray(27)
            };
            let colour = border_colour(scheme, panel);
            assert!(contrast(colour, panel) >= 3.0, "{name}");
        }
    }
}
