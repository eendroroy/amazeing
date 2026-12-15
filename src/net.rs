//! Fetches OpenStreetMap data and place searches over the network, on desktop and the command
//! line. The browser build uses `fetch` instead (`web.rs`).

use crate::engine::{Bbox, OVERPASS, OsmMap, Place, overpass_form, parse_places, place_url};

/// Who is asking, as OpenStreetMap's usage policies want.
const AGENT: &str = concat!("amazeing/", env!("CARGO_PKG_VERSION"), " (+", env!("CARGO_PKG_REPOSITORY"), ")");
/// The most bytes an answer may have.
const MOST_BYTES: u64 = 128 * 1024 * 1024;

/// Fetches `url` as text, posting `form` (url-encoded) when given.
pub(crate) fn fetch_text(url: &str, form: Option<String>) -> Result<String, String> {
    let response = match form {
        Some(form) => ureq::post(url)
            .header("User-Agent", AGENT)
            .content_type("application/x-www-form-urlencoded")
            .send(form),
        None => ureq::get(url).header("User-Agent", AGENT).call(),
    };
    let mut response = response.map_err(|error| match error {
        ureq::Error::StatusCode(429) => "the server is busy: try again in a minute".to_owned(),
        ureq::Error::StatusCode(code) => format!("the server answered with error {code}"),
        error => format!("could not reach the server: {error}"),
    })?;
    response
        .body_mut()
        .with_config()
        .limit(MOST_BYTES)
        .read_to_string()
        .map_err(|error| format!("could not read the answer: {error}"))
}

/// The streets, water and parks in the area.
pub(crate) fn fetch_osm(bbox: Bbox) -> Result<OsmMap, String> {
    OsmMap::parse(&fetch_text(OVERPASS, Some(overpass_form(&bbox)))?, bbox)
}

/// The places a search finds, best first.
pub(crate) fn search(place: &str) -> Result<Vec<Place>, String> {
    parse_places(&fetch_text(&place_url(place), None)?)
}
