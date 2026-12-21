//! What each cell shows: its mark, terrain and fill, and repainting cells when they change.

use super::*;

impl Canvas {
    pub(in crate::gui) fn reset_colors(&mut self) {
        self.marks.fill(None);
        self.forget_run();
        self.repaint_all();
        self.refresh_walls(0..self.polygons.len());
    }

    pub(in crate::gui) fn set_scheme(&mut self, scheme: &ColorScheme) {
        self.scheme = scheme.clone();
        self.repaint_all();
        self.walls_mesh = None;
        self.bars = None;
    }

    /// Whether a run has marked any cell, or a build just finished.
    pub(in crate::gui) fn is_marked(&self) -> bool {
        self.left.is_some() || self.marks.iter().any(Option::is_some)
    }

    /// The mark on one cell, if any.
    pub(in crate::gui) fn mark_of(&self, node: Node) -> Option<Mark> {
        self.marks[node.row * self.maze.cols() + node.col]
    }

    #[cfg(test)]
    pub(in crate::gui) fn marks(&self) -> &[Option<Mark>] {
        &self.marks
    }

    /// Like [`Self::apply`], returning what changed so that it can be undone.
    pub(in crate::gui) fn apply_recorded(&mut self, marks: &[(Node, Mark)]) -> Vec<Change> {
        let cols = self.maze.cols();
        let changes: Vec<Change> = marks
            .iter()
            .map(|&(node, mark)| {
                let index = node.row * cols + node.col;
                let old = self.marks[index].replace(mark);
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
            changes.iter().rev().for_each(|&(index, old, _)| self.marks[index] = old);
            changes.iter().for_each(|&(index, _, _)| {
                (self.reached[index], self.born[index]) = (f32::NEG_INFINITY, f32::NEG_INFINITY)
            });
            self.frontier = None;
            self.pulses.clear();
        } else {
            for &(index, old, new) in changes {
                self.marks[index] = new;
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
            let old = self.marks[index].replace(mark);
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
            let old = self.marks[index].take();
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
        if was_drawn == drawn(value) {
            self.repaint([row * self.maze.cols() + col]);
        } else {
            // The cell comes or goes, so the mesh is laid out again.
            self.world = None;
            self.mesh = None;
        }
        self.refresh_walls([row * self.maze.cols() + col]);
    }

    /// The colour of a cell, by its index.
    pub(super) fn fill_of(&self, index: usize) -> Color32 {
        let own = self.own_fill(index);
        match &self.settling {
            Some((before, start)) => mix(before[index], own, (self.motion - start) / FADE_OUT_SECONDS),
            None => own,
        }
    }

    /// Open ground's colour, dimmed as set.
    pub(super) fn ground(&self, row: usize, col: usize) -> Color32 {
        let ground = color(open_color(&self.scheme, self.maze.terrain(row, col)));
        if self.dim > 0.0 {
            mix(ground, color(self.scheme.color_bg), self.dim)
        } else {
            ground
        }
    }

    /// A cell's colour from its kind, terrain and mark.
    pub(super) fn own_fill(&self, index: usize) -> Color32 {
        let cols = self.maze.cols();
        let (row, col) = (index / cols, index % cols);
        let cell = self.maze.data[row][col];
        match self.marks[index] {
            // Thin walls leave everything but the passages to the background.
            _ if self.thin.is_some() && !self.passage(index) => color(self.scheme.color_bg),
            // Unmarked open ground shows its terrain, as does ground under a gliding snake.
            None | Some(Mark::Open) if cell == OPEN => self.ground(row, col),
            Some(Mark::SnakeHead | Mark::SnakeBody(_) | Mark::Food(_)) if cell == OPEN && self.glide.is_some() => {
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
                let ground = color(open_color(&self.scheme, self.maze.terrain(row, col)));
                mix(fill(&self.scheme, cell, Some(mark)), ground, f32::from(GROUND_SHOWS) / 255.0)
            }
            mark => fill(&self.scheme, cell, mark),
        }
    }

    #[cfg(test)]
    pub(super) fn fills(&self) -> Vec<Color32> {
        (0..self.marks.len()).map(|index| self.fill_of(index)).collect()
    }

    /// Recolours the given cells of the meshes already built.
    pub(super) fn repaint(&mut self, cells: impl IntoIterator<Item = usize>) {
        if self.walls_only {
            self.walls_mesh = None;
            self.bars = None;
        }
        let Some(mut world) = self.world.take() else {
            return;
        };
        let mut screen = self.mesh.take();
        for index in cells {
            let fill = self.surface_fill(index);
            world.paint(index, fill);
            if let Some(shown) = &mut screen {
                let spot = shown.spot(&world, index);
                paint(Arc::make_mut(&mut shown.mesh), spot, fill);
            }
        }
        self.world = Some(world);
        self.mesh = screen;
    }

    /// Recolours every cell; the screen mesh is made again from the recoloured one.
    pub(super) fn repaint_all(&mut self) {
        if self.walls_only {
            self.walls_mesh = None;
            self.bars = None;
        }
        self.mesh = None;
        if let Some(mut world) = self.world.take() {
            for index in 0..self.marks.len() {
                world.paint(index, self.surface_fill(index));
            }
            self.world = Some(world);
        }
    }

    pub(in crate::gui) fn set_terrain(&mut self, (row, col): (usize, usize), terrain: Terrain) {
        self.maze.set_terrain(row, col, terrain);
        self.repaint([row * self.maze.cols() + col]);
    }
}
