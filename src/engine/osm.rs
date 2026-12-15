//! Reads OpenStreetMap data, as Overpass returns it, into ground: roads drawn by their class,
//! water and parks filled, with no colours to guess.

use crate::engine::map::{Detail, Ground, GroundMap, MapSettings, PER_CELL};
use serde::Deserialize;

/// The most degrees a side of the area may span: about 25 km north to south.
pub(crate) const MOST_SPAN: f64 = 0.25;
/// Cells to the usual gap between streets: a street, a block and the next street, roughly.
const CELLS_PER_GAP: f32 = 3.0;
/// Where the data comes from.
pub(crate) const OVERPASS: &str = "https://overpass-api.de/api/interpreter";
/// Where places are looked up.
pub(crate) const NOMINATIM: &str = "https://nominatim.openstreetmap.org/search";
/// The credit OpenStreetMap's licence asks for wherever its data shows.
pub(crate) const CREDIT: &str = "© OpenStreetMap contributors";

/// An area, in degrees.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Bbox {
    pub(crate) south: f64,
    pub(crate) west: f64,
    pub(crate) north: f64,
    pub(crate) east: f64,
}

impl Bbox {
    /// Reads `south,west,north,east`, and checks the area is a small enough box on Earth.
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let numbers: Vec<f64> = text
            .split(',')
            .map(|part| {
                part.trim()
                    .parse::<f64>()
                    .map_err(|_| format!("not a number: '{}'", part.trim()))
            })
            .collect::<Result<_, _>>()?;
        let [south, west, north, east] = numbers[..] else {
            return Err("give the area as south,west,north,east".to_owned());
        };
        Self { south, west, north, east }.checked()
    }

    pub(crate) fn checked(self) -> Result<Self, String> {
        let Self { south, west, north, east } = self;
        if !(-90.0..=90.0).contains(&south) || !(-90.0..=90.0).contains(&north) {
            return Err("latitudes run from -90 to 90".to_owned());
        }
        if !(-180.0..=180.0).contains(&west) || !(-180.0..=180.0).contains(&east) {
            return Err("longitudes run from -180 to 180".to_owned());
        }
        if south >= north || west >= east {
            return Err("south must be below north, and west left of east".to_owned());
        }
        if north - south > MOST_SPAN || east - west > MOST_SPAN {
            return Err(format!("the area is too big: at most {MOST_SPAN}° a side"));
        }
        Ok(self)
    }

    /// Shrinks the area about its middle to at most [`MOST_SPAN`] a side, so a whole city's box
    /// from a search still fetches.
    pub(crate) fn capped(self) -> Self {
        let cap = |low: f64, high: f64| {
            let middle = (low + high) / 2.0;
            let half = ((high - low) / 2.0).min(MOST_SPAN / 2.0);
            (middle - half, middle + half)
        };
        let (south, north) = cap(self.south, self.north);
        let (west, east) = cap(self.west, self.east);
        Self { south, west, north, east }
    }

    /// The width over the height, as the area looks on a map.
    pub(crate) fn aspect(&self) -> f32 {
        let middle = ((self.south + self.north) / 2.0).to_radians();
        ((self.east - self.west) * middle.cos() / (self.north - self.south)) as f32
    }
}

impl std::fmt::Display for Bbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.5},{:.5},{:.5},{:.5}", self.south, self.west, self.north, self.east)
    }
}

/// The Overpass query for everything a map maze uses inside `bbox`.
pub(crate) fn overpass_query(bbox: &Bbox) -> String {
    let area = format!("({},{},{},{})", bbox.south, bbox.west, bbox.north, bbox.east);
    format!(
        "[out:json][timeout:60];(\
         way[\"highway\"]{area};\
         way[\"natural\"=\"water\"]{area};\
         way[\"waterway\"~\"^(riverbank|river|canal)$\"]{area};\
         way[\"leisure\"=\"park\"]{area};\
         way[\"landuse\"~\"^(grass|forest|meadow)$\"]{area};\
         relation[\"natural\"=\"water\"]{area};\
         relation[\"leisure\"=\"park\"]{area};\
         );out geom;"
    )
}

