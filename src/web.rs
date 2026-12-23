//! What the browser build needs in place of files and the command line.

use std::path::Path;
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
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("amazeing"))
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("the page has a canvas with id 'amazeing'");
        if let Err(error) = crate::gui::run_web(canvas).await {
            panic!("could not start: {error:?}");
        }
    });
}
