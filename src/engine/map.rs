//! Makes a maze from a picture of a map: its streets, its water and its parks.

use crate::engine::blank_maze;
use crate::engine::mask::{cell_points, keep_largest};
use crate::engine::reach::farthest_from;
use crate::maze::{BLOCK, Maze, Node, NodeFactory, OPEN, Terrain, UnitShape, VOID};
use image::{Rgba, RgbaImage};
use std::collections::{HashMap, VecDeque};

/// What the map becomes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, clap::ValueEnum, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum MapKind {
    /// The street network itself, loops and all, ready to solve
    #[default]
    Streets,
    /// A perfect maze carved inside the streets
    InStreets,
    /// A maze over the land, everything but the water
    InLand,
}

impl MapKind {
    /// The kinds that cut an outline for a generator.
    pub(crate) const OUTLINES: [MapKind; 2] = [MapKind::InStreets, MapKind::InLand];

    /// The name of an outline kind.
    pub(crate) fn title(self) -> &'static str {
        match self {
            MapKind::Streets | MapKind::InStreets => "Streets",
            MapKind::InLand => "Land",
        }
    }

    /// Whether a generator carves the maze, rather than the map giving it whole.
    pub(crate) fn carves(self) -> bool {
        self != MapKind::Streets
    }
}

/// The colours roads are drawn in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, clap::ValueEnum, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum RoadStyle {
    /// Pale yellow and orange roads on a light map
    #[default]
    Light,
    /// Blue-grey, pale blue and grey roads on a near-white map
    Grey,
    /// Grey roads on a near-black map
    Dark,
    /// Colours picked from the picture
    Picked,
}

impl RoadStyle {
    pub(crate) const ALL: [RoadStyle; 4] = [RoadStyle::Light, RoadStyle::Grey, RoadStyle::Dark, RoadStyle::Picked];

    pub(crate) fn title(self) -> &'static str {
        match self {
            RoadStyle::Light => "Light map",
            RoadStyle::Grey => "Grey roads",
            RoadStyle::Dark => "Dark map",
            RoadStyle::Picked => "Picked",
        }
    }

    /// The style's road colours: major, secondary and minor.
    fn tiers(self) -> [&'static [[u8; 3]]; 3] {
        match self {
            RoadStyle::Light => [&[[248, 196, 113], [252, 214, 164]], &[[254, 240, 180], [253, 226, 147]], &[]],
            RoadStyle::Grey => [&[[140, 165, 193]], &[[208, 225, 233]], &[[221, 221, 221]]],
            RoadStyle::Dark => [&[[124, 124, 124]], &[[100, 104, 110]], &[[80, 84, 92], [60, 64, 72]]],
            RoadStyle::Picked => [&[], &[], &[]],
        }
    }
}

/// Which of a style's roads count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Detail {
    Major,
    #[default]
    Secondary,
    All,
}

impl Detail {
    pub(crate) const ALL: [Detail; 3] = [Detail::Major, Detail::Secondary, Detail::All];

    pub(crate) fn title(self) -> &'static str {
        match self {
            Detail::Major => "Major",
            Detail::Secondary => "Major + secondary",
            Detail::All => "All",
        }
    }
}

/// The ground a point picked on the picture stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum PickGround {
    Road,
    Water,
    Wall,
    Mud,
}

impl PickGround {
    pub(crate) const ALL: [PickGround; 4] = [PickGround::Road, PickGround::Water, PickGround::Wall, PickGround::Mud];

    pub(crate) fn title(self) -> &'static str {
        match self {
            PickGround::Road => "Road",
            PickGround::Water => "Water",
            PickGround::Wall => "Wall",
            PickGround::Mud => "Mud",
        }
    }

    /// How the classified picture shows this ground.
    pub(crate) fn color(self) -> Rgba<u8> {
        match self {
            PickGround::Road => Ground::Road,
            PickGround::Water => Ground::Water,
            PickGround::Wall => Ground::Blocked,
            PickGround::Mud => Ground::Park,
        }
        .color()
    }
}

/// A point picked on the picture: its colour stands for `ground` all over the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub(crate) struct MapPoint {
    pub(crate) ground: PickGround,
    /// Where it was picked, in the picture's pixels; none for a colour given by hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) at: Option<(u32, u32)>,
    pub(crate) color: [u8; 3],
}

/// How the picture is read.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct MapSettings {
    pub(crate) kind: MapKind,
    pub(crate) style: RoadStyle,
    /// Which of the style's roads count; picked colours always do.
    pub(crate) detail: Detail,
    /// Points picked on the picture. Road colours add to the style's (and are all there is with
    /// [`RoadStyle::Picked`]); water and mud colours add to the guesses; wall colours win over all.
    pub(crate) points: Vec<MapPoint>,
    /// How far, in RGB, a pixel may be from a road colour and still be road.
    pub(crate) tolerance: u8,
    /// The share of a cell, in percent, that must be road for the cell to be road.
    pub(crate) coverage: u8,
    /// How many read pixels, a quarter cell each, roads are widened by, so thin streets still make cells.
    pub(crate) widen: u8,
    /// Whether open cells over water get water terrain, in Streets.
    pub(crate) water: bool,
    /// Whether open cells over parks get mud terrain, in Streets.
    pub(crate) parks: bool,
}