/// The query string to look a place up.
pub(crate) fn place_url(place: &str) -> String {
    let mut query = String::new();
    for byte in place.trim().bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => query.push(byte as char),
            b' ' => query.push('+'),
            _ => query.push_str(&format!("%{byte:02X}")),
        }
    }
    format!("{NOMINATIM}?format=jsonv2&limit=5&q={query}")
}

/// The body of an Overpass request.
pub(crate) fn overpass_form(bbox: &Bbox) -> String {
    let mut body = String::from("data=");
    for byte in overpass_query(bbox).bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => body.push(byte as char),
            _ => body.push_str(&format!("%{byte:02X}")),
        }
    }
    body
}

/// A place a search found.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Place {
    pub(crate) name: String,
    pub(crate) bbox: Bbox,
}

/// Reads Nominatim's answer.
pub(crate) fn parse_places(json: &str) -> Result<Vec<Place>, String> {
    #[derive(Deserialize)]
    struct Found {
        display_name: String,
        boundingbox: [String; 4],
    }
    let found: Vec<Found> =
        serde_json::from_str(json).map_err(|error| format!("the place search answered oddly: {error}"))?;
    let number = |text: &str| {
        text.parse::<f64>()
            .map_err(|_| format!("the place search answered oddly: '{text}'"))
    };
    found
        .into_iter()
        .map(|found| {
            let [south, north, west, east] = &found.boundingbox;
            Ok(Place {
                name: found.display_name,
                bbox: Bbox {
                    south: number(south)?,
                    west: number(west)?,
                    north: number(north)?,
                    east: number(east)?,
                },
            })
        })
        .collect()
}

/// What a way is, for drawing. Widths are in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Feature {
    /// A road of a tier (see [`road_tier`]).
    Road {
        tier: u8,
        width: f32,
    },
    /// A square or other paved area of a tier, filled.
    RoadArea {
        tier: u8,
    },
    WaterLine {
        width: f32,
    },
    WaterArea,
    ParkArea,
}

/// The tiers **Detail** counts: major, then secondary, then all.
fn tiers_counted(detail: Detail) -> u8 {
    match detail {
        Detail::Major => 1,
        Detail::Secondary => 2,
        Detail::All => 4,
    }
}

/// The tier of a highway class, and its usual width in metres, or none for one that is no
/// street: 0 major, 1 secondary, 2 minor streets, 3 paths.
fn road_tier(class: &str) -> Option<(u8, f32)> {
    Some(match class {
        "motorway" => (0, 20.0),
        "trunk" => (0, 16.0),
        "primary" => (0, 14.0),
        "motorway_link" | "trunk_link" | "primary_link" => (0, 8.0),
        "secondary" => (1, 12.0),
        "tertiary" => (1, 10.0),
        "secondary_link" | "tertiary_link" => (1, 7.0),
        "residential" | "unclassified" | "road" => (2, 8.0),
        "living_street" | "pedestrian" => (2, 6.0),
        "service" => (2, 5.0),
        "footway" | "path" | "cycleway" | "steps" | "track" | "bridleway" => (3, 3.0),
        _ => return None,
    })
}

type Tags = std::collections::HashMap<String, String>;

/// Reads a length in metres, as `width` tags give it: `12`, `12 m` or `12.5m`.
fn metres(text: &str) -> Option<f32> {
    let number = text.trim().trim_end_matches('m').trim().parse::<f32>().ok()?;
    (number > 0.0 && number < 200.0).then_some(number)
}

