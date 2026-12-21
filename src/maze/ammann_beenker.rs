//! A finite, deterministic Ammann–Beenker patch of squares and 45° rhombi.

use crate::maze::layout_cache::LayoutCache;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::OnceLock;
use substitution_tiling_transducers::{
    builtin::ammann_beenker_whole,
    common::TileIndex,
    cosmetics::TrivialCosmetics,
    generators::{Bounds, PushGenerator, Rectangle},
    geometric::{OutputDriver, TilePlacement},
};

pub type Corner = (f64, f64);
/// An edge between two corners, as rounded keys, smaller first.
type Edge = ((i64, i64), (i64, i64));

/// A column is narrower than one tile edge, leaving room for void slots between cells.
pub const COLUMN: f64 = 0.6;
const ADDRESS: &str = include_str!("ammann-beenker.address");
/// Smallest patch the generator is asked for: its first tile must fit, or it places none.
const MIN_PATCH: f64 = 4.0;

struct PatchBounds(Rectangle);

impl Bounds for PatchBounds {
    fn initial_placement(&self, output: &OutputDriver, tile: TileIndex) -> TilePlacement {
        output.place_default(tile)
    }

    fn keep(&self, output: &OutputDriver, placement: &TilePlacement) -> bool {
        let Some(vertices) = output
            .tile_vertices(placement)
            .map(|point| point.to_float())
            .collect::<Option<Vec<_>>>()
        else {
            return false;
        };
        vertices
            .iter()
            .all(|[x, y]| *x >= self.0.xmin && *x <= self.0.xmax && *y >= self.0.ymin && *y <= self.0.ymax)
    }
}

pub struct AmmannBeenker {
    corners: Vec<Option<Vec<Corner>>>,
    neighbours: Vec<Vec<usize>>,
}

fn system() -> &'static substitution_tiling_transducers::builtin::BuiltinSystem {
    static SYSTEM: OnceLock<substitution_tiling_transducers::builtin::BuiltinSystem> = OnceLock::new();
    SYSTEM.get_or_init(ammann_beenker_whole)
}

fn point_key((x, y): Corner) -> (i64, i64) {
    ((x * 1e8).round() as i64, (y * 1e8).round() as i64)
}

impl AmmannBeenker {
    fn new(rows: usize, cols: usize) -> Self {
        let (width, height) = (cols as f64 * COLUMN, rows as f64);
        let (patch_width, patch_height) = (width.max(MIN_PATCH), height.max(MIN_PATCH));
        let bounds = PatchBounds(Rectangle {
            xmin: -patch_width / 2.0,
            xmax: patch_width / 2.0,
            ymin: -patch_height / 2.0,
            ymax: patch_height / 2.0,
        });
        let system = system();
        let output = system.output_driver();
        let mut generator = PushGenerator::new(&system.tr, &output, &bounds, &TrivialCosmetics);
        let symbols: Vec<_> = ADDRESS
            .lines()
            .filter_map(|name| system.tmap.get(name.trim()).copied())
            .collect();
        assert!(!symbols.is_empty(), "Ammann–Beenker seed address is empty");
        let mut i = 0;
        while !generator.is_finished() {
            generator.push_symbol(symbols[i % symbols.len()]);
            i += 1;
        }

        let raw: Vec<Vec<Corner>> = generator
            .tiles()
            .filter_map(|(placement, _)| {
                let vertices: Option<Vec<_>> = output
                    .tile_vertices(&placement)
                    .map(|point| point.to_float().map(|[x, y]| (x + width / 2.0, y + height / 2.0)))
                    .collect();
                // A small grid takes the tiles of a larger patch that lie inside it.
                vertices.filter(|v| {
                    v.len() == 4
                        && v.iter()
                            .all(|&(x, y)| (0.0..=width).contains(&x) && (0.0..=height).contains(&y))
                })
            })
            .collect();

        let mut bands: Vec<Vec<usize>> = vec![Vec::new(); rows];
        for (i, vertices) in raw.iter().enumerate() {
            let y = vertices.iter().map(|p| p.1).sum::<f64>() / vertices.len() as f64;
            let band = y.floor().clamp(0.0, (rows - 1) as f64) as usize;
            bands[band].push(i);
        }
        let mut places = vec![None; rows * cols];
        for (row, band) in bands.iter_mut().enumerate() {
            band.sort_by(|&a, &b| {
                let x = |i: usize| raw[i].iter().map(|p| p.0).sum::<f64>() / 4.0;
                x(a).total_cmp(&x(b))
            });
            band.truncate(cols);
            let from = (cols - band.len()) / 2;
            for (offset, &tile) in band.iter().enumerate() {
                places[row * cols + from + offset] = Some(tile);
            }
        }

        // Ordered, so neighbours come in the same order on every run and seeds keep their mazes.
        let mut edges: BTreeMap<Edge, Vec<usize>> = BTreeMap::new();
        for (slot, tile) in places.iter().enumerate() {
            let Some(tile) = tile else { continue };
            let vertices = &raw[*tile];
            for i in 0..vertices.len() {
                let a = point_key(vertices[i]);
                let b = point_key(vertices[(i + 1) % vertices.len()]);
                edges.entry(if a < b { (a, b) } else { (b, a) }).or_default().push(slot);
            }
        }
        let mut neighbours = vec![Vec::new(); places.len()];
        for slots in edges.values().filter(|slots| slots.len() == 2) {
            neighbours[slots[0]].push(slots[1]);
            neighbours[slots[1]].push(slots[0]);
        }
        let corners = places.iter().map(|tile| tile.map(|i| raw[i].clone())).collect();
        Self { corners, neighbours }
    }

    pub fn of(rows: usize, cols: usize) -> Rc<Self> {
        thread_local! {
            static LAYOUTS: RefCell<LayoutCache<(usize, usize), AmmannBeenker>> = const { RefCell::new(LayoutCache::new()) };
        }
        LAYOUTS.with_borrow_mut(|kept| kept.get_or_make((rows, cols), || Self::new(rows, cols)))
    }

    pub fn corners(&self, place: usize) -> Option<&[Corner]> {
        self.corners[place].as_deref()
    }

    pub fn neighbours(&self, place: usize) -> &[usize] {
        &self.neighbours[place]
    }
}
