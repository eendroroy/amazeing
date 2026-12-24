//! Frames of the canvas drawn without a window, for tests to measure what the eye can find in them.

use super::*;
use egui::epaint::{ClippedShape, Primitive};

/// A picture in whole pixels, row by row.
pub(in crate::gui) struct Frame {
    pub(in crate::gui) width: usize,
    pub(in crate::gui) height: usize,
    pub(in crate::gui) pixels: Vec<Color32>,
}

impl Frame {
    fn new(width: usize, height: usize, fill: Color32) -> Self {
        Self {
            width,
            height,
            pixels: vec![fill; width * height],
        }
    }

    /// `frames`, all of a size, in rows of `across` with a gap between them.
    pub(in crate::gui) fn sheet(frames: &[Self], across: usize) -> Self {
        const GAP: usize = 4;
        let (width, height) = (frames[0].width, frames[0].height);
        let down = frames.len().div_ceil(across);
        let mut all = Self::new(across * (width + GAP) - GAP, down * (height + GAP) - GAP, Color32::GRAY);
        for (index, frame) in frames.iter().enumerate() {
            let (left, top) = (index % across * (width + GAP), index / across * (height + GAP));
            for (row, line) in frame.pixels.chunks_exact(width).enumerate() {
                let start = (top + row) * all.width + left;
                all.pixels[start..start + width].copy_from_slice(line);
            }
        }
        all
    }

    pub(in crate::gui) fn save(&self, path: &std::path::Path) {
        let bytes = self.pixels.iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
        let picture = image::RgbImage::from_raw(self.width as u32, self.height as u32, bytes).expect("a whole picture");
        picture.save(path).expect("the picture is saved");
    }
}

/// The letters and round pieces that shapes are cut from.
struct Atlas {
    size: [usize; 2],
    pixels: Vec<Color32>,
}

impl Atlas {
    /// The texture as `output` sets it, on top of what was there.
    fn take(&mut self, output: &mut egui::FullOutput) {
        for delta in output.textures_delta.set.values().flatten() {
            let egui::ImageData::Color(image) = &delta.image;
            let [width, height] = image.resolution();
            let at = delta.pos.unwrap_or_else(|| {
                (self.size, self.pixels) = ([width, height], vec![Color32::TRANSPARENT; width * height]);
                [0, 0]
            });
            for (row, line) in image.pixels().chunks_exact(width).enumerate() {
                let start = (at[1] + row) * self.size[0] + at[0];
                self.pixels[start..start + width].copy_from_slice(line);
            }
        }
        output.textures_delta.clear();
    }

    /// The colour at `uv`, blended between its four nearest pixels, from 0 to 1.
    fn sample(&self, uv: Pos2) -> [f32; 4] {
        let [width, height] = self.size;
        let (x, y) = (uv.x * width as f32 - 0.5, uv.y * height as f32 - 0.5);
        let at = |x: f32, y: f32| {
            let (x, y) = (x.clamp(0.0, width as f32 - 1.0) as usize, y.clamp(0.0, height as f32 - 1.0) as usize);
            self.pixels[y * width + x].to_array()
        };
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let (x, y) = (x.floor(), y.floor());
        let corners = [at(x, y), at(x + 1.0, y), at(x, y + 1.0), at(x + 1.0, y + 1.0)];
        let shares = [(1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy];
        std::array::from_fn(|i| corners.iter().zip(shares).map(|(c, s)| f32::from(c[i]) * s).sum::<f32>() / 255.0)
    }
}

/// Draws shapes as the screen does: a pixel takes the colour at its middle, laid over what is there.
pub(in crate::gui) struct Easel {
    ctx: egui::Context,
    atlas: Atlas,
    /// Pixels to a point.
    pub(in crate::gui) density: f32,
}

impl Easel {
    pub(in crate::gui) fn new(density: f32) -> Self {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(density);
        Self {
            ctx,
            atlas: Atlas { size: [0, 0], pixels: vec![] },
            density,
        }
    }

