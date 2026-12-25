//! Changing marks, terrain, colours and cells, and repainting what changed.

use super::*;
use crate::geometry::walls::touching;
use crate::maze::living;

impl Canvas {
    pub(in crate::gui) fn reset_colors(&mut self) {
        self.marks.fill(None);
        self.run.forget();
        self.repaint_all();
        self.refresh_walls(0..self.polygons.len());
    }

    pub(in crate::gui) fn set_scheme(&mut self, scheme: &ColorScheme) {
        self.run.clear_transitions();
        self.scheme = scheme.clone();
        self.dress = Dress::new(scheme);
        self.repaint_all();
        self.cache.walls_changed();
    }

    /// Whether a run has marked any cell, or a build just finished.
    pub(in crate::gui) fn is_marked(&self) -> bool {
        self.run.has_left() || self.marks.iter().any(Option::is_some)
    }

    /// The mark on one cell, if any.
    pub(in crate::gui) fn mark_of(&self, node: Node) -> Option<Mark> {
        self.marks[node.row * self.maze.cols() + node.col]
    }

    #[cfg(test)]
    pub(in crate::gui) fn marks(&self) -> &[Option<Mark>] {
        &self.marks
    }

    /// The one cell a step of a build that makes `changes` opens, if the step before opened the one beside it, and the
    /// way from there. A step that opens more, or one elsewhere, joins it to nothing that can be told.
    fn entered(&mut self, changes: impl Iterator<Item = (usize, Option<Mark>)>) -> Option<(usize, Point)> {
        if !self.run.sweeps {
            return None;
        }
        let shut = |mark: Option<Mark>| matches!(mark, None | Some(Mark::Block));
        let mut opened = changes
            .filter(|&(index, new)| shut(self.marks[index]) && !shut(new) && !self.is_open(index))
            .map(|(index, _)| index);
        let cell = opened.next()?;
        let alone = opened.all(|other| other == cell);
        let last = std::mem::replace(&mut self.run.opened, alone.then_some(cell)).filter(|_| alone)?;
        Some((cell, self.way_in(last, cell)?))
    }

    /// The way from the cell `from` into the cell `to`, of length 1, if the two share an edge a step crosses and are
    /// drawn side by side: not over a joined edge, a tunnel or stairs.
    fn way_in(&self, from: usize, to: usize) -> Option<Point> {
        let (a, b) = (self.centres[from], self.centres[to]);
        let apart = (b.0 - a.0, b.1 - a.1);
        let length = apart.0.hypot(apart.1);
        let near = (self.seam.distance(a, b) - length).abs() < 0.01 * length;
        (near && touching(&self.maze, to).contains(&from)).then_some((apart.0 / length, apart.1 / length))
    }

    /// Whether the maze itself has a passage at the cell `index`, whatever its mark.
    fn is_open(&self, index: usize) -> bool {
        self.maze.data[index / self.maze.cols()][index % self.maze.cols()] == OPEN
    }

    /// Change the mark immediately. A second change during a fade starts from the colour
    /// currently on screen, so a whole batch in one frame has only one destination.
    fn replace_mark(&mut self, index: usize, new: Option<Mark>, way: Option<Point>) -> Option<Mark> {
        let old = self.marks[index];
        if old != new && self.run.transition_duration.is_some() {
            let previous = self.scene(Rect::ZERO).own_fill(index);
            self.marks[index] = new;
            let to = self.scene(Rect::ZERO).own_fill(index);
            self.run.transition(index, (old, new), (previous, to), way);
        } else {
            self.marks[index] = new;
        }
        old
    }

    /// Like [`Self::apply`], returning what changed so that it can be undone.
    pub(in crate::gui) fn apply_recorded(&mut self, marks: &[(Node, Mark)]) -> Vec<Change> {
        let cols = self.maze.cols();
        let entered = self.entered(marks.iter().map(|&(node, mark)| (node.row * cols + node.col, Some(mark))));
        let changes: Vec<Change> = marks
            .iter()
            .map(|&(node, mark)| {
                let index = node.row * cols + node.col;
                let way = entered.filter(|&(cell, _)| cell == index).map(|(_, way)| way);
                let old = self.replace_mark(index, Some(mark), way);
                self.note_change(index, old, Some(mark));
                (index, old, Some(mark))
            })
            .collect();
        self.repaint(changes.iter().map(|&(index, _, _)| index));
        self.refresh_walls(changes.iter().map(|&(index, _, _)| index));
        changes
    }

