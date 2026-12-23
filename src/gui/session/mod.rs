//! What the window is working on: the maze, the picked cells and any run in progress.
//! Holds no widgets, so it can be tested without a window.

use super::text;
use crate::cli::ColorScheme;
use crate::engine::{
    Difficulty, GenerateOptions, Generation, Heat, LiveSolve, Mark, MazeStats, Outcome, Progress, Selection,
    SolveOptions, SolveReport, Solving, apply_mask, blank_maze, farthest_from, generate_maze, heat, maze_stats, rate,
    solve_report,
};
use crate::file::{dump_maze_to_file, write_bytes};
use crate::gui::canvas::{Canvas, Pin};
use crate::gui::history::History;
use crate::gui::lighting::Finale;
use crate::maze::{Maze, Node, OPEN, Terrain, UnitShape, VOID};
use crate::micromouse;
use std::path::{Path, PathBuf};
use std::time::Duration;
use web_time::Instant;

mod build;
mod edit;
mod run;
mod solve;

/// How long one frame may spend taking steps. A run is worked out as it is shown, so this keeps
/// the window responsive when steps are slow.
pub(super) const FRAME_BUDGET: Duration = Duration::from_millis(12);

/// A cell, its value and its terrain as they were before being painted.
type Before = ((usize, usize), i8, Terrain);

pub(super) enum Run {
    Idle,
    Generating(Generation),
    Solving(Solving),
}

/// Hand edits of the maze, to take back and do again.
#[derive(Default)]
pub(super) struct Editor {
    /// Earlier values of the cells changed by each paint stroke.
    undo: Vec<Vec<Before>>,
    /// Strokes taken back, to be done again.
    redo: Vec<Vec<Before>>,
    /// Whether the last undo entry is still being painted.
    stroke_open: bool,
    /// Whether the maze holds drawing by hand that is not saved.
    pub(super) edited: bool,
}

/// A run being shown, or the results of the last one.
pub(super) struct RunView {
    pub(super) run: Run,
    /// The route following the selection, when no animation is shown.
    live: LiveSolve,
    /// The maze as it was before an animated generation.
    before_run: Option<Maze>,
    /// Fraction of a trace step carried between frames.
    budget: f32,
    pub(super) steps: usize,
    /// Steps asked for while paused and not yet taken.
    owed: usize,
    /// The shown steps of the run in progress.
    history: History,
    /// Statistics of the shown solve.
    pub(super) report: Option<SolveReport>,
    /// Heatmap levels of the shown solve.
    pub(super) heat: Heat,
    /// Reports of the solvers being compared; cleared with the route.
    pub(super) compared: Vec<(super::forms::Contender, SolveReport)>,
    /// The route the last watched solve found; cleared with the route.
    solved: Vec<Node>,
    /// The band crossing the maze because a watched run just ended; cleared with the route.
    pub(super) finale: Option<Finale>,
    /// How long the watched run has been going, in seconds, pauses left out.
    pub(super) watched: f32,
}

impl Default for RunView {
    fn default() -> Self {
        Self {
            run: Run::Idle,
            live: LiveSolve::default(),
            before_run: None,
            budget: 0.0,
            steps: 0,
            owed: 0,
            history: History::default(),
            report: None,
            heat: vec![],
            compared: vec![],
            solved: vec![],
            finale: None,
            watched: 0.0,
        }
    }
}

pub(super) struct Session {
    pub(super) canvas: Canvas,
    /// The file the maze was loaded from or last saved to.
    path: Option<PathBuf>,
    selection: Selection,
    /// Whether the goal was chosen by the app rather than picked, so a new maze may choose again.
    auto_goal: bool,
    /// Whether the start was chosen by the app, likewise.
    auto_start: bool,
    /// A blank grid waiting to be generated.
    draft: bool,
    /// Whether the maze differs from the file at `path`.
    unsaved: bool,
    pub(super) editor: Editor,
    pub(super) view: RunView,
    /// Cached statistics of the maze; cleared when it changes.
    stats: Option<MazeStats>,
    /// The cached rating of the walk between the ends it was worked out for; cleared when the maze changes.
    difficulty: Option<((Node, Node), Option<Difficulty>)>,
    /// The seed that made the maze; none for a maze opened, drawn or changed by hand.
    pub(super) seed: Option<u32>,
    /// How the maze was made, to make it again for a GIF; none once it is changed by hand.
    pub(super) recipe: Option<Recipe>,
    pub(super) message: Option<String>,
}