    /// Runs `show` in a window of `size` points at `time`, and returns what it draws.
    pub(in crate::gui) fn run(
        &mut self,
        size: Vec2,
        time: f64,
        mut show: impl FnMut(&mut egui::Ui),
    ) -> Vec<ClippedShape> {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(time),
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| {
            egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| show(ui));
        });
        self.atlas.take(&mut output);
        output.shapes
    }

    /// Lays `shapes` over `frame`.
    pub(in crate::gui) fn lay(&self, frame: &mut Frame, shapes: Vec<ClippedShape>) {
        for part in self.ctx.tessellate(shapes, self.density) {
            let Primitive::Mesh(mesh) = &part.primitive else { continue };
            for corners in mesh.indices.as_chunks::<3>().0 {
                let corners = [0, 1, 2].map(|i| &mesh.vertices[corners[i] as usize]);
                self.fill(frame, part.clip_rect, corners);
            }
        }
    }

    fn fill(&self, frame: &mut Frame, clip: Rect, corners: [&epaint::Vertex; 3]) {
        let at = corners.map(|corner| corner.pos * self.density);
        let cross = |a: Pos2, b: Pos2, p: Pos2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        let whole = cross(at[0], at[1], at[2]);
        if whole == 0.0 || !whole.is_finite() {
            return;
        }
        let clip = (clip * self.density)
            .intersect(Rect::from_min_size(Pos2::ZERO, vec2(frame.width as f32, frame.height as f32)));
        let bounds = Rect::from_points(&at).intersect(clip);
        if !bounds.is_positive() {
            return;
        }
        let plain = corners.iter().all(|corner| corner.uv == epaint::WHITE_UV);
        // A side shared by two triangles belongs to one of them.
        let owns = |a: Pos2, b: Pos2| {
            let (dx, dy) = ((b.x - a.x) * whole.signum(), (b.y - a.y) * whole.signum());
            dy < 0.0 || (dy == 0.0 && dx > 0.0)
        };
        let own = [owns(at[1], at[2]), owns(at[2], at[0]), owns(at[0], at[1])];
        for y in bounds.min.y.floor() as usize..bounds.max.y.ceil() as usize {
            for x in bounds.min.x.floor() as usize..bounds.max.x.ceil() as usize {
                let p = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                if !clip.contains(p) {
                    continue;
                }
                let shares =
                    [cross(at[1], at[2], p), cross(at[2], at[0], p), cross(at[0], at[1], p)].map(|s| s / whole);
                if (0..3).any(|i| shares[i] < 0.0 || (shares[i] == 0.0 && !own[i])) {
                    continue;
                }
                let mut colour: [f32; 4] = std::array::from_fn(|i| {
                    corners
                        .iter()
                        .zip(shares)
                        .map(|(c, s)| f32::from(c.color.to_array()[i]) * s)
                        .sum::<f32>()
                });
                if !plain {
                    let uv = corners
                        .iter()
                        .zip(shares)
                        .fold(Vec2::ZERO, |sum, (c, s)| sum + c.uv.to_vec2() * s);
                    let texel = self.atlas.sample(uv.to_pos2());
                    colour = std::array::from_fn(|i| colour[i] * texel[i]);
                }
                let under = &mut frame.pixels[y * frame.width + x];
                let kept = 1.0 - colour[3] / 255.0;
                let [r, g, b, a] = std::array::from_fn(|i| {
                    (colour[i] + f32::from(under.to_array()[i]) * kept).round().clamp(0.0, 255.0) as u8
                });
                *under = Color32::from_rgba_premultiplied(r, g, b, a);
            }
        }
    }
}

impl Canvas {
    /// Puts `node` in the middle of a window of `size` points, its cell `cell` points wide.
    pub(in crate::gui) fn look_at(&mut self, node: Node, cell: f32, size: Vec2) {
        let scale = cell / self.cell_size;
        let (x, y) = self.centres[node.row * self.maze.cols() + node.col];
        self.view = Viewport {
            scale,
            offset: size / 2.0 - vec2(x, y) * scale,
        };
        self.follow_fit = false;
    }
}

/// A moment drawn.
pub(in crate::gui) struct Still {
    pub(in crate::gui) frame: Frame,
    /// The same without the walker and its food.
    ground: Frame,
    /// The part each pixel shows, none for the ground.
    owners: Vec<Option<Part>>,
    /// The body's last piece, and how far around it counts as its tip, in pixels.
    tip: Option<(Pos2, f32)>,
    /// The colour of the head or the coat, which the eyes lie on.
    face: u32,
}

/// The parts found by their outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(in crate::gui) enum Seen {
    Food,
    Body,
    /// The last cell of the body.
    Tip,
    Head,
    Coat,
    /// The mouse's.
    Tail,
}

impl Seen {
    pub(in crate::gui) const ALL: [Self; 6] = [Self::Food, Self::Body, Self::Tip, Self::Head, Self::Coat, Self::Tail];
}

/// How well the outline of a part stands out.
#[derive(Debug, Clone, Copy)]
pub(in crate::gui) struct Outline {
    pub(in crate::gui) part: Seen,
    /// Pixels along it.
    pub(in crate::gui) length: usize,
    /// The share of it that stands out from the ground beside it.
    pub(in crate::gui) clear: f32,
    /// The longest stretch that does not, as a share.
    pub(in crate::gui) gap: f32,
    /// The contrast that nine in ten of its pixels reach.
    pub(in crate::gui) contrast: f64,
}

/// The least contrast that stands out.
pub(in crate::gui) const CLEAR: f64 = 3.0;