    /// Undoes recorded changes, or makes them again.
    pub(in crate::gui) fn replay(&mut self, changes: &[Change], backwards: bool) {
        if backwards {
            for &(index, old, _) in changes.iter().rev() {
                self.replace_mark(index, old, None);
            }
            self.run.step_back(changes.iter().map(|&(index, _, _)| index));
        } else {
            let entered = self.entered(changes.iter().map(|&(index, _, new)| (index, new)));
            for &(index, old, new) in changes {
                let way = entered.filter(|&(cell, _)| cell == index).map(|(_, way)| way);
                self.replace_mark(index, new, way);
                self.note_change(index, old, new);
            }
        }
        self.repaint(changes.iter().map(|&(index, _, _)| index));
        self.refresh_walls(changes.iter().map(|&(index, _, _)| index));
    }

    pub(in crate::gui) fn apply(&mut self, marks: &[(Node, Mark)]) {
        if marks.is_empty() {
            return;
        }
        let cols = self.maze.cols();
        for &(node, mark) in marks {
            let index = node.row * cols + node.col;
            let old = self.replace_mark(index, Some(mark), None);
            self.note_change(index, old, Some(mark));
        }
        self.repaint(marks.iter().map(|(node, _)| node.row * cols + node.col));
        self.refresh_walls(marks.iter().map(|(node, _)| node.row * cols + node.col));
    }

    /// Takes the marks off `nodes`, keeping what the effects remember.
    pub(in crate::gui) fn unmark(&mut self, nodes: &[Node]) {
        let cols = self.maze.cols();
        for node in nodes {
            let index = node.row * cols + node.col;
            let old = self.replace_mark(index, None, None);
            self.note_change(index, old, None);
        }
        self.repaint(nodes.iter().map(|node| node.row * cols + node.col));
        self.refresh_walls(nodes.iter().map(|node| node.row * cols + node.col));
    }

    /// Dims unmarked passages `dim` of the way toward the background, repainting them if it changed.
    pub(in crate::gui) fn set_dim(&mut self, dim: f32) {
        if self.dim != dim {
            self.dim = dim;
            self.repaint_all();
        }
    }

    /// Makes `changes` to the copy of the maze that is drawn, leaving the user's own as it is until
    /// [`take_back`](Self::take_back).
    pub(in crate::gui) fn change_copy(&mut self, changes: &[living::Change]) {
        if changes.is_empty() {
            return;
        }
        if self.own.is_none() {
            self.own = Some(self.maze.clone());
        }
        let cells: Vec<_> = changes
            .iter()
            .flat_map(|change| [(change.closed, BLOCK), (change.opened, OPEN)])
            .map(|(node, value)| ((node.row, node.col), value))
            .collect();
        self.put_walls(&cells);
    }

    /// Closes the open ones of `cells` in the copy that is drawn, and opens the others: undoes what changed them.
    pub(in crate::gui) fn turn_copy(&mut self, cells: &std::collections::HashSet<Node>) {
        if cells.is_empty() || !self.is_lent() {
            return;
        }
        let turned = |node: &Node| if self.maze[*node] == OPEN { BLOCK } else { OPEN };
        let cells: Vec<_> = cells.iter().map(|node| ((node.row, node.col), turned(node))).collect();
        self.put_walls(&cells);
    }

