//! What the canvas keeps between frames, and the only ways to drop or patch it.

use super::*;
use crate::geometry::centres::{BRIDGE_INSET, StairMark, Stub, bridge_sides, seam_stubs, stair_marks};

/// A run of mesh indices or vertices: where it starts and how many.
pub(super) type Span = (u32, u32);

/// A mesh with a triangle fan per drawn cell, and where each cell's vertices are.
pub(super) struct Painted {
    pub(super) mesh: Mesh,
    /// The first vertex of each cell and how many it has; none for cells left out.
    pub(super) cells: Vec<Span>,
    /// The first index of each cell's triangles and how many there are.
    pub(super) triangles: Vec<Span>,
    /// Each cell's outline as laid out, boxed; nothing for a cell without one.
    pub(super) bounds: Vec<Rect>,
    /// The box around each row of cells.
    pub(super) rows: Vec<Rect>,
    /// The box around every drawn cell.
    pub(super) extent: Rect,
}

/// The thin walls in maze coordinates, as `Painted` keeps the cells.
pub(super) struct Bars {
    /// How thick, in maze units.
    pub(super) width: f32,
    pub(super) mesh: Mesh,
    pub(super) cells: Vec<Span>,
    pub(super) triangles: Vec<Span>,
}

/// The maze mesh on screen, for one view of one area.
pub(super) struct Shown {
    view: Viewport,
    area: Rect,
    mesh: Arc<Mesh>,
    /// Where each cell's vertices are in `mesh`, when only the cells in sight were drawn; the
    /// world's own places when every cell was.
    pub(super) cells: Option<Vec<Span>>,
}

impl Shown {
    pub(super) fn spot(&self, world: &Painted, index: usize) -> Span {
        self.cells.as_ref().map_or(world.cells[index], |cells| cells[index])
    }
}

/// The thin walls on screen, for one view of one area.
struct ShownWalls {
    view: Viewport,
    area: Rect,
    /// How thick, as asked for.
    width: f32,
    mesh: Arc<Mesh>,
}

/// The marks drawn over the maze, in maze coordinates, each made when first drawn.
#[derive(Default)]
struct Overlays {
    stubs: Option<Vec<Stub>>,
    stairs: Option<Vec<StairMark>>,
    bridges: Option<Vec<(Point, Point)>>,
}

/// The drawing kept between frames. What changes on the canvas is told to it by name, so that no
/// change has to know what is kept.
#[derive(Default)]
pub(super) struct MeshCache {
    /// The maze drawn in maze coordinates, kept until its cells come or go.
    world: Option<Painted>,
    /// The mesh last drawn, reused while nothing moves.
    mesh: Option<Shown>,
    /// The thin walls in maze coordinates, kept while they and their thickness stay.
    bars: Option<Bars>,
    /// The thin walls last drawn, reused while nothing moves.
    walls_mesh: Option<ShownWalls>,
    overlays: Overlays,
}

impl MeshCache {
    /// Another maze: nothing kept holds.
    pub(super) fn maze_changed(&mut self) {
        *self = Self::default();
    }

    /// A cell comes or goes, or the cells change shape.
    pub(super) fn cells_changed(&mut self) {
        self.world = None;
        self.mesh = None;
    }

    /// A cell opens or closes, which decides the passages the overlays mark.
    pub(super) fn ground_changed(&mut self) {
        self.overlays = Overlays::default();
    }

    /// The thin walls move, or change colour.
    pub(super) fn walls_changed(&mut self) {
        self.bars = None;
        self.walls_mesh = None;
    }

    /// Recolours `cells`, each as `fill` says, in the meshes already built.
    pub(super) fn recolour(&mut self, cells: impl IntoIterator<Item = usize>, fill: impl Fn(usize) -> Coat) {
        let Some(world) = &mut self.world else { return };
        for index in cells {
            let fill = fill(index);
            paint(&mut world.mesh, world.cells[index], &fill);
            if let Some(shown) = &mut self.mesh {
                let spot = shown.spot(world, index);
                paint(Arc::make_mut(&mut shown.mesh), spot, &fill);
            }
        }
    }

