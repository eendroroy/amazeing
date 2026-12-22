//! Drawing on the grid by hand: painting cells and terrain by stroke, and undo and redo.

use super::*;

impl Session {
    /// Lets a blank grid be drawn on by hand instead of generated.
    pub(in crate::gui) fn draw_by_hand(&mut self) {
        if self.draft && !self.is_running() {
            self.clear_selection();
            self.draft = false;
            self.unsaved = true;
            self.editor.edited = true;
        }
    }

    /// Opens or blocks a cell of a finished maze. Cells outside the maze stay outside.
    pub(in crate::gui) fn paint(&mut self, (row, col): (usize, usize), value: i8, terrain: Terrain) {
        let old = self.canvas.maze().data[row][col];
        let old_terrain = self.canvas.maze().terrain(row, col);
        let terrain = if value == OPEN { terrain } else { Terrain::Plain };
        if self.draft || self.is_running() || (old, old_terrain) == (value, terrain) || old == VOID {
            return;
        }
        // A blocked cell can no longer be an end.
        let dropped = value != OPEN && self.drop_pick((row, col));
        // The first change removes any route or trace, which no longer fits.
        if !self.editor.stroke_open || dropped {
            self.stop();
        }
        if !self.editor.stroke_open {
            self.editor.redo.clear();
            self.editor.undo.push(vec![]);
            self.editor.stroke_open = true;
        }
        if let Some(stroke) = self.editor.undo.last_mut() {
            stroke.push(((row, col), old, old_terrain));
        }
        self.canvas.set_cell((row, col), value);
        self.canvas.set_terrain((row, col), terrain);
        self.stats = None;
        self.difficulty = None;
        self.seed = None;
        self.recipe = None;
        self.unsaved = true;
        self.editor.edited = true;
    }

    /// Removes a cell from the picks. Returns whether it was one.
    pub(super) fn drop_pick(&mut self, (row, col): (usize, usize)) -> bool {
        let here = |node: &Node| (node.row, node.col) == (row, col);
        let before = (self.selection.sources.len(), self.selection.destination);
        self.selection.sources.retain(|node| !here(node));
        self.selection.destination = self.selection.destination.filter(|node| !here(node));
        before != (self.selection.sources.len(), self.selection.destination)
    }

    pub(in crate::gui) fn end_stroke(&mut self) {
        self.editor.stroke_open = false;
    }

    /// Takes back the open stroke, leaving nothing to redo.
    pub(in crate::gui) fn cancel_stroke(&mut self) {
        if self.editor.stroke_open
            && let Some(stroke) = self.editor.undo.pop()
        {
            self.restore(stroke);
        }
        self.editor.stroke_open = false;
    }

    pub(in crate::gui) fn can_undo(&self) -> bool {
        !self.editor.undo.is_empty() && !self.is_running()
    }

    pub(in crate::gui) fn can_redo(&self) -> bool {
        !self.editor.redo.is_empty() && !self.is_running()
    }

    pub(in crate::gui) fn undo(&mut self) {
        if self.can_undo()
            && let Some(stroke) = self.editor.undo.pop()
        {
            let back = self.restore(stroke);
            self.editor.redo.push(back);
        }
    }

    pub(in crate::gui) fn redo(&mut self) {
        if self.can_redo()
            && let Some(stroke) = self.editor.redo.pop()
        {
            let back = self.restore(stroke);
            self.editor.undo.push(back);
        }
    }

    /// Puts back the cells of a stroke, returning what would undo that.
    pub(super) fn restore(&mut self, stroke: Vec<Before>) -> Vec<Before> {
        self.editor.stroke_open = false;
        let mut back = vec![];
        for (cell, value, terrain) in stroke.into_iter().rev() {
            let (row, col) = cell;
            back.push((cell, self.canvas.maze().data[row][col], self.canvas.maze().terrain(row, col)));
            if value != OPEN {
                self.drop_pick(cell);
            }
            self.canvas.set_cell(cell, value);
            self.canvas.set_terrain(cell, terrain);
        }
        self.stop();
        self.stats = None;
        self.difficulty = None;
        self.recipe = None;
        self.unsaved = true;
        self.editor.edited = true;
        back
    }

    /// Repaints the maze with only the picked cells marked.
    pub(super) fn redraw(&mut self) {
        self.canvas.reset_colors();
        self.canvas.apply(&self.selection.marks());
    }
}
