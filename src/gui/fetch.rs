//! Text fetched in the background, on desktop by a thread and in the browser by `fetch`, so the
//! window keeps drawing while it comes.

use eframe::egui;
use std::sync::{Arc, Mutex};

/// An answer on its way: none until it comes.
#[derive(Clone, Default)]
pub(super) struct Fetch(Arc<Mutex<Option<Result<String, String>>>>);

impl Fetch {
    /// Starts fetching `url`, posting `form` when given; the window is drawn again when it comes.
    pub(super) fn start(ctx: &egui::Context, url: &str, form: Option<String>) -> Self {
        let fetch = Self::default();
        let (answer, ctx) = (fetch.0.clone(), ctx.clone());
        let done = move |text: Result<String, String>| {
            if let Ok(mut slot) = answer.lock() {
                *slot = Some(text);
            }
            ctx.request_repaint();
        };
        #[cfg(target_arch = "wasm32")]
        crate::web::fetch_text(url, form, done);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let url = url.to_owned();
            std::thread::spawn(move || done(crate::net::fetch_text(&url, form)));
        }
        fetch
    }

    /// The answer, once it has come.
    pub(super) fn take(&self) -> Option<Result<String, String>> {
        self.0.lock().ok()?.take()
    }
}