impl Default for MapSettings {
    fn default() -> Self {
        Self {
            kind: MapKind::default(),
            style: RoadStyle::default(),
            detail: Detail::default(),
            points: vec![],
            tolerance: 30,
            coverage: 25,
            widen: 0,
            water: true,
            parks: true,
        }
    }
}

/// The most read pixels roads are widened by.
pub(crate) const MOST_WIDEN: u8 = 4;

impl MapSettings {
    /// Every road colour, and whether it counts. All of a style's colours are matched, so a
    /// minor street near a secondary road's colour is still read as minor and left out.
    fn road_colors(&self) -> Vec<([u8; 3], bool)> {
        let counted = match self.detail {
            Detail::Major => 1,
            Detail::Secondary => 2,
            Detail::All => 3,
        };
        let tiers = self.style.tiers();
        let mut colors: Vec<_> = (0..3)
            .flat_map(|tier| tiers[tier].iter().map(move |&c| (c, tier < counted)))
            .collect();
        colors.extend(self.picked(PickGround::Road).map(|c| (c, true)));
        colors
    }

    /// The colours picked for `ground`.
    pub(crate) fn picked(&self, ground: PickGround) -> impl Iterator<Item = [u8; 3]> + '_ {
        self.points.iter().filter(move |p| p.ground == ground).map(|p| p.color)
    }

    /// Every colour a pixel is matched against.
    fn palette(&self) -> Palette {
        Palette {
            roads: self.road_colors(),
            water: self.picked(PickGround::Water).collect(),
            mud: self.picked(PickGround::Mud).collect(),
            walls: self.picked(PickGround::Wall).collect(),
            reach: u32::from(self.tolerance).pow(2),
        }
    }
}

/// The colours a pixel is matched against, and how near it must be.
struct Palette {
    /// Road colours, and whether each counts as road.
    roads: Vec<([u8; 3], bool)>,
    water: Vec<[u8; 3]>,
    mud: Vec<[u8; 3]>,
    walls: Vec<[u8; 3]>,
    /// The squared distance within which a colour matches.
    reach: u32,
}

/// What a pixel of the map shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ground {
    Other,
    Road,
    Water,
    Park,
    /// Text and icons, filled from the ground around them.
    Unknown,
    /// Picked as a wall: never open.
    Blocked,
}

/// How many kinds of [`Ground`] there are.
const GROUNDS: usize = 6;

impl Ground {
    /// How the classified picture shows it.
    pub(crate) fn color(self) -> Rgba<u8> {
        match self {
            Ground::Other | Ground::Unknown => Rgba([40, 40, 40, 255]),
            Ground::Road => Rgba([255, 255, 255, 255]),
            Ground::Water => Rgba([70, 130, 230, 255]),
            Ground::Park => Rgba([70, 180, 90, 255]),
            Ground::Blocked => Rgba([200, 60, 60, 255]),
        }
    }
}

/// A wall colour first, then road if near a road colour, then water or park by picked colour or
/// hue. On a light map, text and icons (very dark, strongly coloured or pure white pixels) are
/// unknown.
fn classify_pixel(pixel: Rgba<u8>, palette: &Palette, light: bool) -> Ground {
    let [r, g, b, a] = pixel.0;
    if a < 128 {
        return Ground::Other;
    }
    let distance = |c: &[u8; 3]| {
        let d = |x: u8, y: u8| u32::from(x.abs_diff(y)).pow(2);
        d(r, c[0]) + d(g, c[1]) + d(b, c[2])
    };
    let near = |colors: &[[u8; 3]]| colors.iter().any(|c| distance(c) <= palette.reach);
    if near(&palette.walls) {
        return Ground::Blocked;
    }
    // The nearest road colour within reach: a road if it counts, a road left out if not.
    let nearest = palette
        .roads
        .iter()
        .map(|(c, counts)| (distance(c), *counts))
        .filter(|&(d, _)| d <= palette.reach)
        .min_by_key(|&(d, _)| d);
    let (high, low) = (r.max(g).max(b), r.min(g).min(b));
    let (r, g, b) = (i32::from(r), i32::from(g), i32::from(b));
    // A road left out by Detail is no road, but a picked colour may still claim it.
    let left_out = nearest.is_some_and(|(_, counts)| !counts);
    if nearest.is_some_and(|(_, counts)| counts) {
        Ground::Road
    } else if near(&palette.water) {
        Ground::Water
    } else if near(&palette.mud) {
        Ground::Park
    } else if left_out {
        Ground::Other
    } else if b > r + 40 && g > r + 30 {
        Ground::Water
    } else if g > r + 15 && g > b + 10 {
        Ground::Park
    } else if light && (high < 100 || low >= 248 || (high > 60 && f32::from(high - low) > 0.45 * f32::from(high))) {
        Ground::Unknown
    } else {
        Ground::Other
    }
}

/// Whether most of the picture is light, from a sample of its pixels.
fn is_light(picture: &RgbaImage) -> bool {
    let step = (picture.pixels().len() / 4096).max(1);
    let (mut light, mut all) = (0usize, 0usize);
    for pixel in picture.pixels().step_by(step) {
        let [r, g, b, _] = pixel.0;
        all += 1;
        if u32::from(r) + u32::from(g) + u32::from(b) > 3 * 128 {
            light += 1;
        }
    }
    light * 2 > all
}