fn feature(tags: &Tags) -> Option<Feature> {
    let tag = |key: &str| tags.get(key).map(String::as_str);
    if let Some(class) = tag("highway") {
        // Closed to the public, or no street yet or any more.
        let closed = matches!(tag("access"), Some("private" | "no"))
            || matches!(tag("service"), Some("driveway" | "parking_aisle"));
        let (tier, usual) = road_tier(class).filter(|_| !closed)?;
        if tag("area") == Some("yes") {
            return Some(Feature::RoadArea { tier });
        }
        let lanes = tag("lanes")
            .and_then(|lanes| lanes.trim().parse::<f32>().ok())
            .filter(|&n| n > 0.0 && n < 20.0);
        let width = tag("width").and_then(metres).or(lanes.map(|n| n * 3.2)).unwrap_or(usual);
        return Some(Feature::Road { tier, width });
    }
    match (tag("natural"), tag("waterway"), tag("leisure"), tag("landuse")) {
        (Some("water"), ..) | (_, Some("riverbank"), ..) => Some(Feature::WaterArea),
        (_, Some(kind @ ("river" | "canal")), ..) => {
            let usual = if kind == "river" { 20.0 } else { 10.0 };
            Some(Feature::WaterLine {
                width: tag("width").and_then(metres).unwrap_or(usual),
            })
        }
        (_, _, Some("park"), _) | (.., Some("grass" | "forest" | "meadow")) => Some(Feature::ParkArea),
        _ => None,
    }
}

/// OpenStreetMap ways in an area, as lines of latitude and longitude.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct OsmMap {
    pub(crate) bbox: Bbox,
    ways: Vec<(Feature, Vec<(f64, f64)>)>,
}

