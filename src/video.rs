//! MP4 videos for YouTube: H.264 at a constant frame rate, BT.709 colours in limited range, a key
//! frame every half second, no edit lists and the index (`moov`) at the front of the file.
//!
//! [`Video`] takes pictures stamped with the time they were drawn and turns them into frames at the
//! frame rate: a picture is shown until the next one, so time in the video is real time. The
//! encoded samples go to a scratch file; [`Video::finish`] writes the playable file.

#[cfg(not(target_arch = "wasm32"))]
use openh264::OpenH264API;
#[cfg(not(target_arch = "wasm32"))]
use openh264::encoder::{
    BitRate, Complexity, Encoder, EncoderConfig, FrameRate, IntraFramePeriod, QpRange, RateControlMode, UsageType,
    VuiConfig,
};
#[cfg(not(target_arch = "wasm32"))]
use openh264::formats::YUVSlices;
#[cfg(not(target_arch = "wasm32"))]
use std::fs::File;
#[cfg(not(target_arch = "wasm32"))]
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, Sender, channel};

/// What went wrong making a video; the window words it in the language shown.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum VideoError {
    /// A frame size the encoder takes not: under 16 or odd.
    Size { width: usize, height: usize },
    /// The scratch file or the video could not be written.
    Write(String),
    /// Finished before any picture came.
    Empty,
    /// A group never came back from the encoders.
    EncoderStopped,
    /// The encoder would not start.
    EncoderStart(String),
    /// The encoder failed on a frame.
    EncoderFailed(String),
}

impl VideoError {
    #[cfg(not(target_arch = "wasm32"))]
    fn write(error: &std::io::Error) -> Self {
        Self::Write(error.to_string())
    }
}

/// Media time units per second: 30 and 60 frames divide it exactly.
#[cfg(not(target_arch = "wasm32"))]
const TIMESCALE: u32 = 90_000;

/// A picture to fit into the video: `pixels` (RGBA, `width` by `height`) is the part of a wider
/// `area` (width, height) that could be captured, with its top-left corner at `offset` in it. The
/// rest of the area is background.
#[derive(Clone)]
pub(crate) struct Picture {
    pub(crate) pixels: Vec<u8>,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) offset: (f32, f32),
    pub(crate) area: (f32, f32),
}

/// The video's frame size, frame rate and background.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Format {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) fps: u32,
    /// Fills what the picture leaves of the frame, as 0xRRGGBB.
    pub(crate) background: u32,
    /// How many times YouTube's recommended bit rate to use.
    pub(crate) quality: f32,
}

