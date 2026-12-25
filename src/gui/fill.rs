//! **Fill the canvas**: rows and columns in the canvas's proportions, asked for on Build, from the bar or with a key.

use super::*;

/// How much of the canvas may stay empty before the app points **Fill** out, as a share.
const MOST_EMPTY: f32 = 0.15;

/// Points **Fill** out, once per run of the app, when closing the settings leaves much of the canvas empty.
#[derive(Default)]
pub(super) struct Tip {
    /// Whether the settings showed at the last frame.
    open: bool,
    /// The canvas at the last frame, while it grows after they closed.
    growing: Option<egui::Vec2>,
    told: bool,
}

impl App {
    /// Why **Fill** is off, if it is.
    pub(super) fn fill_refusal(&self) -> Option<&'static str> {
        let session = self.session.as_ref();
        if self.view_locked() {
            Some(text::locked_recording())
        } else if self.tab != Tab::Build {
            Some(text::fill_needs_build())
        } else if self.build_watched() {
            Some(text::locked())
        } else if session.is_some_and(Session::is_running) {
            Some(text::run_in_progress())
        } else if session.is_some_and(|session| !session.draft()) && self.forms.shown_grid.is_none() {
            Some(text::fill_opened())
        } else {
            (!forms::can_fill(self.forms.create.shape)).then(text::fill_keeps_outline)
        }
    }

    /// The size that fills the canvas, and whether the maze shown has it already.
    fn filling_size(&self) -> Option<((usize, usize), bool)> {
        let create = &self.forms.create;
        let size = create.filling((create.rows, create.cols), self.snapshot.area.size())?;
        let shown = self.forms.shown_grid.as_ref();
        let full = shown.is_some_and(|shown| (shown.0, shown.1, shown.2) == (create.shape, size.0, size.1));
        Some((size, full))
    }

    /// Lays the maze out to fill the canvas, or says why not. Hand drawing is not thrown away without asking.
    pub(super) fn fill_canvas(&mut self, ctx: &egui::Context) {
        if let Some(refusal) = self.fill_refusal() {
            reasons::say(ctx, refusal);
            return;
        }
        // Laying out the candidates takes a moment, so only when asked.
        let Some((size, full)) = self.filling_size() else { return };
        if full {
            self.fit();
            reasons::say(ctx, text::fill_full());
        } else {
            reasons::hush(ctx);
            self.request_unless_replaceable(ctx, Discard::Fill(size));
        }
    }

    /// Lays out a grid of this size, with the ends picked on the old one where their cells are still in it. A maze made
    /// on Build gives a new maze, and anything else a blank grid.
    pub(super) fn lay_out_to_fill(&mut self, (rows, cols): (usize, usize)) {
        let made = self.session.as_ref().is_some_and(|session| session.seed.is_some());
        let (starts, mut goal) = self.own_picks();
        // A method that heads for the goal cannot do without it.
        if self.forms.create.generator.needs_destination()
            && let Some(goal) = &mut goal
        {
            (goal.row, goal.col) = (goal.row.min(rows - 1), goal.col.min(cols - 1));
        }
        let before = (self.forms.create.rows, self.forms.create.cols);
        (self.forms.create.rows, self.forms.create.cols) = (rows, cols);
        if !self.new_grid_from(starts, goal) {
            (self.forms.create.rows, self.forms.create.cols) = before;
            return;
        }
        if made {
            self.generate_maze(false);
            // With the settings hidden, only the status can say why there is no maze.
            if self.session.as_ref().is_some_and(Session::draft) && self.prompts.error.is_none() {
                self.prompts.notice = self.build_refusal();
            }
        }
    }

    /// Points **Fill** out once the settings have closed, if the maze then leaves much of the canvas empty.
    pub(super) fn tell_of_fill(&mut self, ctx: &egui::Context) {
        // In Focus the settings are only hidden, and Fill has no button.
        if self.style.focus {
            return;
        }
        let open = self.page_shown().is_some();
        let closed = self.style.fill_tip.open && !open;
        self.style.fill_tip.open = open;
        if self.style.fill_tip.told {
            return;
        }
        if closed {
            self.style.fill_tip.growing = Some(egui::Vec2::ZERO);
        }
        let Some(before) = self.style.fill_tip.growing.take_if(|_| !open) else {
            return;
        };
        let area = self.snapshot.area.size();
        if area != before {
            self.style.fill_tip.growing = Some(area);
            ctx.request_repaint();
            return;
        }
        // A video keeps its own margin.
        let off = self.recorder.on || self.fill_refusal().is_some();
        if off || !self.leaves_room(area) {
            return;
        }
        self.style.fill_tip.told = true;
        reasons::say(ctx, &self.fill_tip());
    }

    /// How to fill the canvas here: with a key, or for a finger where the bar has it.
    pub(super) fn fill_tip(&self) -> String {
        if !self.style.touch {
            text::fill_tip().to_owned()
        } else if !self.style.fit_folded {
            text::fill_tip_touch().to_owned()
        } else if self.style.layout == Layout::Portrait {
            text::fill_tip_menu(text::menu())
        } else {
            text::fill_tip_menu(text::more())
        }
    }

    /// Whether the maze, fitted, leaves much of the canvas empty.
    fn leaves_room(&self, area: egui::Vec2) -> bool {
        self.session.as_ref().is_some_and(|session| {
            let maze = session.canvas.extent();
            let share = (maze.x / maze.y) / (area.x / area.y);
            share.min(share.recip()) < 1.0 - MOST_EMPTY
        })
    }
}