    /// Draws the user's maze again, in place of a changing copy of it.
    pub(in crate::gui) fn take_back(&mut self) {
        let Some(own) = self.own.take() else { return };
        let cells = |maze: &Maze| maze.data.iter().flatten().copied().collect::<Vec<i8>>();
        let cols = own.cols();
        let changed: Vec<_> = cells(&own)
            .into_iter()
            .zip(cells(&self.maze))
            .enumerate()
            .filter(|(_, (own, shown))| own != shown)
            .map(|(index, (own, _))| ((index / cols, index % cols), own))
            .collect();
        self.put_walls(&changed);
    }

    /// Opens passages and builds walls of the maze drawn, in order.
    fn put_walls(&mut self, cells: &[((usize, usize), i8)]) {
        let cols = self.maze.cols();
        for &((row, col), value) in cells {
            self.maze.data[row][col] = value;
            self.marks[row * cols + col] = None;
        }
        self.ground_changed();
        self.repaint(cells.iter().map(|((row, col), _)| row * cols + col));
        self.refresh_walls(cells.iter().map(|((row, col), _)| row * cols + col));
    }

    /// Forgets what was worked out from which cells are open: the overlays, and Beacon's halo until the next frame.
    fn ground_changed(&mut self) {
        self.cache.ground_changed();
        self.halo.shown.clear();
        self.run.forget_frontier();
    }

    /// Changes one cell of the maze itself.
    pub(in crate::gui) fn set_cell(&mut self, (row, col): (usize, usize), value: i8) {
        self.take_back();
        let drawn = |cell| matches!(cell, OPEN | BLOCK);
        let was_drawn = drawn(self.maze.data[row][col]);
        self.maze.data[row][col] = value;
        self.marks[row * self.maze.cols() + col] = None;
        self.ground_changed();
        if was_drawn == drawn(value) {
            self.repaint([row * self.maze.cols() + col]);
        } else {
            // The cell comes or goes, so the mesh is laid out again.
            self.cache.cells_changed();
        }
        self.refresh_walls([row * self.maze.cols() + col]);
    }

    /// Recolours the given cells of the meshes already built.
    pub(super) fn repaint(&mut self, cells: impl IntoIterator<Item = usize>) {
        self.recolour(|scene, cache| cache.recolour(cells, |index| scene.coat(index)));
    }

    pub(super) fn repaint_transitions(&mut self) {
        self.recolour(|scene, cache| cache.recolour(scene.run.changing_cells(), |index| scene.coat(index)));
    }

    /// Recolours every cell; the screen mesh is made again from the recoloured one.
    pub(super) fn repaint_all(&mut self) {
        self.recolour(|scene, cache| cache.recolour_all(scene.marks.len(), |index| scene.coat(index)));
    }

    /// Lets `recolour` change the colours in the meshes kept, and the walls with them where they show the marks.
    fn recolour(&mut self, recolour: impl FnOnce(&Scene, &mut MeshCache)) {
        if self.walls_only {
            self.cache.walls_changed();
        }
        self.with_cache(Rect::ZERO, recolour);
    }

