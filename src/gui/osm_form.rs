//! Map's OpenStreetMap source: find a place, fetch its streets, water and parks.

use super::fetch::Fetch;
use crate::engine::{Bbox, CREDIT, OVERPASS, OsmMap, Place, overpass_form, parse_places, place_url};
use eframe::egui;
use image::RgbaImage;
use std::hash::{DefaultHasher, Hash, Hasher};

/// The longer side of the picture drawn from the data, to show and fit the grid to.
const VIEW_SIDE: u32 = 1024;
/// Where OpenStreetMap's licence and credit are explained.
const COPYRIGHT: &str = "https://www.openstreetmap.org/copyright";

#[derive(Default)]
pub(super) struct OsmForm {
    /// The place to look up.
    pub(super) place: String,
    /// What the last search found.
    places: Vec<Place>,
    /// The area to fetch, as `south,west,north,east`.
    pub(super) bbox: String,
    /// The data last fetched.
    pub(super) map: Option<OsmMap>,
    /// The data drawn as a picture, every road by its class.
    pub(super) view: Option<RgbaImage>,
    /// Tells fetches apart.
    pub(super) revision: u64,
    searching: Option<Fetch>,
    fetching: Option<(Bbox, Fetch)>,
    /// Set by new data until the grid is fitted to it.
    fetched: bool,
}

impl OsmForm {
    /// Takes fetched data, as a fetch or a test gives it.
    pub(super) fn set_map(&mut self, map: OsmMap) {
        let mut hasher = DefaultHasher::new();
        (map.bbox.to_string(), self.revision).hash(&mut hasher);
        self.revision = hasher.finish() | 1;
        self.bbox = map.bbox.to_string();
        self.view = Some(map.picture(VIEW_SIDE));
        self.map = Some(map);
        self.fetched = true;
    }

    /// Whether new data came since last asked.
    pub(super) fn take_fetched(&mut self) -> bool {
        std::mem::take(&mut self.fetched)
    }

    pub(super) fn is_busy(&self) -> bool {
        self.searching.is_some() || self.fetching.is_some()
    }

    /// Takes answers that have come; returns why one failed.
    fn poll(&mut self) -> Option<String> {
        let mut error = None;
        if let Some(answer) = self.searching.as_ref().and_then(Fetch::take) {
            self.searching = None;
            match answer.and_then(|json| parse_places(&json)) {
                Ok(places) if places.is_empty() => error = Some(format!("No place found for '{}'.", self.place)),
                Ok(places) => {
                    // The first is the likeliest: take its area at once.
                    self.bbox = places[0].bbox.capped().to_string();
                    self.places = places;
                }
                Err(message) => error = Some(format!("The place search failed: {message}.")),
            }
        }
        if let Some((bbox, answer)) = self.fetching.as_ref().and_then(|(bbox, fetch)| Some((*bbox, fetch.take()?))) {
            self.fetching = None;
            match answer.and_then(|json| OsmMap::parse(&json, bbox)) {
                Ok(map) => self.set_map(map),
                Err(message) => error = Some(format!("Fetching from OpenStreetMap failed: {message}.")),
            }
        }
        error
    }

    pub(super) fn ui(&mut self, ui: &mut egui::Ui) -> Option<String> {
        let mut error = self.poll();
        let busy = self.is_busy();
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut self.place)
                .hint_text("Place")
                .desired_width(120.0);
            let typed = ui.add_enabled(!busy, field);
            let entered = typed.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let search = ui
                .add_enabled(!busy && !self.place.trim().is_empty(), egui::Button::new("Search"))
                .on_hover_text("Looks the place up with OpenStreetMap's search");
            if (search.clicked() || entered) && !self.place.trim().is_empty() {
                self.places.clear();
                self.searching = Some(Fetch::start(ui.ctx(), &place_url(&self.place), None));
            }
        });
        let mut chosen = None;
        for (index, place) in self.places.iter().enumerate() {
            let label = egui::Label::new(egui::RichText::new(&place.name).small()).truncate();
            if ui.add(label.sense(egui::Sense::click())).on_hover_text(&place.name).clicked() {
                chosen = Some(index);
            }
        }
        if let Some(index) = chosen {
            self.bbox = self.places[index].bbox.capped().to_string();
            self.place = self.places[index].name.clone();
            self.places.clear();
        }
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut self.bbox)
                .hint_text("south,west,north,east")
                .desired_width(160.0);
            ui.add_enabled(!busy, field)
                .on_hover_text("The area in degrees, at most 0.25° a side");
            let fetch = ui
                .add_enabled(!busy && !self.bbox.trim().is_empty(), egui::Button::new("Fetch"))
                .on_hover_text("Fetches the area's streets, water and parks from OpenStreetMap");
            if fetch.clicked() {
                match Bbox::parse(&self.bbox) {
                    Ok(bbox) => {
                        let fetch = Fetch::start(ui.ctx(), OVERPASS, Some(overpass_form(&bbox)));
                        self.fetching = Some((bbox, fetch));
                    }
                    Err(message) => error = Some(format!("The area is not right: {message}.")),
                }
            }
        });
        if busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak(if self.searching.is_some() { "Searching…" } else { "Fetching…" });
            });
        }
        if self.map.is_some() {
            ui.hyperlink_to(egui::RichText::new(CREDIT).small(), COPYRIGHT);
        }
        error
    }
}