    /// Recolours all `count` cells; the screen mesh is made again from the recoloured one.
    pub(super) fn recolour_all(&mut self, count: usize, fill: impl Fn(usize) -> Coat) {
        self.mesh = None;
        self.recolour(0..count, fill);
    }

    /// The maze drawn in maze coordinates, once a frame has been.
    pub(super) fn world(&self) -> Option<&Painted> {
        self.world.as_ref()
    }

    /// The mesh last drawn.
    pub(super) fn shown(&self) -> Option<&Shown> {
        self.mesh.as_ref()
    }

    /// The maze on screen: the last mesh while neither `view` nor `area` changes, else what
    /// `place` makes of the maze in maze coordinates, which `build` draws if none is kept.
    pub(super) fn mesh(
        &mut self,
        view: Viewport,
        area: Rect,
        build: impl FnOnce() -> Painted,
        place: impl FnOnce(&Painted) -> (Mesh, Option<Vec<Span>>),
    ) -> Arc<Mesh> {
        if let Some(shown) = &self.mesh
            && shown.view == view
            && shown.area == area
        {
            return shown.mesh.clone();
        }
        let (mesh, cells) = place(self.world.get_or_insert_with(build));
        let mesh = Arc::new(mesh);
        self.mesh = Some(Shown {
            view,
            area,
            mesh: mesh.clone(),
            cells,
        });
        mesh
    }

    /// The thin walls on screen, as [`Self::mesh`] keeps the cells: `width` thick as asked for and
    /// `thick` in maze units. `place` moves the bars that `build` draws; before the maze itself is
    /// drawn, `plain` draws the walls alone.
    pub(super) fn walls(
        &mut self,
        (view, area): (Viewport, Rect),
        (width, thick): (f32, f32),
        build: impl FnOnce() -> Bars,
        place: impl FnOnce(&Bars, &Painted) -> Mesh,
        plain: impl FnOnce() -> Mesh,
    ) -> Arc<Mesh> {
        if let Some(shown) = &self.walls_mesh
            && shown.view == view
            && shown.area == area
            && shown.width == width
        {
            return shown.mesh.clone();
        }
        let mesh = Arc::new(match &self.world {
            Some(world) => {
                self.bars.take_if(|bars| bars.width != thick);
                place(self.bars.get_or_insert_with(build), world)
            }
            None => plain(),
        });
        self.walls_mesh = Some(ShownWalls {
            view,
            area,
            width,
            mesh: mesh.clone(),
        });
        mesh
    }

    /// The bars marking the passages of `maze` across its joined edges, from the cells' `polygons`.
    pub(super) fn stubs(&mut self, maze: &Maze, polygons: &[Vec<Point>]) -> &[Stub] {
        self.overlays.stubs.get_or_insert_with(|| seam_stubs(maze, polygons))
    }

    /// The marks at the ends of the stairs of `maze`, from the cells' `polygons`.
    pub(super) fn stairs(&mut self, maze: &Maze, polygons: &[Vec<Point>]) -> &[StairMark] {
        self.overlays.stairs.get_or_insert_with(|| stair_marks(maze, polygons))
    }

    /// The sides of the bridges of `maze` that face their tunnels, from the cells' `polygons`.
    pub(super) fn bridges(&mut self, maze: &Maze, polygons: &[Vec<Point>]) -> &[(Point, Point)] {
        self.overlays
            .bridges
            .get_or_insert_with(|| bridge_sides(maze, polygons, BRIDGE_INSET))
    }
}

/// Colours the vertices `start..start + count`.
fn paint(mesh: &mut Mesh, (start, count): Span, fill: &Coat) {
    for (corner, vertex) in mesh.vertices[start as usize..(start + count) as usize].iter_mut().enumerate() {
        vertex.color = fill.at(corner);
    }
}

/// What a cell is coloured with: one colour, or one for each corner while its colour crosses it.
pub(super) enum Coat {
    Plain(Color32),
    Corners(Vec<Color32>),
}

impl Coat {
    pub(super) fn at(&self, corner: usize) -> Color32 {
        match self {
            Self::Plain(fill) => *fill,
            Self::Corners(fills) => fills.get(corner).copied().unwrap_or_default(),
        }
    }
}
