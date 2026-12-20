//! Building the meshes: cells, effects along a run, and walls.

use super::*;

/// A run of mesh indices or vertices: where it starts and how many.
type Span = (u32, u32);

impl Canvas {
    /// Whether a cell is one of a circular maze's ring cells, which are not convex.
    pub(super) fn is_ring_cell(&self, index: usize) -> bool {
        self.maze.unit_shape == UnitShape::Circular && index >= self.maze.cols()
    }

    pub(super) fn cell_under(&self, area: Rect, pointer: Pos2) -> Option<(usize, usize)> {
        self.cell_at(self.view.to_world(pointer - area.min))
    }

    /// Cells crossed since the last frame while the primary button is held.
    pub(super) fn paint_stroke(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        area: Rect,
        painting: bool,
    ) -> (Vec<(usize, usize)>, bool) {
        let down = painting && response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
        let Some(now) = response.interact_pointer_pos().filter(|_| down) else {
            // A press and release within one frame arrives only as a click.
            if painting && response.clicked() && self.stroke.is_none() {
                let cell = response.interact_pointer_pos().and_then(|p| self.cell_under(area, p));
                return (cell.into_iter().collect(), true);
            }
            return (vec![], self.stroke.take().is_some());
        };
        let from = self.stroke.replace(now).unwrap_or(now);
        let samples = (from.distance(now) / STROKE_SPACING).ceil().max(1.0) as usize;
        let mut cells: Vec<_> = (1..=samples)
            .filter_map(|i| self.cell_under(area, from.lerp(now, i as f32 / samples as f32)))
            .collect();
        cells.dedup();
        (cells, false)
    }

    /// Where a point of the maze is on screen.
    /// Marks each passage across a joined edge with a bar on both sides, a colour per passage,
    /// so the two openings that lead into each other can be matched.
    pub(super) fn draw_seam_stubs(&self, painter: &egui::Painter, origin: Pos2) {
        for stub in crate::geometry::centres::seam_stubs(&self.maze, &self.polygons) {
            let rgb = crate::geometry::centres::pair_color(stub.pair);
            let paint = Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
            let (from, to) = (self.to_screen(origin, stub.from), self.to_screen(origin, stub.to));
            let width = ((to - from).length() * 0.45).clamp(1.5, 8.0);
            painter.line_segment([from, to], egui::Stroke::new(width, paint));
            painter.circle_filled(to, width * 0.8, paint);
        }
    }