/// The picture read into ground, at about four pixels a cell.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct GroundMap {
    width: usize,
    height: usize,
    cells: Vec<Ground>,
}

/// Pixels a cell is read at.
pub(crate) const PER_CELL: usize = 4;
/// Road groups smaller than this many cells are specks, such as icons, and are dropped.
const SPECK_CELLS: usize = 3;

impl GroundMap {
    /// Reads `picture` for a grid of `rows` x `cols` cells.
    pub(crate) fn read(picture: &RgbaImage, rows: usize, cols: usize, settings: &MapSettings) -> Result<Self, String> {
        let (full_w, full_h) = (picture.width() as usize, picture.height() as usize);
        if full_w == 0 || full_h == 0 {
            return Err("the map picture is empty".to_owned());
        }
        let palette = settings.palette();
        if !palette.roads.iter().any(|&(_, counts)| counts) {
            return Err("pick a road colour first: Tune…, then click a road".to_owned());
        }
        let width = (cols.max(1) * PER_CELL).min(full_w);
        let height = (rows.max(1) * PER_CELL).min(full_h);
        // Each small pixel counts the ground of the picture's pixels it covers; a thin road
        // still counts when it is a fifth of them.
        let mut counts = vec![[0u32; GROUNDS]; width * height];
        let light = is_light(picture);
        for (x, y, pixel) in picture.enumerate_pixels() {
            let at = (y as usize * height / full_h) * width + x as usize * width / full_w;
            counts[at][classify_pixel(*pixel, &palette, light) as usize] += 1;
        }
        let cells = counts
            .iter()
            .map(|count| {
                let all = count.iter().sum::<u32>().max(1);
                let most = |ground: Ground| count[ground as usize] * 2 >= all;
                if most(Ground::Blocked) {
                    Ground::Blocked
                } else if count[Ground::Road as usize] * 5 >= all {
                    Ground::Road
                } else if most(Ground::Water) {
                    Ground::Water
                } else if most(Ground::Park) {
                    Ground::Park
                } else if most(Ground::Unknown) {
                    Ground::Unknown
                } else {
                    Ground::Other
                }
            })
            .collect();
        let mut map = Self { width, height, cells };
        map.fill_unknown();
        map.close_roads();
        map.drop_specks();
        for _ in 0..settings.widen {
            map.widen_roads();
        }
        Ok(map)
    }

    /// Ground drawn rather than read, such as from OpenStreetMap, widened by `widen` pixels.
    pub(crate) fn from_cells(width: usize, height: usize, cells: Vec<Ground>, widen: u8) -> Self {
        let mut map = Self { width, height, cells };
        for _ in 0..widen {
            map.widen_roads();
        }
        map
    }

    fn at(&self, x: usize, y: usize) -> Ground {
        self.cells[y * self.width + x]
    }

    /// The ground at a point given as fractions of the picture's size.
    fn at_fraction(&self, x: f32, y: f32) -> Ground {
        let along = |fraction: f32, length: usize| ((fraction * length as f32).max(0.0) as usize).min(length - 1);
        self.at(along(x, self.width), along(y, self.height))
    }

    /// The pixels beside pixel `i`, across its edges.
    fn beside(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (w, h) = (self.width, self.height);
        let (x, y) = (i % w, i / w);
        [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then(|| i + 1),
            (y > 0).then(|| i - w),
            (y + 1 < h).then(|| i + w),
        ]
        .into_iter()
        .flatten()
    }

