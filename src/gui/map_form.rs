//! The Map side of the Build tab: a picture of a map, read into streets, water and parks.

use super::look;
use super::map_tune::MapTune;
use super::osm_form::OsmForm;
use crate::cli::ColorScheme;
use crate::engine::{Detail, GroundMap, MOST_WIDEN, MapKind, MapMaze, MapSettings, RoadStyle, map_maze};
use crate::maze::UnitShape;
use eframe::egui;
use image::RgbaImage;
use std::hash::{DefaultHasher, Hash, Hasher};

/// The widest the picture under the maze is made.
const UNDER_SIDE: u32 = 2048;
/// How strongly the picture shows through the maze.
const UNDER_ALPHA: f32 = 0.35;
/// Below this many picture pixels a cell, All streets run together.
const ALL_PIXELS: f32 = 10.0;
/// The widest the thumbnail's texture is made.
const THUMB_SIDE: u32 = 512;
/// The tallest the thumbnail is drawn.
const THUMB_HEIGHT: f32 = 180.0;

/// Name and bytes of a picture the browser has read, shared with its callback.
#[cfg(target_arch = "wasm32")]
type Opened = std::rc::Rc<std::cell::RefCell<Option<(String, Vec<u8>)>>>;

/// The most columns or rows OpenStreetMap's streets get on their own, so live rebuilds stay quick.
pub(super) const AUTO_SIDE: usize = 320;
/// The fewest columns they get, however far apart the streets.
const FEWEST_AUTO: usize = 24;

pub(super) struct MapForm {
    /// Whether Build makes mazes from the map rather than a blank grid.
    pub(super) on: bool,
    /// The picture's file name, to show.
    pub(super) name: String,
    /// The picture's bytes, as read, so a preset can carry them.
    pub(super) data: Option<Vec<u8>>,
    picture: Option<RgbaImage>,
    /// The picture's bytes hashed, so a grid made from another picture is not reused.
    revision: u64,
    /// Set by a new picture until the grid is fitted to it.
    fresh: bool,
    pub(super) settings: MapSettings,
    /// Where the map comes from.
    pub(super) source: Source,
    /// The OpenStreetMap source.
    pub(super) osm: OsmForm,
    /// The outline Generate cuts from the map, when Map is off: streets or land.
    pub(super) outline: Option<MapKind>,
    /// Whether the thumbnail shows what was read, rather than the picture.
    pub(super) classified: bool,
    /// The Tune popup, picking colours on the picture.
    pub(super) tune: MapTune,
    /// Whether the picture shows faintly over the maze, to compare.
    pub(super) under: bool,
    /// Where the thumbnail was last drawn.
    pub(super) thumb_rect: Option<egui::Rect>,
    thumb: Option<(u64, egui::TextureHandle)>,
    /// The picture for under the maze, by revision.
    under_texture: Option<(u64, egui::TextureHandle)>,
    /// A picture the browser has read for Open…, until it is taken.
    #[cfg(target_arch = "wasm32")]
    opened: Opened,
}

impl Default for MapForm {
    fn default() -> Self {
        Self {
            on: false,
            name: String::new(),
            data: None,
            picture: None,
            revision: 0,
            fresh: false,
            settings: MapSettings::default(),
            source: Source::default(),
            osm: OsmForm::default(),
            outline: None,
            classified: false,
            tune: MapTune::default(),
            under: true,
            thumb_rect: None,
            thumb: None,
            under_texture: None,
            #[cfg(target_arch = "wasm32")]
            opened: Opened::default(),
        }
    }
}

/// Where Map's map comes from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Source {
    /// A picture of a map, opened or dropped.
    #[default]
    Picture,
    /// Streets, water and parks fetched from OpenStreetMap.
    Osm,
}

impl MapForm {
    /// The picture the map shows as: the picture itself, or the OpenStreetMap data drawn.
    fn shown(&self) -> Option<&RgbaImage> {
        match self.source {
            Source::Picture => self.picture.as_ref(),
            Source::Osm => self.osm.view.as_ref(),
        }
    }

    /// Tells the maps shown apart.
    fn revision(&self) -> u64 {
        match self.source {
            Source::Picture => self.revision,
            Source::Osm => self.osm.revision,
        }
    }

    /// Takes a new picture; nothing changes if it cannot be read.
    pub(super) fn set_picture(&mut self, name: &str, data: Vec<u8>) -> Result<(), String> {
        let picture = image::load_from_memory(&data)
            .map_err(|error| {
                format!("could not read the map picture '{name}' (PNG, JPEG and WebP are supported): {error}")
            })?
            .to_rgba8();
        let mut hasher = DefaultHasher::new();
        data.hash(&mut hasher);
        self.revision = hasher.finish();
        self.name = name.to_owned();
        self.picture = Some(picture);
        self.data = Some(data);
        self.tune = MapTune::default();
        self.source = Source::Picture;
        self.fresh = true;
        Ok(())
    }

