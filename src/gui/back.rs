//! The browser's Back closes the settings over the canvas, rather than leaving the page: while they are open the page
//! has one more entry in the browser's history, which Back takes away.

#[cfg(target_arch = "wasm32")]
use super::*;

/// The page's own entry in the browser's history.
#[derive(Default)]
pub(super) struct Back {
    /// The entry is there.
    entry: bool,
    /// The app asked to go back itself, as the settings were closed another way.
    leaving: bool,
    #[cfg(target_arch = "wasm32")]
    browser: Option<Browser>,
}

/// What there is to do about the browser's history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Do {
    Nothing,
    /// Add the entry.
    Add,
    /// Go back, past the entry.
    Leave,
    /// Close the settings.
    Close,
}

impl Back {
    /// What to do while settings are `open` over the canvas or not; `went` is whether the browser has gone back or
    /// forward since the last time.
    fn step(&mut self, open: bool, went: bool) -> Do {
        if went {
            let own = std::mem::take(&mut self.leaving);
            if std::mem::take(&mut self.entry) && open && !own {
                return Do::Close;
            }
        }
        if open && !self.entry {
            self.entry = true;
            Do::Add
        } else if !open && self.entry && !self.leaving {
            self.leaving = true;
            Do::Leave
        } else {
            Do::Nothing
        }
    }
}

/// The browser's history, and whether it has moved.
#[cfg(target_arch = "wasm32")]
struct Browser {
    history: web_sys::History,
    went: std::rc::Rc<std::cell::Cell<bool>>,
    _on_move: wasm_bindgen::closure::Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
impl Browser {
    fn new(ctx: &egui::Context) -> Option<Self> {
        use wasm_bindgen::JsCast;
        let window = web_sys::window()?;
        let went = std::rc::Rc::new(std::cell::Cell::new(false));
        let (note, ctx) = (went.clone(), ctx.clone());
        let on_move = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
            note.set(true);
            ctx.request_repaint();
        });
        let listener = on_move.as_ref().unchecked_ref();
        window.add_event_listener_with_callback("popstate", listener).ok()?;
        Some(Self {
            history: window.history().ok()?,
            went,
            _on_move: on_move,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl App {
    /// Has the browser's Back close the settings over the canvas.
    pub(super) fn note_back(&mut self, ctx: &egui::Context) {
        let open = self.style.layout.compact() && self.page_shown().is_some();
        let back = &mut self.back;
        if back.browser.is_none() {
            back.browser = Browser::new(ctx);
        }
        let Some(went) = back.browser.as_ref().map(|browser| browser.went.take()) else {
            return;
        };
        let what = back.step(open, went);
        let Some(browser) = &back.browser else { return };
        // A browser that refuses leaves the page as it would be without this.
        let _ = match what {
            Do::Add => browser.history.push_state(&wasm_bindgen::JsValue::NULL, ""),
            Do::Leave => browser.history.back(),
            Do::Nothing | Do::Close => Ok(()),
        };
        if what == Do::Close {
            self.close_over();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_closes_the_settings() {
        let mut back = Back::default();
        assert_eq!(back.step(false, false), Do::Nothing);
        assert_eq!(back.step(true, false), Do::Add);
        assert_eq!(back.step(true, false), Do::Nothing, "one entry, however long they are open");
        assert_eq!(back.step(true, true), Do::Close);
        assert_eq!(back.step(false, false), Do::Nothing, "the browser took the entry away");
        assert_eq!(back.step(true, false), Do::Add, "and the next time there is one again");
    }

    #[test]
    fn settings_closed_another_way_leave_no_entry_behind() {
        let mut back = Back::default();
        assert_eq!(back.step(true, false), Do::Add);
        assert_eq!(back.step(false, false), Do::Leave);
        assert_eq!(back.step(false, false), Do::Nothing, "once, while the browser is still at it");
        assert_eq!(back.step(false, true), Do::Nothing);
        assert_eq!(back.step(false, true), Do::Nothing, "a Back of the page's own is let be");
    }

    #[test]
    fn settings_opened_again_before_the_browser_went_back_stay_open() {
        let mut back = Back::default();
        assert_eq!(back.step(true, false), Do::Add);
        assert_eq!(back.step(false, false), Do::Leave);
        assert_eq!(back.step(true, false), Do::Nothing);
        assert_eq!(back.step(true, true), Do::Add, "with an entry of their own");
        assert_eq!(back.step(true, true), Do::Close);
    }
}