    /// The groups of pixels joined across edges for which `inside` holds.
    fn groups(&self, inside: impl Fn(Ground) -> bool) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.cells.len()];
        let mut groups = vec![];
        for start in 0..self.cells.len() {
            if !inside(self.cells[start]) || std::mem::replace(&mut seen[start], true) {
                continue;
            }
            let (mut group, mut queue) = (vec![], VecDeque::from([start]));
            while let Some(i) = queue.pop_front() {
                group.push(i);
                for n in self.beside(i) {
                    if inside(self.cells[n]) && !std::mem::replace(&mut seen[n], true) {
                        queue.push_back(n);
                    }
                }
            }
            groups.push(group);
        }
        groups
    }

    /// Fills each patch of text or icons with the ground most common around it; where roads meet
    /// it from more than one side, they are drawn on through it, as wide as they arrive.
    fn fill_unknown(&mut self) {
        let w = self.width;
        for blob in self.groups(|g| g == Ground::Unknown) {
            let mut ring: Vec<usize> = blob.iter().flat_map(|&i| self.beside(i)).collect();
            ring.sort_unstable();
            ring.dedup();
            ring.retain(|&i| self.cells[i] != Ground::Unknown);
            let mut tally = [0usize; GROUNDS];
            for &i in &ring {
                tally[self.cells[i] as usize] += 1;
            }
            let fill = [Ground::Road, Ground::Water, Ground::Park, Ground::Blocked, Ground::Other]
                .into_iter()
                .max_by_key(|&g| tally[g as usize])
                .filter(|&g| tally[g as usize] > 0)
                .unwrap_or(Ground::Other);
            for &i in &blob {
                self.cells[i] = fill;
            }
            if fill == Ground::Road {
                continue;
            }
            // The road pixels of the ring, in groups touching at edges or corners.
            let roads: Vec<usize> = ring.into_iter().filter(|&i| self.cells[i] == Ground::Road).collect();
            let mut entries: Vec<Vec<usize>> = vec![];
            for &i in &roads {
                let touches = |&j: &usize| (i % w).abs_diff(j % w) <= 1 && (i / w).abs_diff(j / w) <= 1;
                let joined: Vec<usize> = (0..entries.len()).filter(|&e| entries[e].iter().any(touches)).collect();
                let mut entry = vec![i];
                for e in joined.into_iter().rev() {
                    entry.extend(entries.swap_remove(e));
                }
                entries.push(entry);
            }
            if entries.len() < 2 {
                continue;
            }
            let centre = |entry: &[usize]| {
                let n = entry.len() as f32;
                let x = entry.iter().map(|&i| (i % w) as f32).sum::<f32>() / n;
                let y = entry.iter().map(|&i| (i / w) as f32).sum::<f32>() / n;
                (x, y)
            };
            let ends: Vec<_> = entries.iter().map(|e| (centre(e), e.len())).collect();
            let hub = (
                ends.iter().map(|e| e.0.0).sum::<f32>() / ends.len() as f32,
                ends.iter().map(|e| e.0.1).sum::<f32>() / ends.len() as f32,
            );
            let in_blob: std::collections::HashSet<usize> = blob.iter().copied().collect();
            for ((x, y), width) in ends {
                let reach = (width.saturating_sub(1) / 2) as isize;
                let steps = ((hub.0 - x).abs().max((hub.1 - y).abs()).ceil() as usize).max(1);
                for step in 0..=steps {
                    let t = step as f32 / steps as f32;
                    let (px, py) = ((x + (hub.0 - x) * t).round() as isize, (y + (hub.1 - y) * t).round() as isize);
                    for dy in -reach..=reach {
                        for dx in -reach..=reach {
                            let (nx, ny) = (px + dx, py + dy);
                            if nx < 0 || ny < 0 || nx as usize >= w || ny as usize >= self.height {
                                continue;
                            }
                            let i = ny as usize * w + nx as usize;
                            if in_blob.contains(&i) {
                                self.cells[i] = Ground::Road;
                            }
                        }
                    }
                }
            }
        }
    }

    /// Whether pixel `(x, y)` has a neighbour, edges or corners, for which `set` is `want`.
    fn around(&self, set: &[bool], x: usize, y: usize, want: bool) -> bool {
        let (w, h) = (self.width, self.height);
        (y.saturating_sub(1)..=(y + 1).min(h - 1))
            .any(|ny| (x.saturating_sub(1)..=(x + 1).min(w - 1)).any(|nx| set[ny * w + nx] == want))
    }

    /// Widens roads by one pixel, then narrows them again, bridging gaps such as labels; walls
    /// stay walls.
    fn close_roads(&mut self) {
        let w = self.width;
        let roads: Vec<bool> = self.cells.iter().map(|&g| g == Ground::Road).collect();
        let wide: Vec<bool> = (0..roads.len())
            .map(|i| roads[i] || self.around(&roads, i % w, i / w, true))
            .collect();
        let closed: Vec<bool> = (0..roads.len())
            .map(|i| wide[i] && !self.around(&wide, i % w, i / w, false))
            .collect();
        for (cell, road) in self.cells.iter_mut().zip(closed) {
            if road && *cell != Ground::Blocked {
                *cell = Ground::Road;
            }
        }
    }

    /// Widens roads by one pixel, never over walls.
    fn widen_roads(&mut self) {
        let w = self.width;
        let roads: Vec<bool> = self.cells.iter().map(|&g| g == Ground::Road).collect();
        for i in 0..roads.len() {
            if self.cells[i] != Ground::Blocked && self.around(&roads, i % w, i / w, true) {
                self.cells[i] = Ground::Road;
            }
        }
    }

    /// Turns small groups of road pixels into other ground.
    fn drop_specks(&mut self) {
        let least = SPECK_CELLS * PER_CELL * PER_CELL;
        for group in self.groups(|g| g == Ground::Road) {
            if group.len() < least {
                for i in group {
                    self.cells[i] = Ground::Other;
                }
            }
        }
    }

    /// The ground as a picture: roads white, water blue, parks green, walls red, the rest dark.
    pub(crate) fn picture(&self) -> RgbaImage {
        RgbaImage::from_fn(self.width as u32, self.height as u32, |x, y| self.at(x as usize, y as usize).color())
    }
}

/// The share of each ground in each blank cell of `maze`, and the cell's centre as fractions of the picture.
fn cell_ground(maze: &Maze, map: &GroundMap) -> Vec<(Node, [f32; GROUNDS], (f32, f32))> {
    cell_points(maze, true)
        .into_iter()
        .map(|(node, points)| {
            let mut shares = [0.0; GROUNDS];
            for &(x, y) in &points {
                shares[map.at_fraction(x, y) as usize] += 1.0 / points.len() as f32;
            }
            (node, shares, points[0])
        })
        .collect()
}

