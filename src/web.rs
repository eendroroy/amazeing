//! What the browser build needs in place of files and the command line.

use std::path::Path;
use wasm_bindgen::{JsCast, JsValue};

/// Offers `bytes` to the user as a download named after `path`.
pub(crate) fn download(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("amazeing");
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let blob = web_sys::Blob::new_with_u8_array_sequence(&parts)
        .map_err(|error| format!("the browser refused the download: {error:?}"))?;
    download_blob(name, &blob)
}

/// Offers `blob` to the user as a download named `name`.
pub(crate) fn download_blob(name: &str, blob: &web_sys::Blob) -> Result<(), String> {
    let offer = || -> Result<(), JsValue> {
        let url = web_sys::Url::create_object_url_with_blob(blob)?;
        let document = web_sys::window().and_then(|w| w.document()).ok_or(JsValue::NULL)?;
        let link = document.create_element("a")?.dyn_into::<web_sys::HtmlAnchorElement>()?;
        link.set_href(&url);
        link.set_download(name);
        link.click();
        web_sys::Url::revoke_object_url(&url)
    };
    offer().map_err(|error| format!("the browser refused the download: {error:?}"))
}

/// Asks the user for a file accepted by `accept` (as an input's `accept`), and hands its name
/// and bytes to `done` once the browser has read it. Nothing happens if the user cancels.
pub(crate) fn pick_file(accept: &str, done: impl FnOnce(String, Vec<u8>) + 'static) -> Result<(), String> {
    use wasm_bindgen::closure::Closure;
    let ask = || -> Result<(), JsValue> {
        let document = web_sys::window().and_then(|w| w.document()).ok_or(JsValue::NULL)?;
        let body = document.body().ok_or(JsValue::NULL)?;
        let input = document.create_element("input")?.dyn_into::<web_sys::HtmlInputElement>()?;
        input.set_type("file");
        input.set_accept(accept);
        input.style().set_property("display", "none")?;
        body.append_child(&input)?;
        let mut done = Some(done);
        let field = input.clone();
        // Some browsers send `cancel` when the dialog is closed with no file; either way the input goes.
        let on_end = Closure::<dyn FnMut()>::new(move || {
            field.remove();
            let file = field.files().and_then(|files| files.get(0));
            if let (Some(file), Some(done)) = (file, done.take()) {
                wasm_bindgen_futures::spawn_local(async move {
                    if let Ok(buffer) = wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
                        done(file.name(), js_sys::Uint8Array::new(&buffer).to_vec());
                    }
                });
            }
        });
        input.add_event_listener_with_callback("change", on_end.as_ref().unchecked_ref())?;
        input.add_event_listener_with_callback("cancel", on_end.as_ref().unchecked_ref())?;
        on_end.forget();
        input.click();
        Ok(())
    };
    ask().map_err(|error| format!("the browser would not open a file: {error:?}"))
}

/// Fetches `url` as text, posting `form` (url-encoded) when given, and calls `done` with the text
/// or why it failed.
pub(crate) fn fetch_text(url: &str, form: Option<String>, done: impl FnOnce(Result<String, String>) + 'static) {
    let url = url.to_owned();
    wasm_bindgen_futures::spawn_local(async move {
        let fetch = async {
            let window = web_sys::window().ok_or("no browser window".to_owned())?;
            let init = web_sys::RequestInit::new();
            if let Some(form) = form {
                init.set_method("POST");
                init.set_body(&JsValue::from_str(&form));
                let headers = web_sys::Headers::new().map_err(|e| format!("{e:?}"))?;
                headers
                    .set("Content-Type", "application/x-www-form-urlencoded")
                    .map_err(|e| format!("{e:?}"))?;
                init.set_headers(&headers);
            }
            let request = web_sys::Request::new_with_str_and_init(&url, &init).map_err(|e| format!("{e:?}"))?;
            let answer = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
                .await
                .map_err(|_| "could not reach the server: check the connection".to_owned())?;
            let response: web_sys::Response = answer.dyn_into().map_err(|e| format!("{e:?}"))?;
            match response.status() {
                200..=299 => {}
                429 => return Err("the server is busy: try again in a minute".to_owned()),
                code => return Err(format!("the server answered with error {code}")),
            }
            let text = response.text().map_err(|e| format!("{e:?}"))?;
            let text = wasm_bindgen_futures::JsFuture::from(text).await.map_err(|e| format!("{e:?}"))?;
            text.as_string().ok_or("the answer was not text".to_owned())
        };
        done(fetch.await);
    });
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
        .ok_or_else(|| "the browser would not keep the settings".to_owned())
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
