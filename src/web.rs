//! What the browser build needs in place of files and the command line.

use std::path::Path;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

/// What the browser would not do; worded in `gui/errors.rs`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum WebError {
    /// It refused a download.
    Download(String),
    /// It would not keep the settings.
    Keep,
}

/// Offers `bytes` to the user as a download named after `path`.
pub(crate) fn download(path: &Path, bytes: &[u8]) -> Result<(), WebError> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("amazeing");
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let blob =
        web_sys::Blob::new_with_u8_array_sequence(&parts).map_err(|error| WebError::Download(format!("{error:?}")))?;
    download_blob(name, &blob)
}

/// Offers `blob` to the user as a download named `name`.
pub(crate) fn download_blob(name: &str, blob: &web_sys::Blob) -> Result<(), WebError> {
    let offer = || -> Result<(), JsValue> {
        let url = web_sys::Url::create_object_url_with_blob(blob)?;
        let document = web_sys::window().and_then(|w| w.document()).ok_or(JsValue::NULL)?;
        let link = document.create_element("a")?.dyn_into::<web_sys::HtmlAnchorElement>()?;
        link.set_href(&url);
        link.set_download(name);
        link.click();
        web_sys::Url::revoke_object_url(&url)
    };
    offer().map_err(|error| WebError::Download(format!("{error:?}")))
}

/// Asks for a file, offering those of `kinds` (`.maze,.txt`) or every one if that is empty, and hands its name and
/// contents to `then`. The browser asks only within a click or a tap.
pub(crate) fn pick_file(kinds: &str, then: impl FnOnce(String, Vec<u8>) + 'static) {
    let Some(input) = by_id::<web_sys::HtmlInputElement>("open-file") else {
        return;
    };
    input.set_accept(kinds);
    // Else picking the same file again would change nothing, and so tell nothing.
    input.set_value("");
    let picked = input.clone();
    let on_change = Closure::once_into_js(move || {
        let Some(file) = picked.files().and_then(|files| files.get(0)) else {
            return;
        };
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(contents) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
                then(file.name(), js_sys::Uint8Array::new(&contents).to_vec());
            }
        });
    });
    input.set_onchange(Some(on_change.unchecked_ref()));
    input.click();
}

/// The element of the page with this id.
fn by_id<T: JsCast>(id: &str) -> Option<T> {
    let element = web_sys::window()?.document()?.get_element_by_id(id)?;
    element.dyn_into().ok()
}

/// How far to stay from the top, right, bottom and left of the page, in CSS pixels: clear of a notch and a home bar.
/// Only a style can ask the browser, so the page's `safe-area` has these as its padding.
pub(crate) fn safe_area() -> Option<[f32; 4]> {
    let element = by_id::<web_sys::Element>("safe-area")?;
    let style = web_sys::window()?.get_computed_style(&element).ok()??;
    let side = |name: &str| {
        let size = style.get_property_value(name).ok()?;
        size.strip_suffix("px")?.parse().ok()
    };
    Some([side("padding-top")?, side("padding-right")?, side("padding-bottom")?, side("padding-left")?])
}

/// Takes the loading screen away, if it is still there.
pub(crate) fn loaded() {
    if let Some(loading) = by_id::<web_sys::Element>("loading") {
        loading.remove();
    }
}

/// Gives the page and the browser's own bars this colour, as `0xRRGGBB`.
pub(crate) fn tint(colour: u32) -> Option<()> {
    let (document, colour) = (web_sys::window()?.document()?, format!("#{colour:06x}"));
    let bars = document.query_selector("meta[name=theme-color]").ok()??;
    bars.set_attribute("content", &colour).ok()?;
    document.body()?.style().set_property("background", &colour).ok()
}

/// Says on the loading screen why the app does not start.
fn say_failed(why: &str) {
    if let Some(loading) = by_id::<web_sys::Element>("loading") {
        loading.set_class_name("failed");
        if let Ok(Some(text)) = loading.query_selector("p") {
            text.set_text_content(Some(why));
        }
    }
}

/// Shows a PNG as the page's icon, in the browser's tab.
pub(crate) fn set_icon(png: &[u8]) -> Result<(), JsValue> {
    let document = web_sys::window().and_then(|w| w.document()).ok_or(JsValue::NULL)?;
    let link = document.query_selector("link[rel~=icon]")?.ok_or(JsValue::NULL)?;
    let kind = web_sys::BlobPropertyBag::new();
    kind.set_type("image/png");
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(png));
    let url = web_sys::Url::create_object_url_with_blob(&web_sys::Blob::new_with_u8_array_sequence_and_options(
        &parts, &kind,
    )?)?;
    let before = link.get_attribute("href");
    link.set_attribute("type", "image/png")?;
    link.set_attribute("href", &url)?;
    match before.filter(|before| before.starts_with("blob:")) {
        Some(before) => web_sys::Url::revoke_object_url(&before),
        None => Ok(()),
    }
}

/// The `#` part of the page's address, as typed (`#code=...`), or None when it has none.
pub(crate) fn hash() -> Option<String> {
    web_sys::window()?.location().hash().ok().filter(|hash| !hash.is_empty())
}

/// The page's address without its `#` part, for links to this copy of the app.
pub(crate) fn page() -> Option<String> {
    let location = web_sys::window()?.location();
    let (origin, path, search) = (location.origin().ok()?, location.pathname().ok()?, location.search().ok()?);
    Some(format!("{origin}{path}{search}"))
}

/// The name the settings are kept under in the browser's storage.
const STORAGE_KEY: &str = "amazeing-settings";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub(crate) fn stored() -> Option<String> {
    storage()?.get_item(STORAGE_KEY).ok().flatten()
}

pub(crate) fn store(text: &str) -> Result<(), WebError> {
    storage()
        .and_then(|storage| storage.set_item(STORAGE_KEY, text).ok())
        .ok_or(WebError::Keep)
}

/// Starts the app in the element with id `amazeing`.
pub(crate) fn start() {
    wasm_bindgen_futures::spawn_local(async {
        let canvas = by_id("amazeing").expect("the page has a canvas with id 'amazeing'");
        if let Err(error) = crate::gui::run_web(canvas).await {
            web_sys::console::error_1(&error);
            say_failed(crate::gui::no_graphics());
        }
    });
}