impl OsmMap {
    /// Reads Overpass's `out geom` answer for `bbox`.
    pub(crate) fn parse(json: &str, bbox: Bbox) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Point {
            lat: f64,
            lon: f64,
        }
        #[derive(Deserialize)]
        struct Member {
            #[serde(default)]
            role: String,
            #[serde(default)]
            geometry: Vec<Point>,
        }
        #[derive(Deserialize)]
        struct Element {
            #[serde(default)]
            tags: Tags,
            #[serde(default)]
            geometry: Vec<Point>,
            #[serde(default)]
            members: Vec<Member>,
        }
        #[derive(Deserialize)]
        struct Answer {
            elements: Vec<Element>,
            #[serde(default)]
            remark: Option<String>,
        }
        let answer: Answer =
            serde_json::from_str(json).map_err(|error| format!("OpenStreetMap answered oddly: {error}"))?;
        let line = |points: &[Point]| points.iter().map(|p| (p.lat, p.lon)).collect::<Vec<_>>();
        let mut ways = vec![];
        for element in &answer.elements {
            let Some(feature) = feature(&element.tags) else { continue };
            if !element.geometry.is_empty() {
                ways.push((feature, line(&element.geometry)));
            }
            // A multipolygon's outer rings; its holes are left out.
            for member in element.members.iter().filter(|m| m.role == "outer" && !m.geometry.is_empty()) {
                ways.push((feature, line(&member.geometry)));
            }
        }
        if !ways.iter().any(|(feature, _)| matches!(feature, Feature::Road { .. })) {
            let why = answer.remark.map(|remark| format!(" ({remark})")).unwrap_or_default();
            return Err(format!("OpenStreetMap has no streets in this area{why}"));
        }
        Ok(Self { bbox, ways })
    }

    /// The ground of a grid of `rows` x `cols` cells: parks, then water, then roads over them, so
    /// bridges stay roads.
    pub(crate) fn ground(&self, rows: usize, cols: usize, settings: &MapSettings) -> GroundMap {
        let (width, height) = (cols.max(1) * PER_CELL, rows.max(1) * PER_CELL);
        let mut cells = vec![Ground::Other; width * height];
        let Bbox { south, west, north, east } = self.bbox;
        let to_pixel = |&(lat, lon): &(f64, f64)| {
            (
                ((lon - west) / (east - west) * width as f64) as f32,
                ((north - lat) / (north - south) * height as f64) as f32,
            )
        };
        let counted = tiers_counted(settings.detail);
        // Metres to pixels; a road is never drawn under a cell wide, so every counted road reads
        // on a coarse grid, wherever it crosses the cells.
        let per_metre = height as f32 / self.size_m().1;
        let half = |metres: f32| (metres * per_metre / 2.0).max(PER_CELL as f32 / 2.0);
        let mut layer = |wanted: &dyn Fn(Feature) -> Option<(Ground, f32, bool)>| {
            for (feature, line) in &self.ways {
                let Some((ground, half, area)) = wanted(*feature) else { continue };
                let points: Vec<(f32, f32)> = line.iter().map(to_pixel).collect();
                if area {
                    fill_polygon(&mut cells, width, height, &points, ground);
                } else {
                    for pair in points.windows(2) {
                        draw_line(&mut cells, width, height, pair[0], pair[1], half, ground);
                    }
                }
            }
        };
        if settings.parks {
            layer(&|feature| (feature == Feature::ParkArea).then_some((Ground::Park, 0.0, true)));
        }
        layer(&|feature| match feature {
            Feature::WaterArea => Some((Ground::Water, 0.0, true)),
            Feature::WaterLine { width } => Some((Ground::Water, half(width), false)),
            _ => None,
        });
        layer(&|feature| match feature {
            Feature::Road { tier, width } if tier < counted => Some((Ground::Road, half(width), false)),
            Feature::RoadArea { tier } if tier < counted => Some((Ground::Road, 0.0, true)),
            _ => None,
        });
        GroundMap::from_cells(width, height, cells, settings.widen)
    }

    /// The area's width and height in metres.
    fn size_m(&self) -> (f32, f32) {
        let Bbox { south, west, north, east } = self.bbox;
        let middle = ((south + north) / 2.0).to_radians();
        (((east - west) * 111_320.0 * middle.cos()) as f32, ((north - south) * 110_574.0) as f32)
    }

    /// The columns a grid needs for the streets **Detail** counts to keep blocks between them:
    /// about two and a half cells to the usual gap between streets, from the counted length of
    /// street in the area. None without counted streets.
    pub(crate) fn needed_cols(&self, detail: Detail) -> Option<usize> {
        let counted = tiers_counted(detail);
        let (width_m, height_m) = self.size_m();
        let Bbox { south, west, north, east } = self.bbox;
        let to_metres = |&(lat, lon): &(f64, f64)| {
            (((lon - west) / (east - west)) as f32 * width_m, ((north - lat) / (north - south)) as f32 * height_m)
        };
        let inside = |(x, y): (f32, f32)| (0.0..=width_m).contains(&x) && (0.0..=height_m).contains(&y);
        let length: f32 = self
            .ways
            .iter()
            .filter(|(feature, _)| matches!(feature, Feature::Road { tier, .. } if *tier < counted))
            .flat_map(|(_, line)| line.windows(2).map(|pair| (to_metres(&pair[0]), to_metres(&pair[1]))))
            .filter(|&(a, b)| inside(a) || inside(b))
            .map(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1))
            .sum();
        if length <= 0.0 {
            return None;
        }
        // Parallel streets a gap apart lay half as much street as the area over the gap, twice.
        let gap = 2.0 * width_m * height_m / length;
        Some((width_m / (gap / CELLS_PER_GAP)).ceil() as usize)
    }

    /// The most detailed **Detail** whose streets fit `most` columns, or major roads.
    pub(crate) fn suggested_detail(&self, most: usize) -> Detail {
        [Detail::All, Detail::Secondary]
            .into_iter()
            .find(|&detail| self.needed_cols(detail).is_some_and(|cols| cols <= most))
            .unwrap_or(Detail::Major)
    }

    /// The area as a picture to show under the maze: every road, by tier, on dark ground.
    pub(crate) fn picture(&self, longest: u32) -> image::RgbaImage {
        let aspect = self.bbox.aspect().max(0.01);
        let (w, h) = if aspect >= 1.0 {
            (longest, ((longest as f32 / aspect) as u32).max(1))
        } else {
            (((longest as f32 * aspect) as u32).max(1), longest)
        };
        let settings = MapSettings {
            detail: Detail::All,
            ..MapSettings::default()
        };
        let ground = self.ground(h as usize / PER_CELL, w as usize / PER_CELL, &settings);
        ground.picture()
    }
}

