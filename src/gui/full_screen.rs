//! Focus on the web asks the browser for the full screen, and ends when the user leaves it: the browser keeps Esc for
//! that, and never tells the page of the key.

#[cfg(target_arch = "wasm32")]
use super::*;

/// What was asked of the browser, and what was so at the last frame.
#[derive(Default)]
pub(super) struct FullScreen {
    focus: bool,
    /// The page had the full screen.
    full: bool,
    /// The full screen was asked for and has not been given back.
    asked: bool,
}

/// What there is to do about the full screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Do {
    Nothing,
    Ask,
    GiveBack,
    /// Leave Focus.
    Leave,
}

impl FullScreen {
    /// What to do while in `focus` or not, with the page having the `full` screen or not.
    fn step(&mut self, focus: bool, full: bool) -> Do {
        let was = std::mem::replace(self, Self { focus, full, ..*self });
        let (entered, ended) = (focus && !was.focus, was.full && !full);
        if entered {
            self.asked = true;
            Do::Ask
        } else if focus && ended {
            self.asked = false;
            Do::Leave
        } else if !focus && full && std::mem::take(&mut self.asked) {
            // The browser may have taken until after Focus to give it.
            Do::GiveBack
        } else {
            Do::Nothing
        }
    }
}

/// Asks the browser for the full screen, if it has one to give. It may still refuse, which changes nothing.
#[cfg(target_arch = "wasm32")]
fn ask(document: &web_sys::Document) -> Option<()> {
    use wasm_bindgen::JsCast;
    let page = document.document_element().filter(|_| document.fullscreen_enabled())?;
    let request = js_sys::Reflect::get(&page, &"requestFullscreen".into()).ok()?;
    let answer = request.dyn_into::<js_sys::Function>().ok()?.call0(&page).ok()?;
    let answer = answer.dyn_into::<js_sys::Promise>().ok()?;
    // Heard out, or the browser would report a refusal as an error of the page.
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(answer).await;
    });
    Some(())
}

#[cfg(target_arch = "wasm32")]
impl App {
    /// Keeps Focus and the browser's full screen in step.
    pub(super) fn follow_full_screen(&mut self) {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };
        let full = document.fullscreen_element().is_some();
        match self.full_screen.step(self.style.focus, full) {
            Do::Nothing => {}
            Do::Ask => {
                ask(&document);
            }
            Do::GiveBack => document.exit_fullscreen(),
            // A recording goes on in Focus, which holds its frame as well as it can.
            Do::Leave => self.toggle_focus(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn focus_asks_for_the_full_screen_and_gives_it_back() {
        let mut screen = FullScreen::default();
        assert_eq!(screen.step(false, false), Do::Nothing);
        assert_eq!(screen.step(true, false), Do::Ask);
        assert_eq!(screen.step(true, false), Do::Nothing, "asked once");
        assert_eq!(screen.step(true, true), Do::Nothing);
        assert_eq!(screen.step(false, true), Do::GiveBack);
        assert_eq!(screen.step(false, true), Do::Nothing, "once, while the browser is still at it");
        assert_eq!(screen.step(false, false), Do::Nothing);
    }

    #[test]
    fn leaving_the_full_screen_leaves_focus() {
        let mut screen = FullScreen::default();
        assert_eq!((screen.step(true, false), screen.step(true, true)), (Do::Ask, Do::Nothing));
        assert_eq!(screen.step(true, false), Do::Leave);
        assert_eq!(screen.step(false, false), Do::Nothing);
        assert_eq!(screen.step(true, false), Do::Ask, "and the next time it is asked for again");
    }

    #[test]
    fn a_full_screen_that_comes_after_focus_is_given_back() {
        let mut screen = FullScreen::default();
        assert_eq!((screen.step(true, false), screen.step(false, false)), (Do::Ask, Do::Nothing));
        assert_eq!(screen.step(false, true), Do::GiveBack);
    }

    #[test]
    fn a_browser_that_refuses_the_full_screen_leaves_focus_alone() {
        let mut screen = FullScreen::default();
        assert_eq!(screen.step(true, false), Do::Ask);
        assert_eq!((screen.step(true, false), screen.step(false, false)), (Do::Nothing, Do::Nothing));
    }
}