/// Joins road cells that touch only at a corner, such as along a diagonal street, by opening the
/// cell between them that has the most road. Cells count as touching at a corner when they share a
/// neighbour and their centres are closer than one and a half times the nearest neighbour's.
fn join_corners(maze: &Maze, ground: &[(Node, [f32; GROUNDS], (f32, f32))], road: &mut HashMap<Node, bool>) {
    let (width, height) = (maze.cols().max(1) as f32, maze.rows().max(1) as f32);
    let info: HashMap<Node, (f32, (f32, f32))> = ground
        .iter()
        .map(|(node, shares, (x, y))| (*node, (shares[Ground::Road as usize], (x * width, y * height))))
        .collect();
    let walled: std::collections::HashSet<Node> = ground
        .iter()
        .filter(|(_, shares, _)| shares[Ground::Blocked as usize] >= 0.5)
        .map(|(node, ..)| *node)
        .collect();
    let distance = |a: Node, b: Node| {
        let ((ax, ay), (bx, by)) = (info[&a].1, info[&b].1);
        ((ax - bx).powi(2) + (ay - by).powi(2)).sqrt()
    };
    let shape = maze.unit_shape;
    let near =
        |node: Node| -> Vec<Node> { node.neighbours(&shape).into_iter().filter(|n| info.contains_key(n)).collect() };
    for (a, ..) in ground {
        if !road[a] {
            continue;
        }
        let beside = near(*a);
        let Some(nearest) = beside.iter().map(|&n| distance(*a, n)).min_by(f32::total_cmp) else {
            continue;
        };
        let mut joins: HashMap<Node, Vec<Node>> = HashMap::new();
        for &c in beside.iter().filter(|c| !road[c] && !walled.contains(c)) {
            for b in near(c) {
                if b != *a && road[&b] && !beside.contains(&b) && distance(*a, b) < 1.5 * nearest {
                    joins.entry(b).or_default().push(c);
                }
            }
        }
        for (b, between) in joins {
            // Already joined through another road cell?
            if near(b).iter().any(|n| road[n] && beside.contains(n)) {
                continue;
            }
            if let Some(&c) = between.iter().max_by(|x, y| info[x].0.total_cmp(&info[y].0)) {
                road.insert(c, true);
            }
        }
    }
}

/// A maze made from a map.
#[derive(Debug, Clone)]
pub(crate) struct MapMaze {
    /// A finished maze for Streets; a blank grid cut to the map's shape for the other kinds.
    pub(crate) maze: Maze,
    /// How many unconnected parts were left out.
    pub(crate) dropped: usize,
}

/// Makes a `rows` x `cols` grid of `shape` from `map`, as `settings.kind` says.
pub(crate) fn map_maze(
    shape: UnitShape,
    rows: usize,
    cols: usize,
    map: &GroundMap,
    settings: &MapSettings,
) -> Result<MapMaze, String> {
    let mut maze = blank_maze(shape, rows, cols, 1.0);
    let coverage = f32::from(settings.coverage) / 100.0;
    let ground = cell_ground(&maze, map);
    let is = |shares: &[f32; GROUNDS], kind: Ground| shares[kind as usize] > 0.0 && shares[kind as usize] >= coverage;
    // A cell mostly walled is never road.
    let walled = |shares: &[f32; GROUNDS]| shares[Ground::Blocked as usize] >= 0.5;
    let mut road: HashMap<Node, bool> = ground
        .iter()
        .map(|(node, shares, _)| (*node, is(shares, Ground::Road) && !walled(shares)))
        .collect();
    if settings.kind != MapKind::InLand {
        join_corners(&maze, &ground, &mut road);
    }
    let dropped = match settings.kind {
        MapKind::Streets => {
            for (node, shares, _) in &ground {
                if !road[node] {
                    continue;
                }
                maze[*node] = OPEN;
                let terrain = if settings.water && is(shares, Ground::Water) {
                    Terrain::Water
                } else if settings.parks && is(shares, Ground::Park) {
                    Terrain::Mud
                } else {
                    Terrain::Plain
                };
                maze.set_terrain(node.row, node.col, terrain);
            }
            let dropped = keep_largest(&mut maze, OPEN, BLOCK).ok_or("no streets found in the map picture")?;
            for (node, ..) in &ground {
                if maze[*node] != OPEN {
                    maze.set_terrain(node.row, node.col, Terrain::Plain);
                }
            }
            dropped
        }
        MapKind::InStreets | MapKind::InLand => {
            for (node, shares, _) in &ground {
                let keep = match settings.kind {
                    MapKind::InStreets => road[node],
                    _ => shares[Ground::Water as usize] + shares[Ground::Blocked as usize] < 0.5,
                };
                if !keep {
                    maze[*node] = VOID;
                }
            }
            let what = if settings.kind == MapKind::InStreets { "streets" } else { "land" };
            keep_largest(&mut maze, BLOCK, VOID).ok_or(format!("no {what} found in the map picture"))?
        }
    };
    Ok(MapMaze { maze, dropped })
}

