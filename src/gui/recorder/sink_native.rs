//! Where the pictures go: an MP4 encoder on the desktop, MediaRecorder in a browser.

use super::{Finished, RecordError};
use crate::video::{Format, Picture, Video, VideoError};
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
    pub(in crate::gui) fn start(format: Format, name: &str) -> Result<Self, RecordError> {
        let stamp = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |time| time.as_millis());
        let folder = std::env::temp_dir();
        let scratch = folder.join(format!("amazeing-{stamp}.samples"));
        let file = folder.join(format!("{name}-{stamp}.mp4"));
        let mut video = Video::new(format, &scratch).map_err(RecordError::Video)?;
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
                                Err(RecordError::Video(error))
                            }
                            None => video.finish(time, &file).map(|()| file).map_err(RecordError::Video),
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
            Err(TryRecvError::Disconnected) => Some(Err(RecordError::Video(VideoError::EncoderStopped))),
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
pub(in crate::gui) fn keep(from: &std::path::Path, to: &std::path::Path) -> Result<(), RecordError> {
    if std::fs::rename(from, to).is_ok() {
        return Ok(());
    }
    let copied = std::fs::copy(from, to).map(|_| ());
    let _ = std::fs::remove_file(from);
    copied.map_err(|error| RecordError::Keep(error.to_string()))
}
