//! A frame of the canvas as a value: what is shown and how each cell looks. Nothing here keeps a drawing or paints.

use super::*;

/// The least width of a cell on screen, in points, for its colour to cross it from one side; a smaller one takes it
/// everywhere at once.
const LEAST_SWEPT: f32 = 8.0;
/// The least a cell measures on screen, in points, for the sides a frontier door opens to to show.
const LEAST_NOTCHED: f32 = 9.0;
/// The corners and the triangles' indices most doors take, their notches with them.
const ROOM_FOR_A_DOOR: (usize, usize) = (24, 48);
/// How much of a side the notch in a door's frame takes.
const NOTCH: f32 = 0.45;

/// What a frame shows. The large data is borrowed from the canvas; only small values are its own.
pub(super) struct Scene<'a> {
    pub(super) maze: &'a Maze,
    pub(super) marks: &'a [Option<Mark>],
    pub(super) polygons: &'a [Vec<Point>],
    /// Each cell as drawn: its polygon with softened corners.
    pub(super) shapes: &'a [Vec<Point>],
    pub(super) centres: &'a [Point],
    pub(super) thin: Option<&'a Thin>,
    pub(super) scheme: &'a ColorScheme,
    pub(super) dress: &'a Dress,
    /// How much of the snake and the mouse to draw, and the pixels in a point.
    pub(super) detail: Detail,
    pub(super) density: f32,
    pub(super) run: &'a Run,
    pub(super) glide: Option<&'a Glide>,
    pub(super) sides: &'a Sides,
    pub(super) halo: &'a Halo,
    /// How large the maze and a typical cell are, in maze units.
    pub(super) size: Vec2,
    pub(super) cell_size: f32,
    pub(super) seam: Seam,
    pub(super) view: Viewport,
    /// Where the canvas is on screen.
    pub(super) area: Rect,
    /// The one floor shown, or none for all.
    pub(super) floor: Option<usize>,
    /// How far unmarked passages are dimmed toward the background, from 0 to 1.
    pub(super) dim: f32,
    pub(super) walls_only: bool,
    /// A map's text, shown instead of walls and passages.
    pub(super) text: Option<&'a Pieces>,
}

