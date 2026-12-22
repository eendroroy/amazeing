//! Changing marks, terrain, colours and cells, and repainting what changed.

use super::*;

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

    /// Changes one cell of the maze itself.
    pub(in crate::gui) fn set_cell(&mut self, (row, col): (usize, usize), value: i8) {
        let drawn = |cell| matches!(cell, OPEN | BLOCK);
        let was_drawn = drawn(self.maze.data[row][col]);
        self.maze.data[row][col] = value;
        self.marks[row * self.maze.cols() + col] = None;
        self.cache.ground_changed();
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
        self.maze.set_terrain(row, col, terrain);
        self.repaint([row * self.maze.cols() + col]);
    }
}
