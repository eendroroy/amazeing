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
pub(super) type Finished = Result<PathBuf, RecordError>;

/// Why a video was not recorded or kept; worded in `gui/errors.rs`.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::gui) enum RecordError {
    /// The encoder failed.
    #[cfg(not(target_arch = "wasm32"))]
    Video(crate::video::VideoError),
    /// The finished video could not be moved where the user chose.
    #[cfg(not(target_arch = "wasm32"))]
    Keep(String),
    /// The browser would not start recording.
    #[cfg(target_arch = "wasm32")]
    Start(String),
    /// The browser would not offer the video.
    #[cfg(target_arch = "wasm32")]
    Browser(crate::web::WebError),
}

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
        let starts = self.about_to_start(running);
        self.was_running = running;
        starts
    }

    /// Whether the next frame starts recording, as a run has started since the last one looked.
    pub(super) fn about_to_start(&self, running: bool) -> bool {
        running && !self.was_running && self.on && self.phase == Phase::Idle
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

mod capture;
pub(super) use capture::*;

/// Where the pictures go: an MP4 encoder on the desktop, MediaRecorder in a browser.
#[cfg(not(target_arch = "wasm32"))]
#[path = "sink_native.rs"]
pub(super) mod sink;
#[cfg(target_arch = "wasm32")]
#[path = "sink_web.rs"]
pub(super) mod sink;

#[cfg(test)]
mod tests;