/// Sets every pixel within `half` of the segment from `a` to `b` (at least the pixels it crosses).
fn draw_line(
    cells: &mut [Ground],
    width: usize,
    height: usize,
    a: (f32, f32),
    b: (f32, f32),
    half: f32,
    ground: Ground,
) {
    let reach = half.max(0.5);
    let (x0, x1) = ((a.0.min(b.0) - reach).floor().max(0.0), (a.0.max(b.0) + reach).ceil());
    let (y0, y1) = ((a.1.min(b.1) - reach).floor().max(0.0), (a.1.max(b.1) + reach).ceil());
    let (x1, y1) = (x1.min(width as f32), y1.min(height as f32));
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let mut y = y0;
    while y < y1 {
        let mut x = x0;
        while x < x1 {
            let (px, py) = (x + 0.5, y + 0.5);
            let t = if length > 0.0 {
                (((px - a.0) * dx + (py - a.1) * dy) / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (cx, cy) = (a.0 + t * dx, a.1 + t * dy);
            if (px - cx).powi(2) + (py - cy).powi(2) <= reach * reach {
                cells[y as usize * width + x as usize] = ground;
            }
            x += 1.0;
        }
        y += 1.0;
    }
}

/// Fills the pixels whose centres are inside the ring `points` (even-odd).
fn fill_polygon(cells: &mut [Ground], width: usize, height: usize, points: &[(f32, f32)], ground: Ground) {
    if points.len() < 3 {
        return;
    }
    let low = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize;
    let high = (points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max).ceil().max(0.0) as usize).min(height);
    for y in low..high {
        let py = y as f32 + 0.5;
        let mut crossings: Vec<f32> = points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .filter(|(a, b)| (a.1 <= py) != (b.1 <= py))
            .map(|(a, b)| a.0 + (py - a.1) / (b.1 - a.1) * (b.0 - a.0))
            .collect();
        crossings.sort_by(f32::total_cmp);
        for pair in crossings.as_chunks::<2>().0 {
            let from = (pair[0] - 0.5).ceil().max(0.0) as usize;
            let to = ((pair[1] - 0.5).floor() + 1.0).clamp(0.0, width as f32) as usize;
            for x in from..to {
                cells[y * width + x] = ground;
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::engine::map::{MapKind, map_maze};
    use crate::maze::{OPEN, Terrain, UnitShape, VOID};

    /// A 0.01° square at the equator: a grid of residential streets every 0.002°, a primary road
    /// across the middle, a lake on the left with the primary road bridging it, and a park.
    pub(crate) fn fixture() -> (String, Bbox) {
        let bbox = Bbox {
            south: 0.0,
            west: 0.0,
            north: 0.01,
            east: 0.01,
        };
        let way = |tags: &str, points: &[(f64, f64)]| {
            let geometry: Vec<String> = points
                .iter()
                .map(|(lat, lon)| format!("{{\"lat\":{lat},\"lon\":{lon}}}"))
                .collect();
            format!("{{\"type\":\"way\",\"tags\":{{{tags}}},\"geometry\":[{}]}}", geometry.join(","))
        };
        let mut elements = vec![];
        for i in 0..=5 {
            let at = 0.0005 + 0.002 * f64::from(i);
            elements.push(way("\"highway\":\"residential\"", &[(0.0, at), (0.01, at)]));
            elements.push(way("\"highway\":\"residential\"", &[(at, 0.0), (at, 0.01)]));
        }
        elements.push(way("\"highway\":\"primary\"", &[(0.005, 0.0), (0.005, 0.01)]));
        elements.push(way(
            "\"natural\":\"water\"",
            &[(0.0041, 0.0006), (0.0041, 0.0024), (0.0059, 0.0024), (0.0059, 0.0006), (0.0041, 0.0006)],
        ));
        elements.push(way(
            "\"leisure\":\"park\"",
            &[(0.0061, 0.0061), (0.0061, 0.0079), (0.0079, 0.0079), (0.0079, 0.0061), (0.0061, 0.0061)],
        ));
        elements.push(way("\"building\":\"yes\"", &[(0.001, 0.001), (0.002, 0.002)]));
        (format!("{{\"elements\":[{}]}}", elements.join(",")), bbox)
    }

    fn town() -> OsmMap {
        let (json, bbox) = fixture();
        OsmMap::parse(&json, bbox).unwrap()
    }

    #[test]
    fn areas_are_read_and_checked() {
        let bbox = Bbox::parse(" 23.7, 90.35 ,23.8,90.45").unwrap();
        assert_eq!((bbox.south, bbox.east), (23.7, 90.45));
        assert_eq!(Bbox::parse(&bbox.to_string()).unwrap(), bbox);
        assert!(Bbox::parse("1,2,3").is_err());
        assert!(Bbox::parse("1,2,0,3").unwrap_err().contains("south"));
        assert!(Bbox::parse("0,0,1,1").unwrap_err().contains("too big"));
        assert!(Bbox::parse("0,0,x,1").unwrap_err().contains("'x'"));
        let city = Bbox {
            south: 23.6,
            west: 90.2,
            north: 24.0,
            east: 90.6,
        };
        let capped = city.capped();
        assert!(capped.checked().is_ok() && (capped.south + capped.north - 47.6).abs() < 1e-9);
        assert!((bbox.aspect() - 0.916).abs() < 0.01, "{}", bbox.aspect());
    }

    #[test]
    fn queries_ask_for_streets_water_and_parks_in_the_area() {
        let bbox = Bbox::parse("1,2,1.1,2.1").unwrap();
        let query = overpass_query(&bbox);
        assert!(query.contains("way[\"highway\"](1,2,1.1,2.1)") && query.contains("out geom"));
        assert!(overpass_form(&bbox).starts_with("data=%5Bout%3Ajson%5D"));
        assert_eq!(place_url("São Paulo"), format!("{NOMINATIM}?format=jsonv2&limit=5&q=S%C3%A3o+Paulo"));
        let places =
            parse_places(r#"[{"display_name":"Dhaka","boundingbox":["23.6","23.9","90.3","90.5"],"lat":"23.7"}]"#)
                .unwrap();
        assert_eq!(places[0].name, "Dhaka");
        assert_eq!(places[0].bbox.west, 90.3);
        assert!(parse_places("{}").is_err());
    }

    #[test]
    fn ways_are_drawn_where_they_lie() {
        let all = MapSettings {
            detail: Detail::All,
            ..MapSettings::default()
        };
        let map = town().ground(50, 50, &all);
        let ground = map.picture();
        let at = |x: u32, y: u32| ground.get_pixel(x, y).0;
        // 200 x 200 pixels: streets at x 10, 50, 90 ... and y 30, 70, 110 ...; the primary at y 100.
        assert_eq!(at(10, 30), Ground::Road.color().0);
        assert_eq!(at(30, 100), Ground::Road.color().0, "the bridge stays road");
        assert_eq!(at(30, 90), Ground::Water.color().0);
        assert_eq!(at(140, 60), Ground::Park.color().0);
        assert_eq!(at(30, 40), Ground::Other.color().0);
        // Major only: the residential streets go.
        let major = town().ground(
            50,
            50,
            &MapSettings {
                detail: Detail::Major,
                ..MapSettings::default()
            },
        );
        assert_eq!(major.picture().get_pixel(10, 30).0, Ground::Other.color().0);
        assert!(
            OsmMap::parse(r#"{"elements":[],"remark":"runtime error: timeout"}"#, town().bbox)
                .unwrap_err()
                .contains("timeout")
        );
    }

    #[test]
    fn roads_are_read_by_their_tags() {
        let bbox = Bbox {
            south: 0.0,
            west: 0.0,
            north: 0.01,
            east: 0.01,
        };
        let json = |tags: &str, closed: bool| {
            let mut points = vec!["{\"lat\":0.004,\"lon\":0.002}", "{\"lat\":0.004,\"lon\":0.008}"];
            if closed {
                points.extend(["{\"lat\":0.006,\"lon\":0.008}", "{\"lat\":0.006,\"lon\":0.002}", points[0]]);
            }
            let street = "{\"tags\":{\"highway\":\"primary\"},\"geometry\":[{\"lat\":0.009,\"lon\":0},{\"lat\":0.009,\"lon\":0.01}]}";
            format!("{{\"elements\":[{street},{{\"tags\":{{{tags}}},\"geometry\":[{}]}}]}}", points.join(","))
        };
        // At 200 pixels to 0.01° (about 1.1 km), a pixel is about 5.5 m: the road runs along y 120.
        let road_rows = |tags: &str, closed: bool| {
            let map = OsmMap::parse(&json(tags, closed), bbox).unwrap();
            let ground = map
                .ground(
                    50,
                    50,
                    &MapSettings {
                        detail: Detail::All,
                        ..MapSettings::default()
                    },
                )
                .picture();
            (60..140)
                .filter(|&y| ground.get_pixel(100, y).0 == Ground::Road.color().0)
                .count()
        };
        assert_eq!(road_rows("\"highway\":\"residential\"", false), 4, "a cell wide at least");
        assert_eq!(road_rows("\"highway\":\"residential\",\"width\":\"44 m\"", false), 8);
        assert_eq!(road_rows("\"highway\":\"residential\",\"lanes\":\"10\"", false), 6);
        for gone in [
            "\"highway\":\"construction\"",
            "\"highway\":\"service\",\"access\":\"private\"",
            "\"highway\":\"service\",\"service\":\"driveway\"",
        ] {
            assert_eq!(road_rows(gone, false), 0, "{gone}");
        }
        assert_eq!(road_rows("\"highway\":\"pedestrian\",\"area\":\"yes\"", true), 40, "a square is filled");
        // Paths count only with All.
        let path = OsmMap::parse(&json("\"highway\":\"footway\"", false), bbox).unwrap();
        let secondary = path.ground(50, 50, &MapSettings::default()).picture();
        assert_ne!(secondary.get_pixel(100, 120).0, Ground::Road.color().0);
    }

    #[test]
    fn the_size_and_detail_follow_how_close_the_streets_are() {
        // Streets every 0.002° (about 220 m) both ways: a gap of about 170 m, so 20 columns.
        let town = town();
        let all = town.needed_cols(Detail::All).unwrap();
        assert!((14..=20).contains(&all), "{all}");
        assert!(town.needed_cols(Detail::Major).unwrap() < 4);
        assert_eq!(town.needed_cols(Detail::Secondary), town.needed_cols(Detail::Major), "no secondary roads");
        assert_eq!(town.suggested_detail(30), Detail::All);
        assert_eq!(town.suggested_detail(10), Detail::Secondary);
    }

    #[test]
    fn an_osm_area_makes_streets_and_mazes() {
        let ground = town().ground(
            50,
            50,
            &MapSettings {
                detail: Detail::All,
                ..MapSettings::default()
            },
        );
        let streets = map_maze(UnitShape::Square, 50, 50, &ground, &MapSettings::default()).unwrap();
        let maze = &streets.maze;
        assert_eq!(maze.data[7][2], OPEN, "a residential street");
        assert_eq!(maze.data[25][7], OPEN, "the bridge");
        assert_eq!(maze.terrain(25, 7), Terrain::Water);
        assert_ne!(maze.data[12][7], OPEN, "a block");
        let land = MapSettings {
            kind: MapKind::InLand,
            detail: Detail::All,
            ..MapSettings::default()
        };
        let land = map_maze(UnitShape::Hexagon, 50, 50, &ground, &land).unwrap();
        assert_eq!(land.maze.data[22][5], VOID, "the lake is not land");
    }
}