/// What the rest of the window reads of a session; it changes them only through the session's own fns.
impl Session {
    /// The file the maze was loaded from or last saved to.
    pub(super) fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    pub(super) fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Whether the goal was chosen by the app rather than picked.
    pub(super) fn auto_goal(&self) -> bool {
        self.auto_goal
    }

    /// Whether the start was chosen by the app rather than picked.
    pub(super) fn auto_start(&self) -> bool {
        self.auto_start
    }

    /// A blank grid waiting to be generated.
    pub(super) fn draft(&self) -> bool {
        self.draft
    }

    /// Whether the maze differs from the file it came from.
    pub(super) fn unsaved(&self) -> bool {
        self.unsaved
    }

    /// Picks both ends of a route at once, as the user's own choice.
    pub(super) fn pick_ends(&mut self, start: Node, goal: Node) {
        self.selection = Selection {
            sources: vec![start],
            destination: Some(goal),
        };
        self.auto_goal = false;
        self.auto_start = false;
    }

    #[cfg(test)]
    pub(super) fn mark_unsaved(&mut self) {
        self.unsaved = true;
    }

    #[cfg(test)]
    pub(super) fn set_draft(&mut self, draft: bool) {
        self.draft = draft;
    }
}

/// What a generation started from: the blank grid, the picks and the settings, seed included.
#[derive(Clone)]
pub(super) struct Recipe {
    pub(super) blank: Maze,
    pub(super) selection: Selection,
    pub(super) options: GenerateOptions,
    /// The maze code that makes it again; none for a grid with an outline or drawn walls.
    pub(super) code: Option<String>,
}

impl Session {
    fn new(canvas: Canvas, path: Option<PathBuf>, draft: bool) -> Self {
        Self {
            canvas,
            path,
            selection: Selection::default(),
            auto_goal: false,
            auto_start: false,
            draft,
            unsaved: false,
            editor: Editor::default(),
            view: RunView::default(),
            stats: None,
            difficulty: None,
            seed: None,
            recipe: None,
            message: None,
        }
    }

    /// Shows a maze read from `path`, with the ends picked that its file names.
    pub(super) fn open(path: PathBuf, maze: Maze, scheme: &ColorScheme) -> Self {
        Self::with_ends(maze, Some(path), scheme)
    }

    /// Shows a maze made whole, saved nowhere yet, with the ends picked that it names.
    pub(super) fn made(maze: Maze, scheme: &ColorScheme) -> Self {
        let mut session = Self::with_ends(maze, None, scheme);
        session.unsaved = true;
        session
    }

    fn with_ends(maze: Maze, path: Option<PathBuf>, scheme: &ColorScheme) -> Self {
        let ends = maze.ends.clone();
        let mut session = Self::new(Canvas::new(maze, scheme), path, false);
        if let Some(ends) = ends
            && let Some(&goal) = ends.goals.first()
            && let (Some(start), Some(goal)) =
                (session.canvas.node(ends.start.0, ends.start.1), session.canvas.node(goal.0, goal.1))
        {
            session.pick_ends(start, goal);
            // The user picked neither, so a new grid need not keep them.
            (session.auto_start, session.auto_goal) = (true, true);
        }
        session
    }

    #[cfg(test)]
    pub(super) fn blank(shape: UnitShape, rows: usize, cols: usize, scheme: &ColorScheme) -> Self {
        Self::new(Canvas::new(blank_maze(shape, rows, cols, 1.0), scheme), None, true)
    }

    /// A blank grid whose edges join as `wrap` says; a flat one as [`Session::blank`], without what `symmetry` trims.
    pub(super) fn wrapped(
        shape: UnitShape,
        rows: usize,
        cols: usize,
        wrap: crate::maze::Wrap,
        floors: usize,
        symmetry: crate::engine::Symmetry,
        scheme: &ColorScheme,
    ) -> Result<Self, crate::engine::GridError> {
        let mut maze = crate::engine::stacked_blank(shape, rows, cols, wrap, floors, 1.0)?;
        symmetry.trim(&mut maze);
        Ok(Self::new(Canvas::new(maze, scheme), None, true))
    }