impl Format {
    /// YouTube's recommended bit rate for this size and frame rate, times the quality, in bits
    /// per second.
    pub(crate) fn bit_rate(&self) -> u32 {
        let lines = self.width.min(self.height);
        let standard: f32 = match lines {
            0..=720 => 5.0,
            721..=1080 => 8.0,
            1081..=1440 => 16.0,
            _ => 40.0,
        };
        let rate = if self.fps > 30 { standard * 1.5 } else { standard };
        (rate * self.quality.clamp(0.25, 4.0) * 1_000_000.0) as u32
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// An MP4 being written.
///
/// Frames come in closed groups of half a second, each starting with a key frame and needing no
/// other group, so the groups are encoded side by side on several threads, each with its own
/// encoder, and written in order.
pub(crate) struct Video {
    format: Format,
    /// Frames per group.
    group: u64,
    workers: Vec<Sender<Job>>,
    threads: Vec<std::thread::JoinHandle<()>>,
    encoded: Receiver<Result<Group, VideoError>>,
    /// Groups encoded ahead of the next one to write.
    waiting: std::collections::BTreeMap<u64, Group>,
    next: u64,
    /// Encoded samples, one after another, waiting to be put behind the index.
    samples: BufWriter<File>,
    scratch: PathBuf,
    sizes: Vec<u32>,
    keys: Vec<u32>,
    sps: Vec<u8>,
    pps: Vec<u8>,
    /// The picture being shown.
    last: Option<Arc<Picture>>,
    /// Frames handed to the workers.
    frames: u64,
    /// Frames handed out and not yet encoded, to tell when the workers fall behind.
    pending: Arc<AtomicU64>,
    failure: Option<VideoError>,
}

/// Frames for one worker: `count` frames of `picture`, the first of them frame `first` of the video.
#[cfg(not(target_arch = "wasm32"))]
struct Job {
    picture: Arc<Picture>,
    first: u64,
    count: u64,
    /// Whether this ends its group.
    end: bool,
}

/// An encoded group of frames.
#[cfg(not(target_arch = "wasm32"))]
struct Group {
    index: u64,
    samples: Vec<Vec<u8>>,
    sps: Vec<u8>,
    pps: Vec<u8>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Video {
    /// Starts a video whose samples go to `scratch` until it is finished.
    pub(crate) fn new(format: Format, scratch: &Path) -> Result<Self, VideoError> {
        if format.width < 16 || format.height < 16 || format.width % 2 == 1 || format.height % 2 == 1 {
            return Err(VideoError::Size {
                width: format.width,
                height: format.height,
            });
        }
        let count = std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(2).clamp(1, 6));
        let (done, encoded) = channel();
        let pending = Arc::new(AtomicU64::new(0));
        let mut workers = vec![];
        let mut threads = vec![];
        for _ in 0..count {
            // An encoder that cannot start is reported now rather than after the run.
            let encoder = encoder(&format)?;
            let (jobs, inbox) = channel();
            let (done, pending) = (done.clone(), pending.clone());
            threads.push(std::thread::spawn(move || work(format, encoder, &inbox, &done, &pending)));
            workers.push(jobs);
        }
        let samples = File::create(scratch).map_err(|error| VideoError::write(&error))?;
        Ok(Self {
            format,
            group: u64::from(format.fps.div_ceil(2)),
            workers,
            threads,
            encoded,
            waiting: std::collections::BTreeMap::new(),
            next: 0,
            samples: BufWriter::new(samples),
            scratch: scratch.to_owned(),
            sizes: vec![],
            keys: vec![],
            sps: vec![],
            pps: vec![],
            last: None,
            frames: 0,
            pending,
            failure: None,
        })
    }

    /// Adds `picture`, drawn at `time` seconds into the recording. Frames due before then show
    /// the picture before it. When the encoders fall behind, the picture is skipped and the one
    /// before shows longer.
    pub(crate) fn add(&mut self, picture: Picture, time: f64) -> Result<bool, VideoError> {
        self.catch_up(time);
        self.collect(false)?;
        let behind = self.pending.load(Ordering::Relaxed) > self.group * self.workers.len() as u64 * 2;
        if behind && self.last.is_some() {
            return Ok(false);
        }
        self.last = Some(Arc::new(picture));
        Ok(true)
    }

    /// Shows the last picture until `time`, then writes the MP4 to `path`.
    pub(crate) fn finish(mut self, time: f64, path: &Path) -> Result<(), VideoError> {
        if self.last.is_none() {
            self.abort();
            return Err(VideoError::Empty);
        }
        self.catch_up(time);
        if self.frames == 0 {
            let end = self.frames.max(1) as f64 / f64::from(self.format.fps);
            self.catch_up(end);
        }
        // The last group ends wherever the video does.
        if !self.frames.is_multiple_of(self.group)
            && let Some(picture) = self.last.clone()
        {
            self.send(picture, self.frames, 0, true);
        }
        let groups = self.frames.div_ceil(self.group);
        self.workers.clear();
        for thread in std::mem::take(&mut self.threads) {
            let _ = thread.join();
        }
        let collected = self
            .collect(true)
            .and_then(|()| (self.next >= groups).then_some(()).ok_or(VideoError::EncoderStopped));
        let written = collected.and_then(|()| {
            self.samples
                .flush()
                .and_then(|()| self.write(path))
                .map_err(|error| VideoError::write(&error))
        });
        let _ = std::fs::remove_file(&self.scratch);
        written
    }

    /// Throws the video away.
    pub(crate) fn abort(mut self) {
        self.workers.clear();
        for thread in std::mem::take(&mut self.threads) {
            let _ = thread.join();
        }
        let _ = std::fs::remove_file(&self.scratch);
    }

    /// Hands out the last picture for every frame whose time has come before `time`.
    fn catch_up(&mut self, time: f64) {
        let Some(picture) = self.last.clone() else { return };
        let fps = f64::from(self.format.fps);
        let due = (time * fps - 1e-9).ceil().max(0.0) as u64;
        while self.frames < due {
            let left_in_group = self.group - self.frames % self.group;
            let count = left_in_group.min(due - self.frames);
            let end = count == left_in_group;
            self.send(picture.clone(), self.frames, count, end);
            self.frames += count;
        }
    }

    fn send(&mut self, picture: Arc<Picture>, first: u64, count: u64, end: bool) {
        let worker = ((first / self.group) % self.workers.len() as u64) as usize;
        self.pending.fetch_add(count, Ordering::Relaxed);
        let _ = self.workers[worker].send(Job { picture, first, count, end });
    }

    /// Writes the groups that are ready, in order; with `all`, waits for every one.
    fn collect(&mut self, all: bool) -> Result<(), VideoError> {
        loop {
            let group = if all { self.encoded.recv().ok() } else { self.encoded.try_recv().ok() };
            match group {
                Some(Ok(group)) => {
                    self.waiting.insert(group.index, group);
                }
                Some(Err(error)) => self.failure = Some(error),
                None => break,
            }
            while let Some(group) = self.waiting.remove(&self.next) {
                self.write_group(group)?;
            }
        }
        while let Some(group) = self.waiting.remove(&self.next) {
            self.write_group(group)?;
        }
        self.failure.take().map_or(Ok(()), Err)
    }

    fn write_group(&mut self, group: Group) -> Result<(), VideoError> {
        if self.sps.is_empty() {
            (self.sps, self.pps) = (group.sps, group.pps);
        }
        self.keys.push(self.sizes.len() as u32 + 1);
        for sample in group.samples {
            self.samples.write_all(&sample).map_err(|error| VideoError::write(&error))?;
            self.sizes.push(sample.len() as u32);
        }
        self.next += 1;
        Ok(())
    }

    /// Writes `ftyp`, the index, then the samples from the scratch file.
    fn write(&self, path: &Path) -> std::io::Result<()> {
        let data: u64 = self.sizes.iter().map(|&size| u64::from(size)).sum();
        let ftyp = boxed(b"ftyp", &[b"isom".as_slice(), &512u32.to_be_bytes(), b"isomiso2avc1mp41"].concat());
        // The index's size does not depend on where the samples start, so measure it first.
        let large = data + 16 > u64::from(u32::MAX);
        let header = if large { 16 } else { 8 };
        let measure = self.moov(0).len() as u64;
        let start = ftyp.len() as u64 + measure + header;
        let moov = self.moov(start);
        let mut out = BufWriter::new(File::create(path)?);
        out.write_all(&ftyp)?;
        out.write_all(&moov)?;
        if large {
            out.write_all(&1u32.to_be_bytes())?;
            out.write_all(b"mdat")?;
            out.write_all(&(data + 16).to_be_bytes())?;
        } else {
            out.write_all(&((data + 8) as u32).to_be_bytes())?;
            out.write_all(b"mdat")?;
        }
        let mut samples = File::open(&self.scratch)?;
        samples.seek(SeekFrom::Start(0))?;
        let mut buffer = vec![0; 1 << 20];
        loop {
            let read = samples.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            out.write_all(&buffer[..read])?;
        }
        out.flush()
    }

    /// The `moov` box, with the samples in one chunk starting at byte `start` of the file.
    fn moov(&self, start: u64) -> Vec<u8> {
        let delta = TIMESCALE / self.format.fps;
        let duration = self.frames * u64::from(delta);
        let movie_duration = (duration * 1000 / u64::from(TIMESCALE)) as u32;
        let trak = boxed(b"trak", &[self.tkhd(movie_duration), self.mdia(duration, delta, start)].concat());
        boxed(b"moov", &[mvhd(movie_duration), trak].concat())
    }

    /// The track header: its length and the picture's size.
    fn tkhd(&self, movie_duration: u32) -> Vec<u8> {
        let (width, height) = (self.format.width as u32, self.format.height as u32);
        let mut tkhd = vec![0, 0, 0, 3];
        tkhd.extend([0u8; 8]);
        tkhd.extend(1u32.to_be_bytes());
        tkhd.extend([0u8; 4]);
        tkhd.extend(movie_duration.to_be_bytes());
        tkhd.extend([0u8; 8]);
        tkhd.extend([0u8; 8]);
        tkhd.extend(MATRIX.iter().flat_map(|value| value.to_be_bytes()));
        tkhd.extend((width << 16).to_be_bytes());
        tkhd.extend((height << 16).to_be_bytes());
        boxed(b"tkhd", &tkhd)
    }

    /// The media box: its header, its handler, and the sample tables.
    fn mdia(&self, duration: u64, delta: u32, start: u64) -> Vec<u8> {
        let mut mdhd = vec![0; 4];
        mdhd.extend([0u8; 8]);
        mdhd.extend(TIMESCALE.to_be_bytes());
        mdhd.extend((duration as u32).to_be_bytes());
        mdhd.extend(0x55c4u16.to_be_bytes());
        mdhd.extend([0u8; 2]);

        let mut hdlr = vec![0; 4];
        hdlr.extend([0u8; 4]);
        hdlr.extend(b"vide");
        hdlr.extend([0u8; 12]);
        hdlr.extend(b"VideoHandler\0");

        let vmhd = boxed(b"vmhd", &[0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0]);
        let url = boxed(b"url ", &[0, 0, 0, 1]);
        let dref = boxed(b"dref", &[&[0u8, 0, 0, 0, 0, 0, 0, 1][..], &url].concat());
        let dinf = boxed(b"dinf", &dref);
        let minf = boxed(b"minf", &[vmhd, dinf, self.stbl(delta, start)].concat());
        boxed(b"mdia", &[boxed(b"mdhd", &mdhd), boxed(b"hdlr", &hdlr), minf].concat())
    }

    /// The sample description: H.264 with its parameter sets, BT.709 colours and square pixels.
    fn stsd(&self) -> Vec<u8> {
        let (width, height) = (self.format.width as u32, self.format.height as u32);
        let mut avcc = vec![1, self.sps.get(1).copied().unwrap_or(66), self.sps.get(2).copied().unwrap_or(0)];
        avcc.push(self.sps.get(3).copied().unwrap_or(31));
        avcc.extend([0xff, 0xe1]);
        avcc.extend((self.sps.len() as u16).to_be_bytes());
        avcc.extend(&self.sps);
        avcc.push(1);
        avcc.extend((self.pps.len() as u16).to_be_bytes());
        avcc.extend(&self.pps);
        // BT.709 primaries, transfer and matrix, limited range.
        let colr = boxed(b"colr", &[b"nclx".as_slice(), &[0, 1, 0, 1, 0, 1, 0]].concat());
        let pasp = boxed(b"pasp", &[0, 0, 0, 1, 0, 0, 0, 1]);

        let mut avc1 = vec![0u8; 6];
        avc1.extend(1u16.to_be_bytes());
        avc1.extend([0u8; 16]);
        avc1.extend((width as u16).to_be_bytes());
        avc1.extend((height as u16).to_be_bytes());
        avc1.extend(0x0048_0000u32.to_be_bytes());
        avc1.extend(0x0048_0000u32.to_be_bytes());
        avc1.extend([0u8; 4]);
        avc1.extend(1u16.to_be_bytes());
        avc1.extend([0u8; 32]);
        avc1.extend(0x0018u16.to_be_bytes());
        avc1.extend((-1i16).to_be_bytes());
        avc1.extend(boxed(b"avcC", &avcc));
        avc1.extend(colr);
        avc1.extend(pasp);
        boxed(b"stsd", &[&[0u8, 0, 0, 0, 0, 0, 0, 1][..], &boxed(b"avc1", &avc1)].concat())
    }

    /// The sample tables: one rate, the key frames, one chunk, each sample's size and where the chunk starts.
    fn stbl(&self, delta: u32, start: u64) -> Vec<u8> {
        let mut stts = vec![0, 0, 0, 0];
        stts.extend(1u32.to_be_bytes());
        stts.extend((self.frames as u32).to_be_bytes());
        stts.extend(delta.to_be_bytes());

        let mut stss = vec![0, 0, 0, 0];
        stss.extend((self.keys.len() as u32).to_be_bytes());
        self.keys.iter().for_each(|key| stss.extend(key.to_be_bytes()));

        let mut stsc = vec![0, 0, 0, 0];
        stsc.extend(1u32.to_be_bytes());
        stsc.extend(1u32.to_be_bytes());
        stsc.extend((self.frames as u32).to_be_bytes());
        stsc.extend(1u32.to_be_bytes());

        let mut stsz = vec![0, 0, 0, 0];
        stsz.extend(0u32.to_be_bytes());
        stsz.extend((self.sizes.len() as u32).to_be_bytes());
        self.sizes.iter().for_each(|size| stsz.extend(size.to_be_bytes()));

        let offsets = if start > u64::from(u32::MAX) {
            boxed(b"co64", &[&[0u8, 0, 0, 0, 0, 0, 0, 1][..], &start.to_be_bytes()].concat())
        } else {
            boxed(b"stco", &[&[0u8, 0, 0, 0, 0, 0, 0, 1][..], &(start as u32).to_be_bytes()].concat())
        };
        boxed(
            b"stbl",
            &[
                self.stsd(),
                boxed(b"stts", &stts),
                boxed(b"stss", &stss),
                boxed(b"stsc", &stsc),
                boxed(b"stsz", &stsz),
                offsets,
            ]
            .concat(),
        )
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// An encoder for `format`, starting each group with a key frame when asked.
fn encoder(format: &Format) -> Result<Encoder, VideoError> {
    let config = EncoderConfig::new()
        .usage_type(UsageType::CameraVideoRealTime)
        .bitrate(BitRate::from_bps(format.bit_rate()))
        .max_frame_rate(FrameRate::from_hz(format.fps as f32))
        .rate_control_mode(RateControlMode::Bitrate)
        .skip_frames(false)
        .adaptive_quantization(false)
        .background_detection(false)
        .scene_change_detect(false)
        .complexity(Complexity::Low)
        .vui(VuiConfig::bt709())
        .qp(QpRange::new(0, 32))
        .intra_frame_period(IntraFramePeriod::from_num_frames(0));
    Encoder::with_api_config(OpenH264API::from_source(), config)
        .map_err(|error| VideoError::EncoderStart(error.to_string()))
}

#[cfg(not(target_arch = "wasm32"))]
/// A worker: fits, converts and encodes the frames it is given, sending each group when it ends.
fn work(
    format: Format,
    mut encoder: Encoder,
    jobs: &Receiver<Job>,
    done: &Sender<Result<Group, VideoError>>,
    pending: &AtomicU64,
) {
    let (width, height) = (format.width, format.height);
    let mut yuv = vec![0; width * height * 3 / 2];
    let mut current: Option<Group> = None;
    let mut sps_pps = (vec![], vec![]);
    // The picture last converted: a window that did not change hands over the same one again.
    let mut converted: Option<Arc<Picture>> = None;
    for job in jobs {
        let index = job.first / u64::from(format.fps.div_ceil(2));
        let group = current.get_or_insert_with(|| Group {
            index,
            samples: vec![],
            sps: vec![],
            pps: vec![],
        });
        if job.count > 0 {
            if !converted.as_ref().is_some_and(|last| same(last, &job.picture)) {
                bt709(&fit(&job.picture, &format), width, height, &mut yuv);
                converted = Some(job.picture.clone());
            }
            let (y, uv) = yuv.split_at(width * height);
            let (u, v) = uv.split_at(width * height / 4);
            let slices = YUVSlices::new((y, u, v), (width, height), (width, width / 2, width / 2));
            for n in 0..job.count {
                if group.samples.is_empty() && n == 0 {
                    encoder.force_intra_frame();
                }
                let bytes = match encoder.encode(&slices) {
                    Ok(stream) => stream.to_vec(),
                    Err(error) => {
                        let _ = done.send(Err(VideoError::EncoderFailed(error.to_string())));
                        return;
                    }
                };
                let mut sample = vec![];
                for unit in nal_units(&bytes) {
                    match unit.first().map(|byte| byte & 0x1f) {
                        Some(7) => sps_pps.0 = unit.to_vec(),
                        Some(8) => sps_pps.1 = unit.to_vec(),
                        Some(_) => {
                            sample.extend_from_slice(&(unit.len() as u32).to_be_bytes());
                            sample.extend_from_slice(unit);
                        }
                        None => {}
                    }
                }
                group.samples.push(sample);
                pending.fetch_sub(1, Ordering::Relaxed);
            }
        }
        if job.end
            && let Some(mut finished) = current.take()
        {
            (finished.sps, finished.pps) = sps_pps.clone();
            let _ = done.send(Ok(finished));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Whether two pictures would make the same frame.
fn same(a: &Arc<Picture>, b: &Arc<Picture>) -> bool {
    Arc::ptr_eq(a, b)
        || (a.width == b.width
            && a.height == b.height
            && a.offset == b.offset
            && a.area == b.area
            && a.pixels == b.pixels)
}

#[cfg(not(target_arch = "wasm32"))]
/// The identity transform, as `mvhd` and `tkhd` store it.
const MATRIX: [u32; 9] = [0x0001_0000, 0, 0, 0, 0x0001_0000, 0, 0, 0, 0x4000_0000];

#[cfg(not(target_arch = "wasm32"))]
/// The movie header: its time scale of milliseconds and its length.
fn mvhd(movie_duration: u32) -> Vec<u8> {
    let mut mvhd = vec![0; 4];
    mvhd.extend([0u8; 8]);
    mvhd.extend(1000u32.to_be_bytes());
    mvhd.extend(movie_duration.to_be_bytes());
    mvhd.extend(0x0001_0000u32.to_be_bytes());
    mvhd.extend(0x0100u16.to_be_bytes());
    mvhd.extend([0u8; 10]);
    mvhd.extend(MATRIX.iter().flat_map(|value| value.to_be_bytes()));
    mvhd.extend([0u8; 24]);
    mvhd.extend(2u32.to_be_bytes());
    boxed(b"mvhd", &mvhd)
}

#[cfg(not(target_arch = "wasm32"))]
/// An MP4 box: its size, its kind and its contents.
fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + 8);
    out.extend(((body.len() + 8) as u32).to_be_bytes());
    out.extend(kind);
    out.extend(body);
    out
}

#[cfg(not(target_arch = "wasm32"))]
/// The NAL units of an Annex-B stream, without their start codes.
fn nal_units(bytes: &[u8]) -> Vec<&[u8]> {
    let mut starts = vec![];
    let mut i = 0;
    while i + 3 <= bytes.len() {
        if bytes[i] == 0 && bytes[i + 1] == 0 && bytes[i + 2] == 1 {
            starts.push(i + 3);
            i += 3;
        } else {
            i += 1;
        }
    }
    let mut units = vec![];
    for (n, &start) in starts.iter().enumerate() {
        let mut end = starts.get(n + 1).map_or(bytes.len(), |&next| next - 3);
        // A four-byte start code leaves a zero behind the unit before it.
        while end > start && n + 1 < starts.len() && bytes[end - 1] == 0 {
            end -= 1;
        }
        units.push(&bytes[start..end]);
    }
    units
}

/// Fits `picture` into a frame of `format`, centred on the background and never stretched, as RGB.
pub(crate) fn fit(picture: &Picture, format: &Format) -> Vec<u8> {
    let (width, height) = (format.width, format.height);
    let [_, r, g, b] = format.background.to_be_bytes();
    let mut out: Vec<u8> = [r, g, b].repeat(width * height);
    let (area_w, area_h) = picture.area;
    if area_w <= 0.0 || area_h <= 0.0 || picture.width == 0 || picture.height == 0 {
        return out;
    }
    let scale = (width as f32 / area_w).min(height as f32 / area_h);
    let left = (width as f32 - area_w * scale) / 2.0 + picture.offset.0 * scale;
    let top = (height as f32 - area_h * scale) / 2.0 + picture.offset.1 * scale;
    let x0 = left.round().max(0.0) as usize;
    let y0 = top.round().max(0.0) as usize;
    let x1 = ((left + picture.width as f32 * scale).round().max(0.0) as usize).min(width);
    let y1 = ((top + picture.height as f32 * scale).round().max(0.0) as usize).min(height);
    let (source, sw, sh) = halve_until(picture, scale);
    let scale = scale * picture.width as f32 / sw as f32;
    // Where each output column and row samples the source, with its weight.
    let taps = |from: usize, to: usize, origin: f32, size: usize| -> Vec<(usize, usize, f32)> {
        (from..to)
            .map(|out| {
                let at = ((out as f32 + 0.5 - origin) / scale - 0.5).clamp(0.0, (size - 1) as f32);
                let low = at.floor() as usize;
                (low, (low + 1).min(size - 1), at - low as f32)
            })
            .collect()
    };
    let columns = taps(x0, x1, left, sw);
    let rows = taps(y0, y1, top, sh);
    for (y, &(r0, r1, ry)) in (y0..y1).zip(&rows) {
        for (x, &(c0, c1, cx)) in (x0..x1).zip(&columns) {
            let at = |row: usize, col: usize, channel: usize| f32::from(source[(row * sw + col) * 4 + channel]);
            let pixel = (y * width + x) * 3;
            for channel in 0..3 {
                let top = at(r0, c0, channel) * (1.0 - cx) + at(r0, c1, channel) * cx;
                let bottom = at(r1, c0, channel) * (1.0 - cx) + at(r1, c1, channel) * cx;
                out[pixel + channel] = (top * (1.0 - ry) + bottom * ry).round() as u8;
            }
        }
    }
    out
}

/// Halves the picture, averaging 2 by 2 pixels, while it would shrink to under half: plain
/// sampling would skip whole walls. Returns the pixels and their size.
fn halve_until(picture: &Picture, mut scale: f32) -> (std::borrow::Cow<'_, [u8]>, usize, usize) {
    let (mut pixels, mut w, mut h) =
        (std::borrow::Cow::Borrowed(picture.pixels.as_slice()), picture.width, picture.height);
    while scale < 0.5 && w >= 2 && h >= 2 {
        let (nw, nh) = (w / 2, h / 2);
        let mut next = vec![0u8; nw * nh * 4];
        for y in 0..nh {
            for x in 0..nw {
                for channel in 0..4 {
                    let at = |dy: usize, dx: usize| u16::from(pixels[((2 * y + dy) * w + 2 * x + dx) * 4 + channel]);
                    next[(y * nw + x) * 4 + channel] = ((at(0, 0) + at(0, 1) + at(1, 0) + at(1, 1) + 2) / 4) as u8;
                }
            }
        }
        (pixels, w, h, scale) = (std::borrow::Cow::Owned(next), nw, nh, scale * 2.0);
    }
    (pixels, w, h)
}

#[cfg(not(target_arch = "wasm32"))]
/// Converts RGB to planar YUV 4:2:0 with BT.709 coefficients in limited range (16 to 235).
fn bt709(rgb: &[u8], width: usize, height: usize, yuv: &mut [u8]) {
    let (y_plane, uv) = yuv.split_at_mut(width * height);
    let (u_plane, v_plane) = uv.split_at_mut(width * height / 4);
    let at = |x: usize, y: usize| {
        let i = (y * width + x) * 3;
        (i32::from(rgb[i]), i32::from(rgb[i + 1]), i32::from(rgb[i + 2]))
    };
    for y in 0..height {
        for x in 0..width {
            let (r, g, b) = at(x, y);
            y_plane[y * width + x] = ((11_966 * r + 40_254 * g + 4_064 * b + 32_768) / 65_536 + 16) as u8;
        }
    }
    for y in 0..height / 2 {
        for x in 0..width / 2 {
            let (mut r, mut g, mut b) = (0, 0, 0);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (pr, pg, pb) = at(2 * x + dx, 2 * y + dy);
                (r, g, b) = (r + pr, g + pg, b + pb);
            }
            // The sums are of four pixels, so the coefficients are a quarter of BT.709's.
            u_plane[y * (width / 2) + x] =
                ((-1_650 * r - 5_550 * g + 7_200 * b + 32_768).div_euclid(65_536) + 128) as u8;
            v_plane[y * (width / 2) + x] = ((7_200 * r - 6_540 * g - 660 * b + 32_768).div_euclid(65_536) + 128) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(width: usize, height: usize, rgba: [u8; 4]) -> Picture {
        Picture {
            pixels: rgba.repeat(width * height),
            width,
            height,
            offset: (0.0, 0.0),
            area: (width as f32, height as f32),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// The top-level boxes of an MP4 file, in order, with their sizes.
    fn boxes(bytes: &[u8]) -> Vec<(String, u64)> {
        let mut out = vec![];
        let mut at = 0;
        while at + 8 <= bytes.len() {
            let mut size = u64::from(u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()));
            let kind = String::from_utf8_lossy(&bytes[at + 4..at + 8]).into_owned();
            if size == 1 {
                size = u64::from_be_bytes(bytes[at + 8..at + 16].try_into().unwrap());
            }
            out.push((kind, size));
            at += size as usize;
        }
        out
    }

    #[test]
    fn a_wide_picture_fits_a_tall_frame_centred_on_the_background() {
        let format = Format {
            width: 4,
            height: 8,
            fps: 30,
            background: 0x102030,
            quality: 1.0,
        };
        let frame = fit(&picture(4, 2, [200, 100, 50, 255]), &format);
        let at = |x: usize, y: usize| &frame[(y * 4 + x) * 3..(y * 4 + x) * 3 + 3];
        assert_eq!(at(0, 0), [0x10, 0x20, 0x30], "above the picture");
        assert_eq!(at(1, 3), [200, 100, 50]);
        assert_eq!(at(3, 4), [200, 100, 50]);
        assert_eq!(at(2, 7), [0x10, 0x20, 0x30], "below the picture");

        // Only the captured part of the area is drawn; the rest is background.
        let mut part = picture(2, 2, [9, 9, 9, 255]);
        part.area = (4.0, 2.0);
        part.offset = (2.0, 0.0);
        let frame = fit(&part, &format);
        let at = |x: usize, y: usize| &frame[(y * 4 + x) * 3..(y * 4 + x) * 3 + 3];
        assert_eq!(at(0, 3), [0x10, 0x20, 0x30]);
        assert_eq!(at(3, 3), [9, 9, 9]);
    }

    #[test]
    fn a_large_picture_shrinks_by_averaging() {
        let format = Format {
            width: 4,
            height: 4,
            fps: 30,
            background: 0,
            quality: 1.0,
        };
        // Stripes one pixel wide, shrunk eight times, average out to grey instead of one colour.
        let mut stripes = picture(32, 32, [0, 0, 0, 255]);
        for y in 0..32 {
            for x in (0..32).step_by(2) {
                stripes.pixels[(y * 32 + x) * 4..(y * 32 + x) * 4 + 3].copy_from_slice(&[255, 255, 255]);
            }
        }
        let frame = fit(&stripes, &format);
        assert!(frame.iter().all(|&channel| (120..=135).contains(&channel)), "{frame:?}");
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn colours_convert_to_limited_range() {
        let rgb = [[0u8, 0, 0], [255, 255, 255]].concat().repeat(2);
        let mut yuv = [0; 6];
        bt709(&[rgb.clone(), rgb].concat(), 2, 2, &mut yuv[..]);
        assert_eq!(&yuv[..4], &[16, 235, 16, 235]);
        assert_eq!(&yuv[4..], &[128, 128]);
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_video_has_its_index_first_a_constant_rate_and_the_time_it_was_given() {
        let folder = std::env::temp_dir().join(format!("amazeing-video-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let format = Format {
            width: 64,
            height: 36,
            fps: 30,
            background: 0x000000,
            quality: 1.0,
        };
        let mut video = Video::new(format, &folder.join("samples")).unwrap();
        for (n, colour) in [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]].into_iter().enumerate() {
            video.add(picture(32, 18, colour), n as f64 * 0.5).unwrap();
        }
        let path = folder.join("v.mp4");
        video.finish(2.0, &path).unwrap();
        assert!(!folder.join("samples").exists(), "the scratch file is gone");

        let bytes = std::fs::read(&path).unwrap();
        let kinds: Vec<String> = boxes(&bytes).into_iter().map(|(kind, _)| kind).collect();
        assert_eq!(kinds, ["ftyp", "moov", "mdat"]);
        let find = |kind: &[u8]| bytes.windows(4).position(|window| window == kind);
        assert!(find(b"elst").is_none(), "no edit list");
        assert!(find(b"colr").is_some() && find(b"avcC").is_some());
        // Two seconds at 30 frames a second, a key frame every 15.
        let stts = find(b"stts").unwrap();
        let count = u32::from_be_bytes(bytes[stts + 12..stts + 16].try_into().unwrap());
        assert_eq!(count, 60);
        let stss = find(b"stss").unwrap();
        let keys = u32::from_be_bytes(bytes[stss + 8..stss + 12].try_into().unwrap());
        assert!(keys >= 4, "{keys} key frames");
        std::fs::remove_dir_all(folder).unwrap();
    }
}