    /// Asks for the grid to be laid out to the picture again, as on entering Map or a new shape.
    pub(super) fn refit(&mut self) {
        self.fresh = self.shown().is_some();
    }

    /// The size of a picture taken since last asked, to fit the grid to.
    pub(super) fn take_fresh_size(&mut self) -> Option<egui::Vec2> {
        if !std::mem::take(&mut self.fresh) {
            return None;
        }
        let picture = self.shown()?;
        Some(egui::vec2(picture.width() as f32, picture.height() as f32))
    }

    /// The columns OpenStreetMap's streets want at the chosen Detail, between [`FEWEST_AUTO`]
    /// and [`AUTO_SIDE`]; none for a picture, which is fitted to the canvas instead.
    pub(super) fn wanted_cols(&self) -> Option<usize> {
        let map = self.osm.map.as_ref().filter(|_| self.source == Source::Osm)?;
        let cols = map.needed_cols(self.settings.detail)?;
        Some(cols.clamp(FEWEST_AUTO, AUTO_SIDE))
    }

    /// What to do first when there is no map.
    pub(super) fn missing(&self) -> &'static str {
        match self.source {
            Source::Picture => "Open a map picture first.",
            Source::Osm => "Fetch an area from OpenStreetMap first.",
        }
    }

    /// Whether there is a map to read: a picture, or fetched data.
    pub(super) fn has_picture(&self) -> bool {
        self.shown().is_some()
    }

    fn clear_picture(&mut self) {
        self.name.clear();
        self.picture = None;
        self.data = None;
        self.revision = 0;
        self.tune = MapTune::default();
        self.thumb_rect = None;
    }

    /// Whether Build makes a finished street map: Map makes nothing else.
    pub(super) fn streets(&self) -> bool {
        self.on
    }

    /// What the map makes: streets in Map, an outline in Generate, or nothing.
    fn kind(&self) -> Option<MapKind> {
        if self.on {
            Some(MapKind::Streets)
        } else {
            self.outline.filter(|_| self.has_picture())
        }
    }

    /// Whether Generate cuts its grid to the map.
    pub(super) fn outlines(&self) -> bool {
        !self.on && self.kind().is_some()
    }

    /// Tells grids made from different pictures, settings or kinds apart; 0 when the map makes
    /// nothing.
    pub(super) fn key(&self) -> u64 {
        let Some(kind) = self.kind() else { return 0 };
        let mut hasher = DefaultHasher::new();
        (self.revision(), kind, &self.settings).hash(&mut hasher);
        hasher.finish() | 1
    }

    /// The grid from the map: a finished street map, or a blank grid cut to it.
    pub(super) fn grid(&self, shape: UnitShape, rows: usize, cols: usize) -> Result<MapMaze, String> {
        let settings = MapSettings {
            kind: self.kind().unwrap_or_default(),
            ..self.settings.clone()
        };
        let ground = match self.source {
            Source::Picture => {
                let picture = self.picture.as_ref().ok_or("Open a map picture first.")?;
                GroundMap::read(picture, rows, cols, &settings)?
            }
            Source::Osm => {
                let map = self.osm.map.as_ref().ok_or("Fetch an area from OpenStreetMap first.")?;
                map.ground(rows, cols, &settings)
            }
        };
        map_maze(shape, rows, cols, &ground, &settings)
    }

    /// The picture to show over the maze, when Map is on and it is wanted.
    pub(super) fn under_texture(&mut self, ctx: &egui::Context) -> Option<(egui::TextureId, f32)> {
        if !(self.on && self.under) {
            return None;
        }
        self.picture_texture(ctx).map(|texture| (texture, UNDER_ALPHA))
    }

    /// The picture as a texture, at most [`UNDER_SIDE`] across.
    fn picture_texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureId> {
        let revision = self.revision();
        let picture = self.shown()?;
        if self.under_texture.as_ref().is_none_or(|(made, _)| *made != revision) {
            let shown = if picture.width().max(picture.height()) > UNDER_SIDE {
                image::imageops::thumbnail(picture, UNDER_SIDE, UNDER_SIDE)
            } else {
                picture.clone()
            };
            let size = [shown.width() as usize, shown.height() as usize];
            let color = egui::ColorImage::from_rgba_unmultiplied(size, shown.as_raw());
            self.under_texture = Some((revision, ctx.load_texture("map under", color, egui::TextureOptions::LINEAR)));
        }
        self.under_texture.as_ref().map(|(_, texture)| texture.id())
    }

    /// Shows Tune while it is open; applying it changes the settings, and so the maze.
    pub(super) fn tune_ui(&mut self, ctx: &egui::Context, scheme: &ColorScheme, rows: usize, cols: usize) {
        if !self.tune.is_open() || self.source != Source::Picture {
            return;
        }
        let Some(texture) = self.picture_texture(ctx) else {
            self.tune = MapTune::default();
            return;
        };
        let Some(picture) = &self.picture else { return };
        if let Some(tuned) = self.tune.show(ctx, scheme, picture, texture, rows, cols) {
            self.settings = tuned;
        }
    }

    /// The picture's source, its thumbnail and how it is read. Rows and columns set how finely
    /// the classified thumbnail is read.
    pub(super) fn ui(&mut self, ui: &mut egui::Ui, scheme: &ColorScheme, rows: usize, cols: usize) -> Option<String> {
        let mut error = None;
        let sources = [Source::Picture, Source::Osm];
        let chosen = usize::from(self.source == Source::Osm);
        if let Some(chosen) = look::segmented_small(ui, scheme, &["Picture", "OpenStreetMap"], chosen) {
            self.source = sources[chosen];
            self.fresh = self.has_picture();
        }
        match self.source {
            Source::Picture => self.picture_ui(ui, &mut error),
            Source::Osm => {
                error = self.osm.ui(ui);
                if self.osm.take_fetched() {
                    // The most detail whose streets fit a grid that rebuilds quickly.
                    if let Some(map) = &self.osm.map {
                        self.settings.detail = map.suggested_detail(AUTO_SIDE);
                    }
                    self.fresh = true;
                }
            }
        }
        if self.has_picture() {
            self.thumbnail_ui(ui, rows, cols);
        }
        ui.add_space(4.0);
        match self.source {
            Source::Picture => self.roads_ui(ui, cols),
            Source::Osm => self.osm_roads_ui(ui, cols),
        }
        {
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.settings.water, "Water")
                    .on_hover_text("Open cells over water get water terrain");
                ui.checkbox(&mut self.settings.parks, "Parks")
                    .on_hover_text("Open cells over parks get mud terrain");
            });
        }
        ui.checkbox(&mut self.under, "Picture under the maze")
            .on_hover_text("Shows the map faintly over the maze, to compare");
        error
    }

    fn picture_ui(&mut self, ui: &mut egui::Ui, error: &mut Option<String>) {
        #[cfg(target_arch = "wasm32")]
        let opened = self.opened.borrow_mut().take();
        #[cfg(target_arch = "wasm32")]
        if let Some((name, data)) = opened
            && let Err(message) = self.set_picture(&name, data)
        {
            *error = Some(message);
        }
        ui.horizontal(|ui| {
            #[cfg(target_arch = "wasm32")]
            if ui
                .button("Open…")
                .on_hover_text(
                    "A screenshot or export of a map you may use, PNG, JPEG or WebP. You can also drop one here",
                )
                .clicked()
            {
                let (opened, context) = (self.opened.clone(), ui.ctx().clone());
                let asked = crate::web::pick_file(
                    "image/png,image/jpeg,image/webp,.png,.jpg,.jpeg,.webp",
                    move |name, data| {
                        *opened.borrow_mut() = Some((name, data));
                        context.request_repaint();
                    },
                );
                if let Err(message) = asked {
                    *error = Some(message);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            if ui
                .button("Open…")
                .on_hover_text(
                    "A screenshot or export of a map you may use, PNG, JPEG or WebP. You can also drop one here",
                )
                .clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("Map picture", &["png", "jpg", "jpeg", "webp"])
                    .pick_file()
            {
                let name = path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                let read = std::fs::read(&path).map_err(|e| format!("could not read '{}': {e}", path.display()));
                if let Err(message) = read.and_then(|data| self.set_picture(&name, data)) {
                    *error = Some(message);
                }
            }
            if self.picture.is_some() {
                if ui.button("Remove").clicked() {
                    self.clear_picture();
                }
                ui.add(egui::Label::new(format!("Map: {}", self.name)).truncate());
            } else {
                ui.weak("Map picture");
            }
        });
    }

    fn thumbnail_ui(&mut self, ui: &mut egui::Ui, rows: usize, cols: usize) {
        let revision = self.revision();
        let Some(picture) = self.shown() else { return };
        let mut hasher = DefaultHasher::new();
        (revision, self.classified).hash(&mut hasher);
        if self.classified {
            (&self.settings, rows, cols).hash(&mut hasher);
        }
        let key = hasher.finish();
        let aspect = picture.width() as f32 / picture.height() as f32;
        if self.thumb.as_ref().is_none_or(|(made, _)| *made != key) {
            let read = || match self.source {
                Source::Picture => GroundMap::read(picture, rows, cols, &self.settings).ok(),
                Source::Osm => self.osm.map.as_ref().map(|map| map.ground(rows, cols, &self.settings)),
            };
            let shown = self
                .classified
                .then(read)
                .flatten()
                .map_or_else(|| image::imageops::thumbnail(picture, THUMB_SIDE, THUMB_SIDE), |map| map.picture());
            let size = [shown.width() as usize, shown.height() as usize];
            let color = egui::ColorImage::from_rgba_unmultiplied(size, shown.as_raw());
            let texture = ui.ctx().load_texture("map picture", color, egui::TextureOptions::LINEAR);
            self.thumb = Some((key, texture));
        }
        let Some((_, texture)) = &self.thumb else { return };
        let width = ui.available_width().min(THUMB_HEIGHT * aspect);
        let image = egui::Image::new((texture.id(), egui::vec2(width, width / aspect)));
        self.thumb_rect = Some(ui.add(image).rect);
    }

    fn roads_ui(&mut self, ui: &mut egui::Ui, cols: usize) {
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("road style")
                .selected_text(self.settings.style.title())
                .show_ui(ui, |ui| {
                    for style in RoadStyle::ALL {
                        ui.selectable_value(&mut self.settings.style, style, style.title());
                    }
                });
            ui.label("Roads").on_hover_text("The colours the map draws its roads in");
        });
        if self.settings.style != RoadStyle::Picked {
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("road detail")
                    .selected_text(self.settings.detail.title())
                    .show_ui(ui, |ui| {
                        for detail in Detail::ALL {
                            ui.selectable_value(&mut self.settings.detail, detail, detail.title());
                        }
                    });
                ui.label("Detail")
                    .on_hover_text("Which of the style's roads count: the major ones, or more");
            });
            let per_cell = self.picture.as_ref().map(|p| p.width() as f32 / cols.max(1) as f32);
            if self.settings.detail == Detail::All
                && let Some(per_cell) = per_cell.filter(|&p| p > ALL_PIXELS)
            {
                let wanted = (per_cell * cols as f32 / ALL_PIXELS).ceil();
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    format!("All streets need about {wanted} columns or more"),
                );
            }
        }
        let points = self.settings.points.len();
        let label = if points == 0 {
            "Tune…".to_owned()
        } else {
            format!("Tune… ({points})")
        };
        if ui
            .add_enabled(self.picture.is_some(), egui::Button::new(label))
            .on_hover_text("Pick road, water, wall and mud colours on the picture")
            .on_disabled_hover_text("Open a map picture first")
            .clicked()
        {
            self.tune.open(&self.settings);
        }
        ui.add(egui::Slider::new(&mut self.settings.tolerance, 0..=120).text("Tolerance"))
            .on_hover_text("How far a colour may be from a road's and still be road");
        ui.add(
            egui::Slider::new(&mut self.settings.coverage, 1..=100)
                .suffix("%")
                .text("Coverage"),
        )
        .on_hover_text("How much of a cell must be road for it to be road");
        ui.add(egui::Slider::new(&mut self.settings.widen, 0..=MOST_WIDEN).text("Road width"))
            .on_hover_text("Widens roads by quarter cells, so thin streets still make cells");
        ui.checkbox(&mut self.classified, "Show what was read")
            .on_hover_text("Roads white, water blue, parks and mud green, walls red");
    }

    /// Which roads count, and how they make cells, for OpenStreetMap data: its classes need no
    /// colours.
    fn osm_roads_ui(&mut self, ui: &mut egui::Ui, cols: usize) {
        let detail = self.settings.detail;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("osm detail")
                .selected_text(self.settings.detail.title())
                .show_ui(ui, |ui| {
                    for detail in Detail::ALL {
                        ui.selectable_value(&mut self.settings.detail, detail, detail.title());
                    }
                });
            ui.label("Detail").on_hover_text(
                "Which roads count: major (motorway to primary), secondary (and tertiary), or all, down to paths",
            );
        });
        // A new Detail lays the grid out again for its streets.
        if self.settings.detail != detail {
            self.fresh = true;
        }
        if let Some(needed) = self.osm.map.as_ref().and_then(|map| map.needed_cols(self.settings.detail)) {
            let text = format!("These streets want about {needed} columns");
            if needed > cols {
                ui.colored_label(ui.visuals().warn_fg_color, text)
                    .on_hover_text("Fewer columns run streets together; less Detail needs fewer");
            } else {
                ui.weak(text);
            }
        }
        ui.add(
            egui::Slider::new(&mut self.settings.coverage, 1..=100)
                .suffix("%")
                .text("Coverage"),
        )
        .on_hover_text("How much of a cell must be road for it to be road");
        ui.add(egui::Slider::new(&mut self.settings.widen, 0..=MOST_WIDEN).text("Road width"))
            .on_hover_text("Widens roads by quarter cells, so thin streets still make cells");
        ui.checkbox(&mut self.classified, "Show what was read")
            .on_hover_text("Roads white, water blue, parks green");
    }
}