    /// A blank grid cut to the outline in `mask`.
    pub(super) fn masked(
        shape: UnitShape,
        rows: usize,
        cols: usize,
        mask: &image::RgbaImage,
        scheme: &ColorScheme,
    ) -> Result<Self, crate::engine::GridError> {
        let mut maze = blank_maze(shape, rows, cols, 1.0);
        let dropped = apply_mask(&mut maze, mask)?;
        let mut session = Self::new(Canvas::new(maze, scheme), None, true);
        if dropped > 0 {
            session.message = Some(text::mask_parts_dropped(dropped));
        }
        Ok(session)
    }

    /// What to draw over the maze at a size that shows at any zoom: the ends.
    pub(super) fn pins(&self) -> Vec<(Node, Pin)> {
        let mut pins: Vec<_> = self.selection.sources.iter().map(|&node| (node, Pin::Start)).collect();
        pins.extend(self.selection.destination.map(|node| (node, Pin::Goal)));
        pins
    }

    pub(super) fn is_running(&self) -> bool {
        match &self.view.run {
            Run::Idle => false,
            Run::Generating(run) => run.is_running(),
            Run::Solving(run) => run.is_running(),
        }
    }

    /// Whether a solve is being watched, paused or not.
    pub(super) fn is_solving(&self) -> bool {
        matches!(&self.view.run, Run::Solving(run) if run.is_running())
    }

    /// Whether a watched build is going, playing or paused. A build drawn at once ends in the frame it starts.
    pub(super) fn build_watched(&self) -> bool {
        matches!(&self.view.run, Run::Generating(run) if run.is_running())
    }

    pub(super) fn is_paused(&self) -> bool {
        match &self.view.run {
            Run::Idle => false,
            Run::Generating(run) => run.is_paused(),
            Run::Solving(run) => run.is_paused(),
        }
    }

    /// Whether another frame is needed without waiting for input.
    pub(super) fn is_busy(&self) -> bool {
        let searching = match &self.view.run {
            Run::Solving(run) => run.is_searching(),
            _ => self.view.live.is_searching(),
        };
        searching || self.is_running() && (!self.is_paused() || self.view.owed > 0)
    }

    /// Cells in the route currently shown without animation.
    #[cfg(test)]
    pub(super) fn path_len(&self) -> usize {
        self.view.live.path_len()
    }

    /// The route the flow band travels along: the one shown without animation, or else the one
    /// the last watched solve found; empty when there is none.
    pub(super) fn flow_route(&self) -> &[Node] {
        let live = self.view.live.path();
        if live.is_empty() { &self.view.solved } else { live }
    }

    /// Hands the canvas the route the flow band travels along.
    /// Sets the route the flow band travels along. Returns whether it changed.
    pub(super) fn follow_route(&mut self) -> bool {
        let live = self.view.live.path();
        let route = if live.is_empty() { &self.view.solved } else { live };
        self.canvas.set_flow(route)
    }

    /// The route currently shown without animation; empty when there is none.
    pub(super) fn route(&self) -> &[Node] {
        self.view.live.path()
    }

    /// While a solve shows its landmarks getting ready: which one, of how many.
    pub(super) fn preparing(&self) -> Option<(u8, u8)> {
        match &self.view.run {
            Run::Solving(run) if run.is_running() => run.preparing(),
            _ => None,
        }
    }

    /// Steps of the watched run's search, leaving out those that showed landmarks getting ready.
    pub(super) fn search_steps(&self) -> usize {
        match &self.view.run {
            Run::Solving(run) => self.view.steps.saturating_sub(run.asides()),
            _ => self.view.steps,
        }
    }

    /// The cell that visual effects should centre on.
    pub(super) fn focus(&self) -> Option<Node> {
        match &self.view.run {
            Run::Idle => None,
            Run::Generating(run) => run.focus(),
            Run::Solving(run) => run.focus(),
        }
    }

    pub(super) fn clear_selection(&mut self) {
        self.selection = Selection::default();
        self.auto_goal = false;
        self.auto_start = false;
        self.stop();
    }

    /// Writes the maze, as a micromouse map under that extension.
    pub(super) fn save(&mut self, path: &Path) -> Result<(), super::storage::SaveError> {
        use super::storage::SaveError;
        let maze = self.canvas.maze();
        let written = if micromouse::is_map_path(path) {
            let map = micromouse::map_text(maze).ok_or(SaveError::NotMicromouse)?;
            write_bytes(path, map.as_bytes())
        } else {
            dump_maze_to_file(path, maze)
        };
        written.map_err(|error| SaveError::save(path, &error))?;
        self.path = Some(path.to_owned());
        self.unsaved = false;
        self.editor.edited = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