    /// A triangle at both ends of each stair, a colour per stair, pointing toward the floor it
    /// leads to, so the two ends can be matched.
    pub(super) fn draw_stairs(&self, painter: &egui::Painter, origin: Pos2) {
        for mark in crate::geometry::centres::stair_marks(&self.maze, &self.polygons) {
            let rgb = crate::geometry::centres::pair_color(mark.pair);
            let paint = Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8);
            let points = mark.points.iter().map(|&point| self.to_screen(origin, point)).collect();
            painter.add(egui::Shape::convex_polygon(points, paint, egui::Stroke::NONE));
        }
    }

    /// Lines across the sides of each bridge that face the tunnel under it, when walls are blocks.
    pub(super) fn draw_bridges(&self, painter: &egui::Painter, origin: Pos2) {
        if self.thin.is_some() {
            return;
        }
        let sides =
            crate::geometry::centres::bridge_sides(&self.maze, &self.polygons, crate::geometry::centres::BRIDGE_INSET);
        let Some(&(a, b)) = sides.first() else { return };
        let cell = (b.0 - a.0).hypot(b.1 - a.1) * self.view.scale;
        let stroke =
            egui::Stroke::new((cell * crate::geometry::centres::BRIDGE_WIDTH).max(1.0), color(self.scheme.color_block));
        for (from, to) in sides {
            painter.line_segment([self.to_screen(origin, from), self.to_screen(origin, to)], stroke);
        }
    }

    pub(super) fn to_screen(&self, origin: Pos2, (x, y): Point) -> Pos2 {
        origin + self.view.offset + vec2(x, y) * self.view.scale
    }

    /// A triangle fan per cell; void cells are left to the background.
    pub(super) fn build_mesh(&self, place: impl Fn(Point) -> Pos2) -> Painted {
        let mut mesh = Mesh::default();
        let mut cells = vec![(0, 0); self.polygons.len()];
        let mut triangles = vec![(0, 0); self.polygons.len()];
        let bounds: Vec<Rect> = self
            .polygons
            .iter()
            .map(|polygon| Rect::from_points(&polygon.iter().map(|&(x, y)| Pos2::new(x, y)).collect::<Vec<_>>()))
            .collect();
        let mut extent = Rect::NOTHING;
        let mut corners = vec![];
        for (index, (cell, polygon)) in self.maze.data.iter().flatten().zip(&self.shapes).enumerate() {
            if !matches!(*cell, OPEN | BLOCK) {
                continue;
            }
            let fill = self.surface_fill(index);
            corners.clone_from(self.thin.as_ref().map_or(polygon, |thin| &thin.outlines[index]));
            let base = mesh.vertices.len() as u32;
            mesh.vertices.extend(corners.iter().map(|&point| epaint::Vertex {
                pos: place(point),
                uv: epaint::WHITE_UV,
                color: fill,
            }));
            let count = corners.len() as u32;
            cells[index] = (base, count);
            let first = mesh.indices.len() as u32;
            triangulate(self.is_ring_cell(index), base, &corners, &mut mesh.indices);
            triangles[index] = (first, mesh.indices.len() as u32 - first);
            extent = extent.union(bounds[index]);
        }
        let rows = bounds
            .chunks(self.maze.cols().max(1))
            .map(|row| row.iter().fold(Rect::NOTHING, |all, &cell| all.union(cell)))
            .collect();
        Painted {
            mesh,
            cells,
            triangles,
            bounds,
            rows,
            extent,
        }
    }

    /// The light for this frame on a canvas of `area` points, with sizes from its shorter side.
    pub(super) fn lit<'a>(&self, effects: &'a EffectOptions, light: Light, area: Vec2) -> Lit<'a> {
        let index = light.cell.row * self.maze.cols() + light.cell.col;
        let sizes = Sizes::new(area.min_elem(), self.cell_size * self.view.scale, effects.strength);
        let mut lit = Lit {
            effects,
            light,
            sizes,
            focus: self.centres.get(index).copied().unwrap_or_default(),
            scale: self.view.scale,
            bends: true,
            pulses: vec![],
        };
        if effects.effects.ripple {
            lit.pulses = self
                .pulses
                .iter()
                .map(|&(at, born)| Pulse { at, age: light.motion - born })
                .filter(|pulse| (0.0..PULSE_SECONDS).contains(&pulse.age))
                .collect();
        }
        lit.bends = self.in_reach(&lit).count() <= MOST_BENT_CELLS;
        lit
    }

    /// The drawn cells an effect around the lit cell, or a ripple, reaches.
    pub(super) fn in_reach<'a>(&'a self, lit: &'a Lit) -> impl Iterator<Item = usize> + 'a {
        let cells = self.world.as_ref().map(|world| world.cells.as_slice());
        self.centres.iter().enumerate().filter_map(move |(index, &centre)| {
            let drawn = cells.is_none_or(|cells| cells.get(index).is_some_and(|&(_, count)| count > 0));
            (drawn && lit.touches(centre)).then_some(index)
        })
    }

    /// The maze on screen with the light on: the cached drawing, faded by the torch, with only
    /// the cells in the effects' reach, and the cells the effects along the run change, drawn
    /// again.
    pub(super) fn lit_mesh(&mut self, area: Rect, lit: &Lit) -> Arc<Mesh> {
        if lit.effects.along().frontier {
            self.refresh_frontier();
        }
        let origin = area.min;
        let base = self.mesh(area);
        if self.walls_only {
            return base;
        }
        let shown = self.mesh.take();
        let mesh = self.light_up(&base, shown.as_ref(), origin, lit);
        self.mesh = shown;
        mesh
    }

    /// `base` with the light on, its cells where `shown` put them.
    fn light_up(&self, base: &Mesh, shown: Option<&Shown>, origin: Pos2, lit: &Lit) -> Arc<Mesh> {
        let mut mesh = base.clone();
        let ambient = lit.ambient();
        let background = lit.light.background;
        if ambient < 1.0 {
            for vertex in &mut mesh.vertices {
                vertex.color = toward(vertex.color, background, ambient);
            }
        }
        let Some(world) = &self.world else { return Arc::new(mesh) };
        let cells: Box<dyn Iterator<Item = usize>> = if lit.effects.reaches_every_cell() || lit.finale().is_some() {
            Box::new(0..self.centres.len())
        } else {
            Box::new(self.in_reach(lit))
        };
        let mut corners = vec![];
        for index in cells {
            let (start, count) = shown.map_or(world.cells[index], |shown| shown.spot(world, index));
            if count == 0 {
                continue;
            }
            let centre = self.centres[index];
            let near = lit.touches(centre);
            let (along, scale, door) = self.run_look(index, lit);
            if !near && along.is_none() && scale == 1.0 && door == 0.0 {
                continue;
            }
            corners.clone_from(self.thin.as_ref().map_or(&self.shapes[index], |thin| &thin.outlines[index]));
            if corners.len() != count as usize {
                continue;
            }
            if scale != 1.0 {
                for point in &mut corners {
                    *point = (centre.0 + (point.0 - centre.0) * scale, centre.1 + (point.1 - centre.1) * scale);
                }
            }
            let fill = along.unwrap_or_else(|| self.fill_of(index));
            let fill = if near {
                lit.light_cell(centre, fill, &mut corners)
            } else {
                toward(fill, background, ambient)
            };
            for (vertex, &point) in mesh.vertices[start as usize..(start + count) as usize].iter_mut().zip(&corners) {
                vertex.pos = self.to_screen(origin, point);
                vertex.color = fill;
            }
            if door > 0.0 {
                self.draw_door(&mut mesh, origin, centre, &corners, fill, door);
            }
        }
        Arc::new(mesh)
    }

    /// Adds a frontier door to `mesh`: the cell with corners `corners` around `centre`, drawn smaller
    /// over it, its colour `fill` moved `amount` of the way toward the colour opposite its lightness,
    /// so that a ring of the cell's own colour frames it.
    pub(super) fn draw_door(
        &self,
        mesh: &mut Mesh,
        origin: Pos2,
        centre: Point,
        corners: &[Point],
        fill: Color32,
        amount: f32,
    ) {
        let fill = fill.to_array();
        let [r, g, b, a] = effects::mix(fill, effects::frontier_mark(fill), amount);
        let colour = Color32::from_rgba_premultiplied(r, g, b, a);
        let inset = effects::FRONTIER_INSET;
        let door: Vec<Point> = corners
            .iter()
            .map(|point| (centre.0 + (point.0 - centre.0) * inset, centre.1 + (point.1 - centre.1) * inset))
            .collect();
        let base = mesh.vertices.len() as u32;
        for &point in &door {
            mesh.colored_vertex(self.to_screen(origin, point), colour);
        }
        clip_ears(base, &door, &mut mesh.indices);
    }

    /// How the effects along the run show a cell: its colour, when they change it, how large it is
    /// drawn, and how strongly a frontier door shows on it (0 = none).
    pub(super) fn run_look(&self, index: usize, lit: &Lit) -> (Option<Color32>, f32, f32) {
        let along = lit.effects.along();
        let sizes = &lit.sizes;
        let rgb = |colour: Color32| [colour.r(), colour.g(), colour.b()];
        let background = rgb(lit.light.background);
        // Halfway from the accent to white, so the effects stand out on what they cross.
        let bright = effects::bright(rgb(lit.light.accent));
        // After a build, the marks it left, until a new run marks the cell.
        let mark = self.marks[index].or_else(|| self.left.as_ref().and_then(|left| left[index]));
        let mut fill: Option<[u8; 4]> = None;
        let own = |fill: Option<[u8; 4]>| fill.unwrap_or_else(|| self.fill_of(index).to_array());
        if along.reveal && mark.is_none() {
            fill = Some(effects::unreached(own(fill), background, sizes));
        }
        if along.backtrack && matches!(mark, Some(Mark::Open | Mark::Traversed)) {
            fill = Some(effects::left_behind(own(fill), background, sizes));
        }
        // Drawn over the cell after everything else, so that a fresh trail does not hide it.
        let mut door = if along.frontier && self.frontier.as_ref().is_some_and(|frontier| frontier[index]) {
            effects::frontier(lit.light.motion, lit.effects.effects.calm, sizes)
        } else {
            0.0
        };
        let mut scale = 1.0;
        // The trail holds while the run is paused; a cell still growing finishes.
        // The snake's head keeps its own colour.
        let trail = if along.trail && mark != Some(Mark::SnakeHead) {
            effects::trail(lit.light.time - self.reached[index], sizes)
        } else {
            0.0
        };
        if trail > 0.0 {
            let toward = lit.light.trail.map_or(bright, rgb);
            fill = Some(effects::mix(own(fill), toward, trail));
        }
        if along.pop {
            scale = effects::pop(lit.light.motion - self.born[index], sizes);
        }
        if along.beacon
            && let Some(&ring) = self.halo.0.get(index).filter(|&&ring| ring > 0.0)
        {
            let still = lit.effects.effects.calm;
            let amount = ring * effects::beacon(lit.light.motion, still, sizes);
            fill = Some(effects::mix(own(fill), bright, amount));
        }
        // These come and go with the run.
        let fade = lit.light.fade;
        if fade < 1.0 {
            fill = fill.map(|[r, g, b, _]| effects::mix(own(None), [r, g, b], fade));
            scale = 1.0 + (scale - 1.0) * fade;
            door *= fade;
        }
        // After a watched build, one wave crosses the new maze by distance from the start.
        if along.flow
            && let (Some(flood), Some((_, start))) = (&self.flood, &self.settling)
            && let Some(&share) = flood.get(index).filter(|share| !share.is_nan())
        {
            let amount = effects::flood((lit.light.motion - start) / FADE_OUT_SECONDS, share, sizes);
            if amount > 0.0 {
                fill = Some(effects::mix(own(fill), bright, amount));
            }
        }
        let route_at = self.flow_at.get(index).copied().filter(|at| !at.is_nan());
        let route_length = self.flow.last().map_or(0.0, |&(_, along)| along) * lit.scale;
        if along.flow
            && let Some(&place) = self.flow_index.get(index).filter(|place| !place.is_nan())
        {
            let (head, speed) = self.flow_head;
            let amount = effects::flow(head, place, self.flow.len() as f32, speed, sizes);
            if amount > 0.0 {
                fill = Some(effects::mix(own(fill), bright, amount));
            }
        }
        if let Some(finale) = lit.finale() {
            let age = finale.age(lit.light.motion);
            // How far the band has gone past this cell, from where it started.
            let Finale::Burst(_) = finale;
            let behind = route_at.and_then(|at| {
                let from_goal = route_length - at * lit.scale;
                effects::finale_front(age, route_length, sizes).map(|front| front - from_goal)
            });
            let amount = behind.map_or(0.0, |behind| effects::finale(behind, sizes));
            if amount > 0.0 {
                fill = Some(effects::mix(own(fill), bright, amount));
            }
        }
        (fill.map(|[r, g, b, a]| Color32::from_rgba_premultiplied(r, g, b, a)), scale, door)
    }

    /// The part of the maze, in maze coordinates, that `area` shows, with room for a light to bend cells into it.
    pub(super) fn visible(&self, area: Rect) -> Rect {
        let to_world = |at: Vec2| ((at - self.view.offset) / self.view.scale).to_pos2();
        Rect::from_min_max(to_world(Vec2::ZERO), to_world(area.size())).expand(2.0 * self.cell_size)
    }

    /// `mesh`, in maze coordinates, moved to where the view puts it in `area`: each cell's vertices
    /// and triangles from the pair given, kept only when its box in `boxes` is in sight, unless
    /// all of `extent` is. Where each kept cell's vertices went, when some were left out.
    fn on_screen(
        &self,
        area: Rect,
        mesh: &Mesh,
        (cells, triangles): (&[Span], &[Span]),
        boxes: &Painted,
        extent: Rect,
    ) -> (Mesh, Option<Vec<Span>>) {
        let visible = self.visible(area);
        let place = |vertex: &epaint::Vertex| epaint::Vertex {
            pos: self.to_screen(area.min, (vertex.pos.x, vertex.pos.y)),
            ..*vertex
        };
        if visible.contains_rect(extent) {
            let mut mesh = mesh.clone();
            mesh.vertices.iter_mut().for_each(|vertex| *vertex = place(vertex));
            return (mesh, None);
        }
        let mut shown = Mesh::default();
        let mut placed = vec![(0, 0); cells.len()];
        let width = self.maze.cols().max(1);
        let in_sight = boxes.rows.iter().enumerate().filter(|(_, row)| row.intersects(visible));
        for index in in_sight.flat_map(|(row, _)| row * width..((row + 1) * width).min(cells.len())) {
            let (start, count) = cells[index];
            if count == 0 || !boxes.bounds[index].intersects(visible) {
                continue;
            }
            let base = shown.vertices.len() as u32;
            let (first, length) = triangles[index];
            shown
                .vertices
                .extend(mesh.vertices[start as usize..(start + count) as usize].iter().map(place));
            let indices = &mesh.indices[first as usize..(first + length) as usize];
            shown.indices.extend(indices.iter().map(|&at| at - start + base));
            placed[index] = (base, count);
        }
        (shown, Some(placed))
    }

    /// The maze on screen: the mesh in maze coordinates, moved to where the view puts it. When
    /// part of the maze is out of `area`, only the cells in sight are drawn.
    pub(super) fn mesh(&mut self, area: Rect) -> Arc<Mesh> {
        if let Some(shown) = &self.mesh
            && shown.view == self.view
            && shown.area == area
        {
            return shown.mesh.clone();
        }
        let world = match self.world.take() {
            Some(world) => world,
            None => self.build_mesh(|(x, y)| Pos2::new(x, y)),
        };
        let (mesh, cells) = self.on_screen(area, &world.mesh, (&world.cells, &world.triangles), &world, world.extent);
        self.world = Some(world);
        let mesh = Arc::new(mesh);
        self.mesh = Some(Shown {
            view: self.view,
            area,
            mesh: mesh.clone(),
            cells,
        });
        mesh
    }

    /// The thin walls on screen, if walls are thin, kept while nothing moves and no light is on.
    pub(super) fn walls_shape(&mut self, area: Rect, width: f32, lit: Option<&Lit>) -> Option<Arc<Mesh>> {
        self.thin.as_ref()?;
        if let Some(lit) = lit {
            return Some(Arc::new(self.build_walls(area, width, Some(lit))));
        }
        if let Some((view, at, drawn, mesh)) = &self.walls_mesh
            && *view == self.view
            && *at == area
            && *drawn == width
        {
            return Some(mesh.clone());
        }
        // Bars at least a point thick are as thick in maze units as `width` or one point, so
        // they are kept in maze units until that changes, and only moved as the view pans.
        let thick = width.max(1.0 / self.view.scale);
        let mesh = match &self.world {
            Some(world) => {
                if self.bars.as_ref().is_none_or(|bars| bars.width != thick) {
                    self.bars = Some(self.build_bars(thick));
                }
                let bars = self.bars.as_ref().unwrap();
                let extent = Rect::from_min_size(Pos2::ZERO, self.size).expand(thick);
                self.on_screen(area, &bars.mesh, (&bars.cells, &bars.triangles), world, extent)
                    .0
            }
            None => self.build_walls(area, width, None),
        };
        let mesh = Arc::new(mesh);
        self.walls_mesh = Some((self.view, area, width, mesh.clone()));
        Some(mesh)
    }

    /// A bar `width` maze units thick along every thin wall, and at least a point thick, moved and
    /// lit as the light moves and lights its cell. Exports use the same units, so they match.
    /// The thin walls in maze coordinates, `width` thick, unlit.
    fn build_bars(&self, width: f32) -> Bars {
        let mut mesh = Mesh::default();
        let Some(thin) = &self.thin else {
            return Bars {
                width,
                mesh,
                cells: vec![],
                triangles: vec![],
            };
        };
        let plain = color(self.scheme.color_block);
        let mut cells = Vec::with_capacity(thin.walls.len());
        let mut triangles = Vec::with_capacity(thin.walls.len());
        for (index, segments) in thin.walls.iter().enumerate() {
            let plain = if self.walls_only { self.fill_of(index) } else { plain };
            let (start, first) = (mesh.vertices.len() as u32, mesh.indices.len() as u32);
            for &((ax, ay), (bx, by)) in segments {
                bar(&mut mesh, Pos2::new(ax, ay), Pos2::new(bx, by), width, plain);
            }
            cells.push((start, mesh.vertices.len() as u32 - start));
            triangles.push((first, mesh.indices.len() as u32 - first));
        }
        Bars { width, mesh, cells, triangles }
    }

    /// Only the walls of cells in sight in `area` are drawn.
    pub(super) fn build_walls(&self, area: Rect, width: f32, lit: Option<&Lit>) -> Mesh {
        let mut mesh = Mesh::default();
        let Some(thin) = &self.thin else { return mesh };
        let origin = area.min;
        let visible = self.visible(area);
        let bounds = self.world.as_ref().map(|world| world.bounds.as_slice());
        let width = (width * self.view.scale).max(1.0);
        let plain = color(self.scheme.color_block);
        let ambient = lit.map_or(1.0, Lit::ambient);
        for (index, segments) in thin.walls.iter().enumerate() {
            if segments.is_empty() || bounds.is_some_and(|bounds| !bounds[index].intersects(visible)) {
                continue;
            }
            let plain = if self.walls_only {
                lit.and_then(|lit| self.run_look(index, lit).0)
                    .unwrap_or_else(|| self.fill_of(index))
            } else {
                plain
            };
            let centre = self.centres[index];
            let near = lit.filter(|lit| lit.touches(centre));
            let fill = match (near, lit) {
                (Some(lit), _) => lit.colour(centre, plain),
                (None, Some(lit)) => toward(plain, lit.light.background, ambient),
                (None, None) => plain,
            };
            for &(a, b) in segments {
                let mut ends = [a, b];
                if let Some(lit) = near {
                    lit.deform(centre, &mut ends);
                }
                bar(&mut mesh, self.to_screen(origin, ends[0]), self.to_screen(origin, ends[1]), width, fill);
            }
        }
        mesh
    }
}
