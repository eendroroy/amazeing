//! Changing marks, terrain, colours and cells, and repainting what changed.

use super::*;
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

    /// Change the mark immediately. A second change during a fade starts from the colour
    /// currently on screen, so a whole batch in one frame has only one destination.
    fn replace_mark(&mut self, index: usize, new: Option<Mark>) -> Option<Mark> {
        let old = self.marks[index];
        if old != new && self.run.transition_duration.is_some() {
            let previous = self.scene(Rect::ZERO).own_fill(index);
            self.marks[index] = new;
            let to = self.scene(Rect::ZERO).own_fill(index);
            self.run.transition(index, old, new, previous, to);
        } else {
            self.marks[index] = new;
        }
        old
    }

    /// Like [`Self::apply`], returning what changed so that it can be undone.
    pub(in crate::gui) fn apply_recorded(&mut self, marks: &[(Node, Mark)]) -> Vec<Change> {
        let cols = self.maze.cols();
        let changes: Vec<Change> = marks
            .iter()
            .map(|&(node, mark)| {
                let index = node.row * cols + node.col;
                let old = self.replace_mark(index, Some(mark));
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
                self.replace_mark(index, old);
            }
            self.run.step_back(changes.iter().map(|&(index, _, _)| index));
        } else {
            for &(index, old, new) in changes {
                self.replace_mark(index, new);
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
            let old = self.replace_mark(index, Some(mark));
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
            let old = self.replace_mark(index, None);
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
        self.halo.0.clear();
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
        self.recolour(|scene, cache| cache.recolour(cells, |index| scene.surface_fill(index)));
    }

    pub(super) fn repaint_transitions(&mut self) {
        self.recolour(|scene, cache| cache.recolour(scene.run.changing_cells(), |index| scene.surface_fill(index)));
    }

    /// Recolours every cell; the screen mesh is made again from the recoloured one.
    pub(super) fn repaint_all(&mut self) {
        self.recolour(|scene, cache| cache.recolour_all(scene.marks.len(), |index| scene.surface_fill(index)));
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