/// Steps to the eight pixels around one.
const AROUND: [(isize, isize); 8] = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];

impl Still {
    fn step(&self, at: usize, (dx, dy): (isize, isize)) -> Option<usize> {
        let (width, height) = (self.frame.width as isize, self.frame.height as isize);
        let (x, y) = (at as isize % width + dx, at as isize / width + dy);
        ((0..width).contains(&x) && (0..height).contains(&y)).then_some((y * width + x) as usize)
    }

    fn seen(&self, at: usize) -> Option<Seen> {
        Some(match self.owners[at]? {
            Part::Food => Seen::Food,
            Part::Body => {
                let p = Pos2::new((at % self.frame.width) as f32 + 0.5, (at / self.frame.width) as f32 + 0.5);
                match self.tip {
                    Some((tip, reach)) if tip.distance(p) <= reach => Seen::Tip,
                    _ => Seen::Body,
                }
            }
            Part::Head => Seen::Head,
            Part::Coat | Part::Accent => Seen::Coat,
            Part::Tail => Seen::Tail,
            Part::Eyes | Part::Stranded => return None,
        })
    }

    /// The outline of each part in sight, looking up to `depth` pixels into it for a colour that stands out from the
    /// ground just outside.
    pub(in crate::gui) fn outlines(&self, depth: usize) -> Vec<Outline> {
        let hex = crate::gui::look::packed;
        let mut edges: Vec<(usize, Seen, f64)> = vec![];
        for at in 0..self.owners.len() {
            let Some(part) = self.seen(at) else { continue };
            // Which way the ground lies, from the pixels two around.
            let mut way = Vec2::ZERO;
            for (dx, dy) in AROUND {
                if self.step(at, (dx, dy)).is_some_and(|near| self.owners[near].is_none()) {
                    way += vec2(dx as f32, dy as f32);
                }
            }
            let beside = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .iter()
                .any(|&step| self.step(at, step).is_some_and(|near| self.owners[near].is_none()));
            if !beside {
                continue;
            }
            // A line one pixel wide has ground all around: any side will do.
            let way = if way.length() < 0.5 { vec2(0.0, 1.0) } else { way.normalized() };
            let along = |far: f32| self.step(at, ((way.x * far).round() as isize, (way.y * far).round() as isize));
            let ground = [1.5, 1.0]
                .into_iter()
                .filter_map(&along)
                .find(|&near| self.owners[near].is_none())
                .unwrap_or(at);
            let ground = hex(self.ground.pixels[ground]);
            let best = (0..=depth)
                .map_while(|far| along(-(far as f32)).filter(|&near| self.owners[near].is_some()))
                .map(|near| cli::contrast(hex(self.frame.pixels[near]), ground))
                .fold(1.0, f64::max);
            edges.push((at, part, best));
        }
        Seen::ALL
            .into_iter()
            .filter_map(|part| {
                let own: Vec<(usize, f64)> = edges
                    .iter()
                    .filter(|edge| edge.1 == part)
                    .map(|&(at, _, best)| (at, best))
                    .collect();
                self.outline(part, &own)
            })
            .collect()
    }

    fn outline(&self, part: Seen, edge: &[(usize, f64)]) -> Option<Outline> {
        let length = edge.len();
        if length == 0 {
            return None;
        }
        let mut missing: std::collections::HashSet<usize> =
            edge.iter().filter(|(_, best)| *best < CLEAR).map(|&(at, _)| at).collect();
        let clear = 1.0 - missing.len() as f32 / length as f32;
        let mut longest = 0;
        while let Some(&start) = missing.iter().next() {
            missing.remove(&start);
            let (mut open, mut size) = (vec![start], 0);
            while let Some(at) = open.pop() {
                size += 1;
                open.extend(
                    AROUND
                        .iter()
                        .filter_map(|&step| self.step(at, step))
                        .filter(|near| missing.remove(near)),
                );
            }
            longest = longest.max(size);
        }
        let mut contrasts: Vec<f64> = edge.iter().map(|&(_, best)| best).collect();
        contrasts.sort_by(f64::total_cmp);
        Some(Outline {
            part,
            length,
            clear,
            gap: longest as f32 / length as f32,
            contrast: contrasts[length / 10],
        })
    }

    /// Pixels that show the eyes, and the contrast of the most different of them against the face.
    pub(in crate::gui) fn eyes(&self) -> (usize, f64) {
        let hex = crate::gui::look::packed;
        let owned = |wanted: Part| {
            self.owners
                .iter()
                .enumerate()
                .filter(move |(_, part)| **part == Some(wanted))
                .map(|(at, _)| at)
        };
        let contrasts = owned(Part::Eyes).map(|at| cli::contrast(hex(self.frame.pixels[at]), self.face));
        contrasts.fold((0, 1.0), |(count, most), contrast| (count + 1, most.max(contrast)))
    }
}