/// Two open cells about as far apart as any: the cell farthest from one end of the maze, and the
/// cell farthest from that.
pub(crate) fn far_ends(maze: &Maze) -> Option<(Node, Node)> {
    let nodes = NodeFactory::new(maze.rows(), maze.cols());
    let first = (0..maze.rows() * maze.cols())
        .filter_map(|i| nodes.at(i / maze.cols(), i % maze.cols()))
        .find(|&node| maze[node] == OPEN)?;
    let start = farthest_from(maze, first)?;
    Some((start, farthest_from(maze, start)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GenerateOptions, GeneratorKind, generate_maze, start_cell};
    use crate::maze::heuristics::Heuristic;
    use crate::maze::node::WeightDirection;

    const BEIGE: Rgba<u8> = Rgba([240, 235, 225, 255]);
    const YELLOW: Rgba<u8> = Rgba([254, 240, 180, 255]);
    const LABEL: Rgba<u8> = Rgba([30, 30, 30, 255]);
    const LAKE: Rgba<u8> = Rgba([170, 218, 255, 255]);
    const PARK: Rgba<u8> = Rgba([197, 232, 197, 255]);

    /// A 200 x 200 town: pale yellow roads every 40 pixels, 8 wide, a black label across one road,
    /// a lake in one block with a bridge over it and a park in another with a path through it.
    fn town() -> RgbaImage {
        RgbaImage::from_fn(200, 200, |x, y| {
            let road = x % 40 < 8 || y % 40 < 8;
            let bridge = (60..68).contains(&x) && (40..88).contains(&y);
            let path = (140..148).contains(&x) && (120..168).contains(&y);
            if (90..110).contains(&x) && (41..47).contains(&y) {
                LABEL
            } else if road || bridge || path {
                YELLOW
            } else if (48..80).contains(&x) && (48..80).contains(&y) {
                LAKE
            } else if (128..160).contains(&x) && (128..160).contains(&y) {
                PARK
            } else {
                BEIGE
            }
        })
    }

    const BACKGROUND: Rgba<u8> = Rgba([243, 243, 243, 255]);
    const MAJOR: Rgba<u8> = Rgba([140, 165, 193, 255]);
    const MINOR: Rgba<u8> = Rgba([221, 221, 221, 255]);
    const CYAN: Rgba<u8> = Rgba([144, 218, 238, 255]);
    const ICON: Rgba<u8> = Rgba([220, 50, 50, 255]);

    /// A 240 x 240 town in the grey style: a near-white background, grey streets 4 wide every 40
    /// pixels, a blue-grey major road across at y 100..112 with an icon on it, a thin diagonal
    /// major road down to it, and a cyan lake.
    fn grey_town() -> RgbaImage {
        RgbaImage::from_fn(240, 240, |x, y| {
            let (xi, yi) = (x as i32, y as i32);
            if (150..180).contains(&x) && (91..121).contains(&y) {
                ICON
            } else if (100..112).contains(&y) || ((xi - yi).abs() < 3 && y < 100) {
                MAJOR
            } else if (150..230).contains(&x) && (140..230).contains(&y) {
                CYAN
            } else if x % 40 < 4 {
                MINOR
            } else {
                BACKGROUND
            }
        })
    }

    fn settings(kind: MapKind) -> MapSettings {
        MapSettings { kind, ..MapSettings::default() }
    }

    fn grey(detail: Detail) -> MapSettings {
        MapSettings {
            style: RoadStyle::Grey,
            detail,
            ..MapSettings::default()
        }
    }

    fn options(generator: GeneratorKind) -> GenerateOptions {
        GenerateOptions {
            generator,
            heuristic: Heuristic::Dijkstra,
            jumble_factor: 2,
            weight_direction: WeightDirection::Backward,
            max_extra_cycles: 0,
            braid: 0,
            sparse: 0,
            terrain: 0,
            mix: 50,
            seed: 7,
            routes: Default::default(),
        }
    }

    #[test]
    fn pixels_are_read_as_roads_water_parks_and_text() {
        let palette = MapSettings::default().palette();
        let read = |pixel| classify_pixel(pixel, &palette, true);
        assert_eq!(read(YELLOW), Ground::Road);
        assert_eq!(read(Rgba([253, 226, 147, 255])), Ground::Road);
        assert_eq!(read(LAKE), Ground::Water);
        assert_eq!(read(Rgba([170, 211, 223, 255])), Ground::Water);
        assert_eq!(read(CYAN), Ground::Water);
        assert_eq!(read(MAJOR), Ground::Other, "a blue-grey road is not water");
        assert_eq!(read(PARK), Ground::Park);
        assert_eq!(read(BEIGE), Ground::Other);
        assert_eq!(read(BACKGROUND), Ground::Other, "no near-white is road on a light map");
        assert_eq!(read(Rgba([255, 255, 255, 0])), Ground::Other);
        for text in [LABEL, ICON, Rgba([255, 255, 255, 255])] {
            assert_eq!(read(text), Ground::Unknown);
            assert_eq!(classify_pixel(text, &palette, false), Ground::Other, "a dark map has no text to fill");
        }
    }

    fn point(ground: PickGround, color: Rgba<u8>) -> MapPoint {
        let [r, g, b, _] = color.0;
        MapPoint {
            ground,
            at: None,
            color: [r, g, b],
        }
    }

    #[test]
    fn picked_points_tune_how_pixels_are_read() {
        // A wall pick blocks a road colour, winning over the style.
        let mut walled = MapSettings::default();
        walled.points.push(point(PickGround::Wall, YELLOW));
        assert_eq!(classify_pixel(YELLOW, &walled.palette(), true), Ground::Blocked);
        // A water pick on grey makes water; blue is still guessed.
        let mut wet = grey(Detail::Major);
        wet.points.push(point(PickGround::Water, MINOR));
        assert_eq!(classify_pixel(MINOR, &wet.palette(), true), Ground::Water);
        assert_eq!(classify_pixel(CYAN, &wet.palette(), true), Ground::Water);
        // A mud pick on beige makes it park ground; a road pick adds to the style.
        let mut tuned = MapSettings::default();
        tuned.points.push(point(PickGround::Mud, BEIGE));
        tuned.points.push(point(PickGround::Road, MAJOR));
        let palette = tuned.palette();
        assert_eq!(classify_pixel(BEIGE, &palette, true), Ground::Park);
        assert_eq!(classify_pixel(MAJOR, &palette, true), Ground::Road);
        assert_eq!(classify_pixel(YELLOW, &palette, true), Ground::Road, "the style's roads still count");
        // Under Picked, only picked roads count.
        tuned.style = RoadStyle::Picked;
        assert_eq!(classify_pixel(YELLOW, &tuned.palette(), true), Ground::Other);
    }

    #[test]
    fn walled_roads_stay_shut_through_every_step() {
        // The label's colour picked as a wall: the label across the road at x 90..110, y 41..47
        // stays shut through filling, closing, widening and joining, and leaves the land.
        let mut settings = MapSettings {
            widen: 2,
            ..settings(MapKind::Streets)
        };
        settings.points.push(point(PickGround::Wall, LABEL));
        let map = GroundMap::read(&town(), 50, 50, &settings).unwrap();
        assert!(map.cells.contains(&Ground::Blocked));
        // At 4 pixels a cell the label covers cells 23..27 of rows 10 and 11.
        let made = map_maze(UnitShape::Square, 50, 50, &map, &settings).unwrap();
        assert!((23..27).all(|c| made.maze.data[10][c] != OPEN || made.maze.data[11][c] != OPEN));
        let land = MapSettings {
            kind: MapKind::InLand,
            ..settings.clone()
        };
        let land = map_maze(UnitShape::Square, 50, 50, &map, &land).unwrap();
        assert!((23..27).any(|c| land.maze.data[10][c] == VOID || land.maze.data[11][c] == VOID));
    }

    #[test]
    fn a_label_across_a_road_is_bridged() {
        // At two picture pixels to one, the label covers rows 21 and 22 of the road's 20..24,
        // from x 45 to 55.
        let map = GroundMap::read(&town(), 25, 25, &MapSettings::default()).unwrap();
        assert!((45..55).all(|x| (20..24).all(|y| map.at(x, y) == Ground::Road)));
        assert!(map.cells.contains(&Ground::Water) && map.cells.contains(&Ground::Park));
    }

    #[test]
    fn a_grey_map_reads_its_roads_and_not_its_background() {
        let light = GroundMap::read(&grey_town(), 60, 60, &MapSettings::default()).unwrap();
        assert!(!light.cells.contains(&Ground::Road), "the light style finds no roads on a grey map");
        let major = GroundMap::read(&grey_town(), 60, 60, &grey(Detail::Major)).unwrap();
        // The icon on the major road is filled with road through it, and nothing stays unknown.
        assert!((150..180).all(|x| (102..110).all(|y| major.at(x, y) == Ground::Road)));
        assert!((150..180).all(|x| major.at(x, 93) == Ground::Other));
        assert!(!major.cells.contains(&Ground::Unknown));
        assert!(major.cells.contains(&Ground::Water));
        // Minor grey is within reach of the secondary colour, but nearer its own, so it is left out.
        let secondary = grey(Detail::Secondary).palette();
        assert_eq!(classify_pixel(MINOR, &secondary, true), Ground::Other);
        assert_eq!(classify_pixel(Rgba([208, 225, 233, 255]), &secondary, true), Ground::Road);
        assert_eq!(classify_pixel(MINOR, &grey(Detail::All).palette(), true), Ground::Road);
        let roads = |map: &GroundMap| map.cells.iter().filter(|&&g| g == Ground::Road).count();
        let all = GroundMap::read(&grey_town(), 60, 60, &grey(Detail::All)).unwrap();
        assert!(roads(&all) > roads(&major) + 500, "minor streets count only with All");
        let wide = GroundMap::read(
            &grey_town(),
            60,
            60,
            &MapSettings {
                widen: 2,
                ..grey(Detail::Major)
            },
        )
        .unwrap();
        assert!(roads(&wide) > roads(&major));
    }

    #[test]
    fn a_diagonal_street_stays_joined_on_squares() {
        let settings = grey(Detail::Major);
        let map = GroundMap::read(&grey_town(), 20, 20, &settings).unwrap();
        let made = map_maze(UnitShape::Square, 20, 20, &map, &settings).unwrap();
        assert_eq!(made.dropped, 0);
        assert_eq!(made.maze.data[1][1], OPEN, "the diagonal is kept");
    }

    #[test]
    fn cells_touching_at_a_corner_are_joined() {
        let maze = blank_maze(UnitShape::Square, 4, 4, 1.0);
        let ground: Vec<_> = (0..16)
            .map(|i| {
                let node = NodeFactory::new(4, 4).at(i / 4, i % 4).unwrap();
                let mut shares = [0.0; GROUNDS];
                shares[Ground::Road as usize] = if node.row == node.col { 1.0 } else { 0.0 };
                (node, shares, ((node.col as f32 + 0.5) / 4.0, (node.row as f32 + 0.5) / 4.0))
            })
            .collect();
        let mut road: HashMap<Node, bool> =
            ground.iter().map(|(n, s, _)| (*n, s[Ground::Road as usize] > 0.0)).collect();
        join_corners(&maze, &ground, &mut road);
        assert_eq!(road.values().filter(|&&r| r).count(), 4 + 3, "one cell opened at each of three corners");
    }

    #[test]
    fn specks_are_dropped() {
        let mut picture = RgbaImage::from_pixel(100, 100, BEIGE);
        picture.put_pixel(50, 50, YELLOW);
        let map = GroundMap::read(&picture, 25, 25, &MapSettings::default()).unwrap();
        assert!(!map.cells.contains(&Ground::Road));
    }

    #[test]
    fn streets_open_only_roads_with_terrain_over_water_and_parks() {
        let made = map_maze(UnitShape::Square, 25, 25, &read(25), &settings(MapKind::Streets)).unwrap();
        let maze = &made.maze;
        assert_eq!(crate::engine::mask::regions_of(maze, OPEN).len(), 1);
        let terrain = |t| {
            (0..25)
                .flat_map(|r| (0..25).map(move |c| (r, c)))
                .filter(|&(r, c)| maze.terrain(r, c) == t)
                .count()
        };
        // The bridge crosses water and the path a park.
        assert!(terrain(Terrain::Water) > 0 && terrain(Terrain::Mud) > 0);
        // The lake's middle, off the bridge, stays closed.
        assert_eq!(maze.data[6][6], BLOCK);
        let (start, goal) = far_ends(maze).unwrap();
        assert!(start != goal && maze[start] == OPEN && maze[goal] == OPEN);

        let dry = MapSettings {
            water: false,
            parks: false,
            ..settings(MapKind::Streets)
        };
        let made = map_maze(UnitShape::Square, 25, 25, &read(25), &dry).unwrap();
        assert!((0..25).all(|r| (0..25).all(|c| made.maze.terrain(r, c) == Terrain::Plain)));
    }

    fn read(cells: usize) -> GroundMap {
        GroundMap::read(&town(), cells, cells, &MapSettings::default()).unwrap()
    }

    #[test]
    fn a_maze_in_the_streets_is_perfect_and_stays_on_them() {
        let made = map_maze(UnitShape::Square, 50, 50, &read(50), &settings(MapKind::InStreets)).unwrap();
        let blank = made.maze.clone();
        let mut maze = made.maze;
        let source = start_cell(&maze).unwrap();
        generate_maze(&mut maze, &[source], None, &options(GeneratorKind::Dfs));
        let open: Vec<Node> = (0..50 * 50)
            .filter_map(|i| NodeFactory::new(50, 50).at(i / 50, i % 50))
            .filter(|&n| maze[n] == OPEN)
            .collect();
        assert!(open.len() > 50, "{} open cells", open.len());
        for &node in &open {
            assert_ne!(blank[node], VOID);
        }
        // A tree: one fewer passage than cells, all connected.
        let edges: usize = open
            .iter()
            .map(|n| n.neighbours_open_iter(&maze, &maze.unit_shape).count())
            .sum();
        assert_eq!(edges / 2, open.len() - 1);
        assert_eq!(crate::engine::mask::regions_of(&maze, OPEN).len(), 1);
    }

    #[test]
    fn a_maze_in_the_land_leaves_out_the_lake() {
        let made = map_maze(UnitShape::Square, 50, 50, &read(50), &settings(MapKind::InLand)).unwrap();
        // The lake spans pixels 48..80, cells 12..20; the bridge is at 15..17.
        assert_eq!(made.maze.data[13][13], VOID);
        assert_eq!(made.maze.data[30][30], BLOCK);
    }

    #[test]
    fn every_shape_takes_every_kind() {
        let map = read(30);
        for shape in UnitShape::ALL {
            for kind in [MapKind::Streets, MapKind::InStreets, MapKind::InLand] {
                let made = map_maze(shape, 30, 30, &map, &settings(kind));
                assert!(made.is_ok(), "{shape} {kind:?}: {made:?}");
            }
        }
    }

    #[test]
    fn unusable_pictures_are_reported() {
        let empty = MapSettings::default();
        assert!(GroundMap::read(&RgbaImage::new(0, 0), 5, 5, &empty).is_err());
        let picked = MapSettings {
            style: RoadStyle::Picked,
            ..empty.clone()
        };
        assert!(GroundMap::read(&town(), 5, 5, &picked).is_err());
        let blank = GroundMap::read(&RgbaImage::from_pixel(40, 40, BEIGE), 10, 10, &empty).unwrap();
        assert!(map_maze(UnitShape::Square, 10, 10, &blank, &settings(MapKind::Streets)).is_err());
        assert!(map_maze(UnitShape::Square, 10, 10, &blank, &settings(MapKind::InStreets)).is_err());
    }
}