    pub(in crate::gui) fn set_terrain(&mut self, (row, col): (usize, usize), terrain: Terrain) {
        self.take_back();
        self.maze.set_terrain(row, col, terrain);
        self.repaint([row * self.maze.cols() + col]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maze::{UnitShape, Wrap};

    const SECONDS: f32 = 0.2;

    /// A blank canvas of `side` by `side` cells of `shape`, with cells enough points wide for colours to cross them.
    fn blank(shape: UnitShape, side: usize, wrap: Wrap) -> Canvas {
        let mut maze = Maze::new(shape, side, side, BLOCK);
        maze.set_wrap(wrap);
        let mut canvas = Canvas::new(maze, &ColorScheme::default());
        canvas.view.scale = 24.0 / canvas.cell_size;
        canvas.set_transitions(Some(SECONDS), Along::default(), true);
        canvas.drawn();
        canvas
    }

    impl Canvas {
        fn drawn(&mut self) -> Arc<Mesh> {
            let area = Rect::from_min_size(Pos2::ZERO, Vec2::splat(4000.0));
            self.with_cache(area, |scene, cache| scene.mesh(cache))
        }

        /// Carves cells as a step of a watched build does.
        fn carve(&mut self, cells: &[usize]) -> Vec<Change> {
            let cols = self.maze.cols();
            let node = |&cell: &usize| self.node(cell / cols, cell % cols).unwrap();
            let marks: Vec<_> = cells.iter().map(|cell| (node(cell), Mark::Visiting(Rank::MAX))).collect();
            self.apply_recorded(&marks)
        }

        /// The colours of a cell's corners on screen, and how far each lies from the middle of the cell `from`.
        fn corners_from(&mut self, cell: usize, from: usize) -> Vec<(f32, Color32)> {
            let mesh = self.drawn();
            let (start, count) = self.cache.world().unwrap().cells[cell];
            let (origin, scale) = (self.view.offset, self.view.scale);
            mesh.vertices[start as usize..(start + count) as usize]
                .iter()
                .map(|vertex| {
                    let at = (vertex.pos.to_vec2() - origin) / scale;
                    (distance_to(self.centres[from], (at.x, at.y)), vertex.color)
                })
                .collect()
        }

        fn is_even(&mut self, cell: usize) -> bool {
            let corners = self.corners_from(cell, cell);
            corners.iter().all(|&(_, paint)| paint == corners[0].1)
        }
    }

    fn distance_to(a: Point, b: Point) -> f32 {
        (a.0 - b.0).hypot(a.1 - b.1)
    }

    /// How far `paint` is from `to`, over all channels.
    fn off(paint: Color32, to: Color32) -> u32 {
        let pairs = paint.to_array().into_iter().zip(to.to_array());
        pairs.map(|(a, b)| u32::from(a.abs_diff(b))).sum()
    }

    #[test]
    fn a_cell_opened_beside_the_last_takes_its_colour_from_the_side_they_share() {
        for shape in [UnitShape::Square, UnitShape::Hexagon] {
            for thin in [false, true] {
                let mut canvas = blank(shape, 7, Wrap::None);
                canvas.set_thin(thin);
                for to in canvas.maze.grid().neighbours(24) {
                    let mut canvas = blank(shape, 7, Wrap::None);
                    canvas.set_thin(thin);
                    canvas.carve(&[24]);
                    canvas.set_clock(SECONDS);
                    canvas.carve(&[to]);
                    canvas.set_clock(SECONDS * 1.5);
                    let own = canvas.scene(Rect::ZERO).own_fill(to);
                    let mut corners = canvas.corners_from(to, 24);
                    corners.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let (near, far) = (corners[0].1, corners[corners.len() - 1].1);
                    assert!(off(near, own) + 60 < off(far, own), "{shape} {thin} {to}: {near:?} {far:?} {own:?}");
                    canvas.set_clock(SECONDS * 2.0);
                    assert!(canvas.corners_from(to, 24).iter().all(|&(_, paint)| paint == own), "it ends the same");
                    assert!(!canvas.transitioning());
                }
            }
        }
    }

    #[test]
    fn what_joins_nothing_that_can_be_told_blends_evenly() {
        let halfway = |canvas: &mut Canvas, cell: usize, name: &str| {
            assert!(canvas.transitioning(), "{name}");
            let half = canvas.run.motion() + SECONDS / 2.0;
            canvas.set_clock(half);
            assert!(canvas.is_even(cell), "{name}");
        };
        let mut canvas = blank(UnitShape::Square, 7, Wrap::None);
        canvas.carve(&[24]);
        halfway(&mut canvas, 24, "the first cell");
        canvas.carve(&[40]);
        halfway(&mut canvas, 40, "a cell elsewhere");
        canvas.carve(&[41, 33]);
        halfway(&mut canvas, 41, "one of two");
        canvas.carve(&[42]);
        halfway(&mut canvas, 42, "after a step that opened two");

        let mut canvas = blank(UnitShape::Square, 6, Wrap::Both);
        canvas.carve(&[12]);
        canvas.carve(&[17]);
        halfway(&mut canvas, 17, "over a joined edge");

        let mut canvas = blank(UnitShape::Square, 7, Wrap::None);
        canvas.carve(&[24]);
        let changes = canvas.carve(&[25]);
        canvas.set_clock(SECONDS);
        canvas.replay(&changes, true);
        halfway(&mut canvas, 25, "a step back");
        canvas.replay(&changes, false);
        halfway(&mut canvas, 25, "and on again");

        let mut canvas = blank(UnitShape::Square, 7, Wrap::None);
        canvas.view.scale = 4.0 / canvas.cell_size;
        canvas.carve(&[24]);
        canvas.carve(&[25]);
        halfway(&mut canvas, 25, "a tiny cell");

        let mut canvas = blank(UnitShape::Square, 7, Wrap::None);
        canvas.set_transitions(Some(SECONDS), Along::default(), false);
        canvas.carve(&[24]);
        canvas.carve(&[25]);
        halfway(&mut canvas, 25, "a solve, a race or Calm");
    }

    #[test]
    fn a_floor_up_joins_nothing_on_the_floor_below() {
        let mut maze =
            Maze::new(UnitShape::Square, crate::maze::floors::stacked_rows(UnitShape::Square, 5, 2), 5, BLOCK);
        maze.set_floors(2);
        assert_eq!(maze.floors(), 2);
        let mut canvas = Canvas::new(maze, &ColorScheme::default());
        canvas.set_transitions(Some(SECONDS), Along::default(), true);
        let cells = canvas.centres.len();
        // The row between the floors is no cell of either.
        let on_a_floor = |cell: &usize| (0..2).any(|floor| canvas.maze.floor_rows(floor).contains(&(cell / 5)));
        let cells: Vec<usize> = (0..cells).filter(on_a_floor).collect();
        for (&from, &to) in cells.iter().flat_map(|from| cells.iter().map(move |to| (from, to))) {
            if let Some(way) = canvas.way_in(from, to) {
                assert!((way.0.hypot(way.1) - 1.0).abs() < 1e-3);
                let floor = |cell: usize| canvas.maze.floor_of(canvas.node(cell / 5, cell % 5).unwrap());
                assert_eq!(floor(from), floor(to), "{from} {to}");
            }
        }
    }

    #[test]
    fn a_change_halfway_goes_on_from_what_is_on_screen() {
        let mut canvas = blank(UnitShape::Square, 7, Wrap::None);
        canvas.carve(&[24]);
        canvas.carve(&[25]);
        canvas.set_clock(SECONDS / 2.0);
        let before = canvas.corners_from(25, 24);
        // The build goes on: the same colour but for a shade, and the fade goes on too.
        let node = canvas.node(3, 4).unwrap();
        canvas.apply_recorded(&[(node, Mark::Visiting(Rank::MAX - 1))]);
        let goes_on = canvas.corners_from(25, 24);
        assert!(before.iter().zip(&goes_on).all(|(a, b)| off(a.1, b.1) <= 12), "{before:?} {goes_on:?}");
        assert!(!canvas.is_even(25));
        // It goes back: another colour, from what is there.
        canvas.apply_recorded(&[(node, Mark::Open)]);
        let turned = canvas.corners_from(25, 24);
        assert!(goes_on.iter().zip(&turned).all(|(a, b)| off(a.1, b.1) <= 40), "{goes_on:?} {turned:?}");
        canvas.set_clock(SECONDS * 1.5);
        assert!(canvas.is_even(25) && !canvas.transitioning());
    }

    #[test]
    fn thin_walls_stand_as_they_do_without_the_colour_crossing() {
        let walls = |sweeps| {
            let mut canvas = blank(UnitShape::Hexagon, 7, Wrap::None);
            canvas.set_thin(true);
            canvas.set_transitions(Some(SECONDS), Along::default(), sweeps);
            canvas.carve(&[24]);
            canvas.carve(&[25]);
            canvas.set_clock(SECONDS / 2.0);
            canvas.scene(Rect::ZERO).build_walls(0.2, None, None)
        };
        let (even, crossing) = (walls(false), walls(true));
        assert!(!even.vertices.is_empty());
        assert_eq!(even.vertices, crossing.vertices);
    }
}
