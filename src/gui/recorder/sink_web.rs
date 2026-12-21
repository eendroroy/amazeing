//! Where the pictures go in a browser: the page's canvas is copied onto a hidden canvas that
//! MediaRecorder records. The browser copies it on the graphics card, right after each frame is
//! painted and before it is shown, so no frame is read back into the app.

use super::{Finished, RecordError};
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
    pub(in crate::gui) fn start(format: Format, name: &str) -> Result<Self, RecordError> {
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
            let recorder = web_sys::MediaRecorder::new_with_media_stream_and_media_recorder_options(&stream, &options)?;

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
                    .map_err(|error| crate::web::WebError::Download(format!("{error:?}")))
                    .and_then(|blob| crate::web::download_blob(&file, &blob))
                    .map_err(RecordError::Browser)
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
        start().map_err(|error| RecordError::Start(format!("{error:?}")))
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