impl Canvas {
    /// What `view` shows at `time` in a window of `size` points.
    pub(in crate::gui) fn still(&mut self, easel: &mut Easel, size: Vec2, time: f64, view: &View) -> Still {
        let frame = self.picture(easel, size, time, view);
        let area = Rect::from_min_size(Pos2::ZERO, size);
        let glide = self.glide.take();
        let scene = self.scene(area);
        let parts = glide.as_ref().map(|glide| scene.glide_parts(glide)).unwrap_or_default();
        let last = glide
            .as_ref()
            .filter(|glide| glide.look.is_none())
            .and_then(|glide| scene.glide_tip(glide));
        let reach = self.cell_size * self.view.scale * easel.density * 0.6;
        let tip = last.map(|at| ((at.to_vec2() * easel.density).to_pos2(), reach));
        let mut owners = vec![None; frame.pixels.len()];
        for run in parts.chunk_by(|a, b| a.0 == b.0) {
            let mut layer = Frame::new(frame.width, frame.height, Color32::TRANSPARENT);
            let shapes = run
                .iter()
                .map(|(_, shape)| ClippedShape {
                    clip_rect: area,
                    shape: shape.clone(),
                    transform_after_tessellation: Default::default(),
                })
                .collect();
            easel.lay(&mut layer, shapes);
            for (owner, pixel) in owners.iter_mut().zip(&layer.pixels) {
                if pixel.a() >= 128 {
                    *owner = Some(run[0].0);
                }
            }
        }
        // The ground alone: an empty glide draws nothing, and food is taken off its cells.
        self.glide = Some(Glide {
            body: vec![],
            before: vec![],
            along: 1.0,
            look: None,
        });
        let marks = self.marks.clone();
        for mark in &mut self.marks {
            if matches!(mark, Some(Mark::Food(_))) {
                *mark = None;
            }
        }
        self.repaint_all();
        let ground = self.picture(easel, size, time, view);
        (self.glide, self.marks) = (glide, marks);
        self.repaint_all();
        let face = match &self.glide {
            Some(Glide { look: Some(_), .. }) => self.scheme.color_mouse_coat,
            _ => self.scheme.color_snake_head,
        };
        Still {
            frame,
            ground,
            owners,
            tip,
            face,
        }
    }

    /// Whether a frame of `view` fitted to `side` points, drawn from the cells known to change, is the one drawn from
    /// every cell, and the frontier kept up to date the one worked out from the start.
    pub(in crate::gui) fn draws_all_that_changes(&mut self, side: f32, view: &View) -> bool {
        let Some(light) = view.light else { return true };
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::splat(side));
        self.view = Viewport::fit(self.size, area.size());
        self.set_thin(view.thin_walls);
        self.refresh_effects(&view.effects);
        let same = self.with_cache(area, |scene, cache| {
            let lit = scene.lit(&view.effects, light, cache.world());
            scene.lit_mesh(cache, &lit) == scene.lit_mesh_of_all(cache, &lit)
        });
        let frontier = !view.effects.along().frontier || self.run.frontier_holds(&self.maze, &self.marks);
        same && frontier
    }

    /// Draws a frame of `view` fitted to `side` points, and says how many seconds it took and what it did.
    pub(in crate::gui) fn effect_cost(&mut self, side: f32, view: &View) -> (f64, [usize; 4]) {
        let area = Rect::from_min_size(Pos2::ZERO, Vec2::splat(side));
        self.view = Viewport::fit(self.size, area.size());
        self.set_thin(view.thin_walls);
        crate::gui::work::taken();
        let started = std::time::Instant::now();
        if view.light.is_some() {
            self.refresh_effects(&view.effects);
        }
        let drawn = self.with_cache(area, |scene, cache| {
            let lit = view.light.map(|light| scene.lit(&view.effects, light, cache.world()));
            let mesh = match &lit {
                Some(lit) => scene.lit_mesh(cache, lit),
                None => scene.mesh(cache),
            };
            let walls = scene.walls(cache, view.wall_width, lit.as_ref());
            (mesh, walls)
        });
        std::hint::black_box(drawn);
        (started.elapsed().as_secs_f64(), crate::gui::work::taken())
    }

    pub(in crate::gui) fn picture(&mut self, easel: &mut Easel, size: Vec2, time: f64, view: &View) -> Frame {
        let pixels = (size * easel.density).round();
        let mut frame = Frame::new(pixels.x as usize, pixels.y as usize, Color32::BLACK);
        // The first pass of a new window only measures it.
        for _ in 0..2 {
            let shapes = easel.run(size, time, |ui| drop(self.show(ui, view)));
            frame.pixels.fill(Color32::BLACK);
            easel.lay(&mut frame, shapes);
        }
        frame
    }
}
