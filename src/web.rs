//! What the browser build needs in place of files and the command line.

use std::path::Path;
use wasm_bindgen::{JsCast, JsValue};

macro_rules! samples {
    ($($name:literal),*) => {
        [$((concat!($name, ".maze"), include_str!(concat!("../assets/maze/", $name, ".maze")))),*]
    };
}

const SAMPLES: [(&str, &str); 5] = samples!(
    "002_031_031_square",
    "011_055_090_square",
    "018_050_070_hexagon",
    "022_081_041_octagon-square",
    "026_115_145_cairo"
);

pub(crate) fn sample_names() -> impl Iterator<Item = &'static str> {
    SAMPLES.iter().map(|(name, _)| *name)
}

pub(crate) fn sample(path: &Path) -> Option<&'static str> {
    let wanted = path.file_name()?.to_str()?;
    SAMPLES.iter().find(|(name, _)| *name == wanted).map(|(_, text)| *text)
}

/// Offers `bytes` to the user as a download named after `path`.
pub(crate) fn download(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("amazeing");
    let offer = || -> Result<(), JsValue> {
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
        let blob = web_sys::Blob::new_with_u8_array_sequence(&parts)?;
        let url = web_sys::Url::create_object_url_with_blob(&blob)?;
        let document = web_sys::window().and_then(|w| w.document()).ok_or(JsValue::NULL)?;
        let link = document.create_element("a")?.dyn_into::<web_sys::HtmlAnchorElement>()?;
        link.set_href(&url);
        link.set_download(name);
        link.click();
        web_sys::Url::revoke_object_url(&url)
    };
    offer().map_err(|error| format!("the browser refused the download: {error:?}"))
}

/// The name the settings are kept under in the browser's storage.
const STORAGE_KEY: &str = "amazeing-settings";

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub(crate) fn stored() -> Option<String> {
    storage()?.get_item(STORAGE_KEY).ok().flatten()
}

pub(crate) fn store(text: &str) -> Result<(), String> {
    storage()
        .and_then(|storage| storage.set_item(STORAGE_KEY, text).ok())
        .ok_or_else(|| "the browser would not keep the best time".to_owned())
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