impl Scene<'_> {
    /// The colour of a cell, by its index.
    pub(super) fn fill_of(&self, index: usize) -> Color32 {
        self.fill_at(index, None)
    }

    /// The colour of a cell `across` of the way through it as its colour crosses it, or in its middle.
    fn fill_at(&self, index: usize, across: Option<f32>) -> Color32 {
        self.run.settled(index, self.own_fill(index), across)
    }

    /// How far each corner of a cell lies along the way its colour crosses it, from 0 to 1, while it does and the cell
    /// is large enough on screen to tell.
    fn corners_across(&self, index: usize) -> Option<Vec<f32>> {
        let way = self.run.way(index)?;
        if self.walls_only || self.cell_size * self.view.scale < LEAST_SWEPT {
            return None;
        }
        let along = |&(x, y): &Point| x * way.0 + y * way.1;
        let corners = self.corners(index);
        let (from, to) = corners
            .iter()
            .map(along)
            .fold((f32::MAX, f32::MIN), |(from, to), at| (from.min(at), to.max(at)));
        (to > from).then(|| corners.iter().map(|corner| (along(corner) - from) / (to - from)).collect())
    }

    /// The corners of a cell as drawn while nothing moves it.
    fn corners(&self, index: usize) -> &[Point] {
        self.thin.map_or(&self.shapes[index], |thin| &thin.outlines[index])
    }

    /// What a cell's surface is coloured with before the effects.
    pub(super) fn coat(&self, index: usize) -> Coat {
        match self.corners_across(index) {
            Some(across) => Coat::Corners(across.into_iter().map(|at| self.fill_at(index, Some(at))).collect()),
            None => Coat::Plain(self.surface_fill(index)),
        }
    }

    /// Open ground's colour, dimmed as set.
    pub(super) fn ground(&self, row: usize, col: usize) -> Color32 {
        let ground = color(open_color(self.scheme, self.maze.terrain(row, col)));
        if self.dim > 0.0 {
            mix(ground, color(self.scheme.color_bg), self.dim)
        } else {
            ground
        }
    }

    /// A cell's colour from its kind, terrain and mark.
    pub(super) fn own_fill(&self, index: usize) -> Color32 {
        if self.text.is_some() {
            return self.paper(index);
        }
        let cols = self.maze.cols();
        let (row, col) = (index / cols, index % cols);
        let cell = self.maze.data[row][col];
        match self.marks[index] {
            // Thin walls leave everything but the passages to the background.
            _ if self.thin.is_some() && !self.passage(index) => color(self.scheme.color_bg),
            // Unmarked open ground shows its terrain, as does ground under a gliding snake or mouse.
            None | Some(Mark::Open) if cell == OPEN => self.ground(row, col),
            Some(Mark::SnakeHead | Mark::Mouse | Mark::SnakeBody(_) | Mark::Food(_))
                if cell == OPEN && self.glide.is_some() =>
            {
                self.ground(row, col)
            }
            // A run's mark on mud or water lets the ground show through.
            Some(
                mark @ (Mark::Visiting(_)
                | Mark::Traversed
                | Mark::Path
                | Mark::BestPath
                | Mark::Heat(_)
                | Mark::Reached(_)
                | Mark::Measured(_)
                | Mark::Leg(_)),
            ) if cell == OPEN && self.maze.terrain(row, col) != Terrain::Plain => {
                let ground = color(open_color(self.scheme, self.maze.terrain(row, col)));
                mix(fill(self.scheme, cell, Some(mark)), ground, f32::from(GROUND_SHOWS) / 255.0)
            }
            mark => fill(self.scheme, cell, mark),
        }
    }

    /// A cell's colour as its surface is drawn: only a tint of it when just the walls are.
    pub(super) fn surface_fill(&self, index: usize) -> Color32 {
        if self.walls_only {
            mix(color(self.scheme.color_bg), self.fill_of(index), f32::from(WALL_ONLY_TINT) / 255.0)
        } else {
            self.fill_of(index)
        }
    }

    /// Whether a cell shows as a passage when walls are thin: open ground, or any cell a
    /// highlight has opened up, as the cells a generator carves are.
    pub(super) fn passage(&self, index: usize) -> bool {
        match self.marks[index] {
            None => self.maze.data[index / self.maze.cols()][index % self.maze.cols()] == OPEN,
            Some(mark) => mark != Mark::Block,
        }
    }

    /// Where a point of the maze is on screen.
    pub(super) fn to_screen(&self, point: Point) -> Pos2 {
        on_screen(self.view, self.area.min, point)
    }

    /// The box around the whole maze, in maze units, with the text on it, which may reach further.
    pub(super) fn whole(&self) -> Rect {
        let maze = Rect::from_min_size(Pos2::ZERO, self.size);
        self.text_rect().map_or(maze, |text| maze.union(text))
    }

    /// The part of the maze in view, in maze units: one floor's cells, or the whole maze.
    pub(super) fn focus(&self) -> Rect {
        let whole = self.whole();
        let Some(floor) = self.floor else { return whole };
        let cols = self.maze.cols();
        let points = self
            .maze
            .floor_rows(floor)
            .flat_map(|row| (0..cols).map(move |col| row * cols + col))
            .flat_map(|index| self.polygons[index].iter());
        let mut rect = Rect::NOTHING;
        for &(x, y) in points {
            rect.extend_with(egui::pos2(x, y));
        }
        if rect.is_positive() { rect } else { whole }
    }

    /// How far the same cell lies from one floor to the next, in maze units.
    pub(super) fn floor_step(&self) -> Vec2 {
        let cols = self.maze.cols();
        let band = self.maze.floor_band();
        let (a, b) = (0, band * cols);
        match (self.centres.get(a), self.centres.get(b)) {
            (Some(a), Some(b)) => vec2(b.0 - a.0, b.1 - a.1),
            _ => Vec2::ZERO,
        }
    }

    /// Whether a cell is one of a circular maze's ring cells, which are not convex.
    pub(super) fn is_ring_cell(&self, index: usize) -> bool {
        self.maze.unit_shape == UnitShape::Circular && index >= self.maze.cols()
    }

    /// The light for this frame with sizes from the shorter side of the canvas; `world` is the maze as drawn, if it has been.
    pub(super) fn lit<'a>(&self, effects: &'a EffectOptions, light: Light, world: Option<&Painted>) -> Lit<'a> {
        let index = light.cell.row * self.maze.cols() + light.cell.col;
        let sizes = Sizes::new(self.area.size().min_elem(), self.cell_size * self.view.scale, effects.strength);
        let mut lit = Lit {
            effects,
            light,
            sizes,
            focus: self.centres.get(index).copied().unwrap_or_default(),
            scale: self.view.scale,
            bends: true,
            pulses: vec![],
            seam: self.seam,
            least_kept: [0.0; Terrain::ALL.len()],
            // No colour is transparent, so none is taken for one worked out.
            fog: Default::default(),
        };
        if effects.along().reveal {
            let [r, g, b, _] = light.background.to_array();
            let wall = color(self.scheme.color_block).to_array();
            lit.least_kept = Terrain::ALL.map(|terrain| {
                effects::least_kept(color(open_color(self.scheme, terrain)).to_array(), wall, [r, g, b])
            });
        }
        if effects.effects.ripple {
            lit.pulses = self.run.pulses_at(light.motion);
        }
        // Only ripples move cells.
        lit.bends = !effects.effects.ripple || self.in_reach(&lit, world).nth(MOST_BENT_CELLS).is_none();
        lit
    }

    /// The drawn cells an effect around the lit cell, or a ripple, reaches.
    pub(super) fn in_reach<'a>(&'a self, lit: &'a Lit, world: Option<&'a Painted>) -> impl Iterator<Item = usize> + 'a {
        let cells = world.map(|world| world.cells.as_slice());
        self.centres.iter().enumerate().filter_map(move |(index, &centre)| {
            let drawn = cells.is_none_or(|cells| cells.get(index).is_some_and(|&(_, count)| count > 0));
            (drawn && lit.touches(centre)).then_some(index)
        })
    }

    /// How the effects along the run show a cell: its colour, when they change it, how large it is
    /// drawn, and how strongly a frontier door shows on it (0 = none).
    pub(super) fn run_look(&self, index: usize, lit: &Lit) -> (Option<Color32>, f32, f32) {
        self.run_look_at(index, lit, None)
    }

    /// [`Self::run_look`], `across` of the way through the cell as its colour crosses it, or in its middle.
    fn run_look_at(&self, index: usize, lit: &Lit, across: Option<f32>) -> (Option<Color32>, f32, f32) {
        let along = lit.effects.along();
        let sizes = &lit.sizes;
        let rgb = |colour: Color32| [colour.r(), colour.g(), colour.b()];
        let background = rgb(lit.light.background);
        // Halfway from the accent to white, so the effects stand out on what they cross.
        let bright = effects::bright(rgb(lit.light.accent));
        // After a build, the marks it left, until a new run marks the cell.
        let mark = self.marks[index].or_else(|| self.run.left_on(index));
        let mut fill: Option<[u8; 4]> = None;
        let own = |fill: Option<[u8; 4]>| fill.unwrap_or_else(|| self.fill_at(index, across).to_array());
        let tints = self.run.tints(index, mark, lit.light.time, along, across);
        if along.reveal && tints.reveal > 0.0 {
            let base = own(fill);
            let cols = self.maze.cols();
            let (row, col) = (index / cols, index % cols);
            let terrain = (self.maze.data[row][col] == OPEN).then(|| self.maze.terrain(row, col));
            let [r, g, b, _] = lit.fogged(self.centres[index], base, terrain, background);
            fill = Some(effects::mix(base, [r, g, b], tints.reveal));
        }
        if along.backtrack && tints.backtrack > 0.0 {
            let base = own(fill);
            let [r, g, b, _] = effects::left_behind(base, background, sizes);
            fill = Some(effects::mix(base, [r, g, b], tints.backtrack));
        }
        // Drawn over the cell after everything else, so that a fresh trail does not hide it.
        let mut door = if along.frontier && self.run.ways_on(index).is_some() {
            effects::frontier(lit.light.motion, lit.effects.effects.calm, sizes)
        } else {
            0.0
        };
        let mut scale = 1.0;
        // The trail holds while the run is paused; a cell still growing finishes.
        // The snake's head keeps its own colour.
        if along.trail && tints.trail > 0.0 {
            let trail = tints.trail * effects::trail_peak(sizes);
            let toward = lit.light.trail.map_or(bright, rgb);
            fill = Some(effects::mix(own(fill), toward, trail));
        }
        if along.pop {
            scale = self.run.pop(index, lit.light.motion, sizes);
        }
        if along.beacon
            && let Some(&ring) = self.halo.shown.get(index).filter(|&&ring| ring > 0.0)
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
            && let Some((through, share)) = self.run.flood_at(index, lit.light.motion)
        {
            let amount = effects::flood(through, share, sizes);
            if amount > 0.0 {
                fill = Some(effects::mix(own(fill), bright, amount));
            }
        }
        if along.flow
            && let Some(place) = self.run.flow_place(index)
        {
            let (head, speed) = self.run.flow_head;
            let amount = effects::flow(head, place, self.run.flow.len() as f32, speed, sizes);
            if amount > 0.0 {
                fill = Some(effects::mix(own(fill), bright, amount));
            }
        }
        if let Some(finale) = lit.finale() {
            let age = finale.age(lit.light.motion);
            // How far the band has gone past this cell, from where it started.
            let Finale::Burst(_) = finale;
            let route_length = self.run.flow_length() * lit.scale;
            let behind = self.run.flow_along(index).and_then(|at| {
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
        for (index, (cell, polygon)) in self.maze.data.iter().flatten().zip(self.shapes).enumerate() {
            if !matches!(*cell, OPEN | BLOCK) {
                continue;
            }
            let fill = self.coat(index);
            corners.clone_from(self.thin.map_or(polygon, |thin| &thin.outlines[index]));
            let base = mesh.vertices.len() as u32;
            mesh.vertices
                .extend(corners.iter().enumerate().map(|(corner, &point)| epaint::Vertex {
                    pos: place(point),
                    uv: epaint::WHITE_UV,
                    color: fill.at(corner),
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

    /// The maze on screen: the mesh in maze coordinates, moved to where the view puts it. When
    /// part of the maze is out of sight, only the cells in sight are drawn.
    pub(super) fn mesh(&self, cache: &mut MeshCache) -> Arc<Mesh> {
        cache.mesh(
            self.view,
            self.area,
            || self.build_mesh(|(x, y)| Pos2::new(x, y)),
            |world| self.place(&world.mesh, (&world.cells, &world.triangles), world, world.extent, true),
        )
    }

    /// The maze on screen with the light on: the cached drawing, faded by the torch, with only
    /// the cells in the effects' reach, and the cells the effects along the run change, drawn
    /// again.
    pub(super) fn lit_mesh(&self, cache: &mut MeshCache, lit: &Lit) -> Arc<Mesh> {
        let base = self.mesh(cache);
        if self.walls_only {
            return base;
        }
        let cells = cache.world().and_then(|world| self.changed(lit, world));
        self.light_up(&base, cache, lit, cells)
    }

    /// [`Self::lit_mesh`] drawn from every cell.
    #[cfg(test)]
    pub(super) fn lit_mesh_of_all(&self, cache: &mut MeshCache, lit: &Lit) -> Arc<Mesh> {
        let base = self.mesh(cache);
        self.light_up(&base, cache, lit, None)
    }

    /// The cells the effects change, in order, but for the torch dimming all alike beyond its reach; none when they may be
    /// any: fog, dead ends and a build's flood lie all over the maze.
    fn changed(&self, lit: &Lit, world: &Painted) -> Option<Vec<usize>> {
        let along = lit.effects.along();
        if along.reveal || along.backtrack || (along.flow && self.run.is_flooding()) {
            return None;
        }
        let mut cells = self.run.changed_along(along);
        if lit.effects.torch() || !lit.pulses.is_empty() {
            cells.extend(self.in_reach(lit, Some(world)));
        }
        if along.beacon {
            cells.extend_from_slice(&self.halo.cells);
        }
        if lit.finale().is_some() {
            cells.extend(self.run.flow.iter().map(|&(cell, _)| cell));
        }
        cells.sort_unstable();
        cells.dedup();
        Some(cells)
    }

    /// `base` with every colour dimmed as the torch dims those beyond its reach.
    fn dimmed(&self, base: &Mesh, lit: &Lit) -> Mesh {
        // With room for the doors, so that adding them does not copy the whole mesh again.
        let doors = if lit.effects.along().frontier { self.run.doors() } else { 0 };
        let mut mesh = Mesh::with_texture(base.texture_id);
        mesh.vertices.reserve_exact(base.vertices.len() + doors * ROOM_FOR_A_DOOR.0);
        mesh.vertices.extend_from_slice(&base.vertices);
        mesh.indices.reserve_exact(base.indices.len() + doors * ROOM_FOR_A_DOOR.1);
        mesh.indices.extend_from_slice(&base.indices);
        let ambient = lit.ambient();
        if ambient < 1.0 {
            // Neighbouring corners mostly share a colour, worked out once.
            let mut last = (Color32::TRANSPARENT, Color32::TRANSPARENT);
            for vertex in &mut mesh.vertices {
                if vertex.color != last.0 {
                    last = (vertex.color, toward(vertex.color, lit.light.background, ambient));
                }
                vertex.color = last.1;
            }
        }
        mesh
    }

    /// `base` with the light on, its cells where the mesh last drawn put them; `changed` are the cells the effects may
    /// change beyond the torch's even dimming, or none for all.
    fn light_up(&self, base: &Mesh, cache: &MeshCache, lit: &Lit, changed: Option<Vec<usize>>) -> Arc<Mesh> {
        let ambient = lit.ambient();
        let background = lit.light.background;
        let mut mesh = self.dimmed(base, lit);
        let Some(world) = cache.world() else { return Arc::new(mesh) };
        let shown = cache.shown();
        let cells: Box<dyn Iterator<Item = usize>> = match changed {
            Some(cells) => Box::new(cells.into_iter()),
            None => Box::new(0..self.centres.len()),
        };
        let mut corners = vec![];
        for index in cells {
            let (start, count) = shown.map_or(world.cells[index], |shown| shown.spot(world, index));
            if count == 0 {
                continue;
            }
            let centre = self.centres[index];
            let near = lit.touches(centre);
            note(Work::Looked, 1);
            let (along, scale, door) = self.run_look(index, lit);
            if !near && along.is_none() && scale == 1.0 && door == 0.0 {
                continue;
            }
            let own = self.corners(index);
            if own.len() != count as usize {
                continue;
            }
            let moves = scale != 1.0 || (near && lit.moves());
            corners.clear();
            if moves || door > 0.0 {
                corners.extend_from_slice(own);
            }
            if scale != 1.0 {
                for point in &mut corners {
                    *point = (centre.0 + (point.0 - centre.0) * scale, centre.1 + (point.1 - centre.1) * scale);
                }
            }
            let fill = along.unwrap_or_else(|| self.fill_of(index));
            if near {
                lit.deform(centre, &mut corners);
            }
            let shine = |fill| {
                if near {
                    lit.colour(centre, fill)
                } else {
                    toward(fill, background, ambient)
                }
            };
            let fill = shine(fill);
            let coat = self.corners_across(index).map(|across| {
                let at = |at| {
                    self.run_look_at(index, lit, Some(at))
                        .0
                        .unwrap_or_else(|| self.fill_at(index, Some(at)))
                };
                Coat::Corners(across.into_iter().map(|across| shine(at(across))).collect())
            });
            let coat = coat.unwrap_or(Coat::Plain(fill));
            note(Work::Corners, count as usize);
            let vertices = &mut mesh.vertices[start as usize..(start + count) as usize];
            for (corner, vertex) in vertices.iter_mut().enumerate() {
                vertex.color = coat.at(corner);
            }
            if moves {
                for (vertex, &point) in vertices.iter_mut().zip(&corners) {
                    vertex.pos = self.to_screen(point);
                }
            }
            if door > 0.0 {
                self.draw_door(&mut mesh, index, &corners, fill, door);
            }
        }
        Arc::new(mesh)
    }

    /// Adds a frontier door to `mesh`: the cell `index` with corners `corners`, drawn smaller
    /// over it, its colour `fill` moved `amount` of the way toward the colour opposite its lightness,
    /// so that a ring of the cell's own colour frames it. Where the cells are large enough to tell, the ring is notched
    /// on each side the run may still go on by.
    pub(super) fn draw_door(&self, mesh: &mut Mesh, index: usize, corners: &[Point], fill: Color32, amount: f32) {
        let centre = self.centres[index];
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
            mesh.colored_vertex(self.to_screen(point), colour);
        }
        triangulate(self.is_ring_cell(index), base, &door, &mut mesh.indices);
        if self.cell_size * self.view.scale < LEAST_NOTCHED {
            return;
        }
        for &next in self.run.ways_on(index).unwrap_or_default() {
            let Some((a, b)) = self.side_toward(index, corners, next) else {
                continue;
            };
            // The middle of that side, from the door's edge out to the cell's.
            let along = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let (from, to) = (along(0.5 - NOTCH / 2.0), along(0.5 + NOTCH / 2.0));
            let inner = |(x, y): Point| (centre.0 + (x - centre.0) * inset, centre.1 + (y - centre.1) * inset);
            let base = mesh.vertices.len() as u32;
            for point in [inner(from), from, to, inner(to)] {
                mesh.colored_vertex(self.to_screen(point), colour);
            }
            mesh.indices.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    /// The side of the cell `index`, with corners `corners`, that faces the cell `next`: the one whose middle lies most
    /// that way. None across a joined edge or between floors, where no side on screen leads there.
    fn side_toward(&self, index: usize, corners: &[Point], next: usize) -> Option<(Point, Point)> {
        let (from, to) = (self.centres[index], self.centres[next]);
        let way = (to.0 - from.0, to.1 - from.1);
        if self.is_ring_cell(index) || way.0.hypot(way.1) > 2.0 * self.cell_size {
            return None;
        }
        let sides = corners.iter().copied().zip(corners.iter().copied().cycle().skip(1));
        let reach = |&(a, b): &(Point, Point)| {
            let middle = ((a.0 + b.0) / 2.0 - from.0, (a.1 + b.1) / 2.0 - from.1);
            middle.0 * way.0 + middle.1 * way.1
        };
        sides.max_by(|a, b| reach(a).total_cmp(&reach(b)))
    }

    /// The part of the maze, in maze coordinates, that the canvas shows, with room for a light to bend cells into it.
    pub(super) fn visible(&self) -> Rect {
        let to_world = |at: Vec2| ((at - self.view.offset) / self.view.scale).to_pos2();
        Rect::from_min_max(to_world(Vec2::ZERO), to_world(self.area.size())).expand(2.0 * self.cell_size)
    }

    /// `mesh`, in maze coordinates, moved to where the view puts it: each cell's vertices
    /// and triangles from the pair given, kept only when its box in `boxes` is in sight, unless
    /// all of `extent` is. Where each kept cell's vertices went, when some were left out and `spots` are asked for.
    fn place(
        &self,
        mesh: &Mesh,
        (cells, triangles): (&[Span], &[Span]),
        boxes: &Painted,
        extent: Rect,
        spots: bool,
    ) -> (Mesh, Option<Vec<Span>>) {
        let visible = self.visible();
        let (view, origin) = (self.view, self.area.min);
        let place = |vertex: &epaint::Vertex| epaint::Vertex {
            pos: on_screen(view, origin, (vertex.pos.x, vertex.pos.y)),
            ..*vertex
        };
        if visible.contains_rect(extent) {
            let mut mesh = mesh.clone();
            mesh.vertices.iter_mut().for_each(|vertex| *vertex = place(vertex));
            return (mesh, None);
        }
        // Room for the share of the maze in sight, so that the mesh seldom grows as it fills.
        let share = (visible.intersect(extent).area() / extent.area()).clamp(0.0, 1.0);
        let room = |all: usize| (all as f32 * share) as usize;
        let mut shown = Mesh::default();
        shown.vertices.reserve(room(mesh.vertices.len()));
        shown.indices.reserve(room(mesh.indices.len()));
        let mut placed = if spots { vec![(0, 0); cells.len()] } else { vec![] };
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
            if let Some(spot) = placed.get_mut(index) {
                *spot = (base, count);
            }
        }
        (shown, spots.then_some(placed))
    }

    /// The thin walls in maze coordinates, `width` thick, unlit.
    fn build_bars(&self, width: f32) -> Bars {
        let mut mesh = Mesh::default();
        let Some(thin) = self.thin else {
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

    /// A bar `width` maze units thick along every thin wall, and at least a point thick, moved and
    /// lit as the light moves and lights its cell. Exports use the same units, so they match.
    /// Only the walls of cells in sight are drawn.
    pub(super) fn build_walls(&self, width: f32, lit: Option<&Lit>, world: Option<&Painted>) -> Mesh {
        let mut mesh = Mesh::default();
        let Some(thin) = self.thin else { return mesh };
        let visible = self.visible();
        let bounds = world.map(|world| world.bounds.as_slice());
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
                bar(&mut mesh, self.to_screen(ends[0]), self.to_screen(ends[1]), width, fill);
            }
        }
        mesh
    }

    /// The thin walls on screen, if walls are thin, kept while nothing moves and no light is on.
    pub(super) fn walls(&self, cache: &mut MeshCache, width: f32, lit: Option<&Lit>) -> Option<Arc<Mesh>> {
        self.thin?;
        if lit.is_some() {
            return Some(Arc::new(self.build_walls(width, lit, cache.world())));
        }
        // Bars at least a point thick are as thick in maze units as `width` or one point, so
        // they are kept in maze units until that changes, and only moved as the view pans.
        let thick = width.max(1.0 / self.view.scale);
        let extent = Rect::from_min_size(Pos2::ZERO, self.size).expand(thick);
        Some(cache.walls(
            (self.view, self.area),
            (width, thick),
            || self.build_bars(thick),
            |bars, world| self.place(&bars.mesh, (&bars.cells, &bars.triangles), world, extent, false).0,
            || self.build_walls(width, None, None),
        ))
    }
}

/// Where a point of the maze is on screen, on a canvas at `origin` with this `view`.
pub(super) fn on_screen(view: Viewport, origin: Pos2, (x, y): Point) -> Pos2 {
    origin + view.offset + vec2(x, y) * view.scale
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::ArgEffect;

    /// What a scene borrows, for a row of five open cells, with no canvas.
    struct Parts {
        maze: Maze,
        marks: Vec<Option<Mark>>,
        polygons: Vec<Vec<Point>>,
        centres: Vec<Point>,
        scheme: ColorScheme,
        dress: Dress,
        run: Run,
        halo: Halo,
        sides: Sides,
    }

    impl Parts {
        fn new() -> Self {
            let maze = Maze::new(UnitShape::Square, 1, 5, OPEN);
            let (_, polygons) = maze.grid().layout(1.0);
            Self {
                marks: vec![None; 5],
                centres: polygons.iter().map(|polygon| centre(polygon)).collect(),
                polygons,
                scheme: ColorScheme::default(),
                dress: Dress::new(&ColorScheme::default()),
                run: Run::new(5),
                halo: Halo::default(),
                sides: Sides::default(),
                maze,
            }
        }

        /// Marks a cell at `seconds` on both clocks.
        fn mark(&mut self, seconds: f32, cell: usize, mark: Mark) {
            let _ = self.run.set_clocks(seconds, seconds);
            let old = self.marks[cell].replace(mark);
            self.run.note_change(cell, self.centres[cell], old, Some(mark));
        }

        fn scene(&self) -> Scene<'_> {
            Scene {
                maze: &self.maze,
                marks: &self.marks,
                polygons: &self.polygons,
                shapes: &self.polygons,
                centres: &self.centres,
                thin: None,
                scheme: &self.scheme,
                dress: &self.dress,
                detail: Detail::Full,
                density: 1.0,
                run: &self.run,
                glide: None,
                sides: &self.sides,
                halo: &self.halo,
                size: vec2(5.0, 1.0),
                cell_size: 1.0,
                seam: Seam::of(&self.maze, &self.polygons),
                view: Viewport {
                    scale: 20.0,
                    offset: Vec2::ZERO,
                },
                area: Rect::from_min_size(Pos2::ZERO, Vec2::splat(600.0)),
                floor: None,
                dim: 0.0,
                walls_only: false,
                text: None,
            }
        }

        /// How `effect` alone shows a cell at `seconds` on both clocks.
        fn look(&self, effect: ArgEffect, seconds: f32, cell: usize) -> (Option<Color32>, f32, f32) {
            let light = Light {
                cell: self.maze.factory().at(0, 0).unwrap(),
                time: seconds,
                motion: seconds,
                accent: Color32::RED,
                trail: None,
                background: Color32::BLACK,
                finale: None,
                fade: 1.0,
                breath: 1.0,
            };
            let effects = EffectOptions::from_args(&[effect], 1.0);
            let scene = self.scene();
            scene.run_look(cell, &scene.lit(&effects, light, None))
        }
    }

    const PLAIN: (Option<Color32>, f32, f32) = (None, 1.0, 0.0);
    const VISITING: Mark = Mark::Visiting(Rank::MAX);

    #[test]
    fn trail_and_pop_show_a_cell_just_reached_and_then_let_go() {
        let mut parts = Parts::new();
        parts.mark(10.0, 1, VISITING);
        let (glow, scale, _) = parts.look(ArgEffect::Trail, 10.05, 1);
        assert!(glow.is_some_and(|glow| glow != parts.scene().fill_of(1)) && scale == 1.0, "{glow:?} {scale}");
        let (colour, scale, _) = parts.look(ArgEffect::Pop, 10.05, 1);
        assert!(colour.is_none() && scale < 1.0, "{scale}");
        for effect in [ArgEffect::Trail, ArgEffect::Pop] {
            assert_eq!(parts.look(effect, 10.05, 2), PLAIN, "a cell not reached");
            assert_eq!(parts.look(effect, 20.0, 1), PLAIN, "long after");
        }
    }

    #[test]
    fn reveal_backtrack_and_beacon_change_the_cells_they_name() {
        let mut parts = Parts::new();
        parts.mark(1.0, 0, VISITING);
        parts.mark(1.0, 1, Mark::Traversed);
        parts.halo.shown = vec![0.0, 0.0, 0.0, 1.0, 0.0];
        let changed = |effect| {
            (0..5)
                .filter(|&cell| parts.look(effect, 9.0, cell).0.is_some())
                .collect::<Vec<_>>()
        };
        assert_eq!(changed(ArgEffect::Reveal), [2, 3, 4]);
        assert_eq!(changed(ArgEffect::Backtrack), [1]);
        assert_eq!(changed(ArgEffect::Beacon), [3]);
    }

    #[test]
    fn a_frontier_door_shows_once_the_frontier_is_worked_out() {
        let mut parts = Parts::new();
        parts.mark(1.0, 0, Mark::Traversed);
        parts.mark(1.0, 1, Mark::Traversed);
        assert_eq!(parts.look(ArgEffect::Frontier, 1.4, 1), PLAIN);
        parts.run.refresh_frontier(&parts.maze, &parts.marks);
        // It breathes, so look over a while.
        let door = |cell| {
            (0..20)
                .map(|step| parts.look(ArgEffect::Frontier, 1.0 + step as f32 * 0.1, cell).2)
                .fold(0.0, f32::max)
        };
        assert!(door(1) > 0.0);
        assert_eq!((door(0), door(2)), (0.0, 0.0));
    }

    #[test]
    fn the_flow_band_travels_its_route_only() {
        let mut parts = Parts::new();
        let seam = Seam::of(&parts.maze, &parts.polygons);
        parts.run.set_flow([0, 1, 2, 3].into_iter(), &parts.centres, &seam);
        let mut lit = [false; 5];
        for _ in 0..200 {
            parts.run.advance_flow(0.05, 10.0);
            for (cell, lit) in lit.iter_mut().enumerate() {
                *lit |= parts.look(ArgEffect::Flow, 1.0, cell).0.is_some();
            }
        }
        assert_eq!(lit, [true, true, true, true, false]);
    }

    #[test]
    fn a_settling_cell_is_halfway_between_its_colours_half_a_second_in() {
        let mut parts = Parts::new();
        let own = parts.scene().fill_of(0);
        parts.run.settle(vec![Color32::BLACK; 5], None);
        assert_eq!(parts.scene().fill_of(0), Color32::BLACK);
        let half = FADE_OUT_SECONDS / 2.0;
        let _ = parts.run.set_clocks(half, half);
        assert_eq!(parts.scene().fill_of(0), mix(Color32::BLACK, own, 0.5));
    }
}
