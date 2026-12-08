//! What the window is working on: the maze, the picked cells and any run in progress.
//! Holds no widgets, so it can be tested without a window.

use crate::cli::ColorScheme;
use crate::engine::DEFAULT_WEIGHT;
use crate::engine::{
    GenerateOptions, Generation, Heat, LiveSolve, Mark, MazeStats, Outcome, Play, Progress, Selection, SolveOptions,
    SolveReport, SolverKind, Solving, apply_mask, blank_maze, farthest_from, generate_maze, heat, maze_stats,
    place_chaser, place_keys, solve_maze, solve_report, tour, visible,
};
use crate::file::dump_maze_to_file;
use crate::gui::canvas::{Canvas, Pin};
use crate::gui::history::History;
use crate::maze::heuristics::Heuristic;
use crate::maze::{Maze, Node, OPEN, Rank, Terrain, UnitShape, VOID};
use std::path::{Path, PathBuf};
use std::time::Duration;
use web_time::Instant;

/// How long one frame may spend taking steps. A run is worked out as it is shown, so this keeps
/// the window responsive when steps are slow.
pub(super) const FRAME_BUDGET: Duration = Duration::from_millis(12);

/// Time added to a walk for each time the chaser reaches the walker.
pub(super) const CATCH_PENALTY: Duration = Duration::from_secs(10);

/// What a walk is made harder with.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Modes {
    /// Keys to collect before the destination counts.
    pub(super) keys: usize,
    /// The solver of an enemy that follows the walker.
    pub(super) chaser: Option<SolverKind>,
    /// The solver walking against the player, and its cells per second.
    pub(super) rival: Option<(SolverKind, u32)>,
}

/// The walk of the rival solver.
struct Rival {
    way: Vec<Node>,
    pace: u32,
    at: usize,
}

impl Rival {
    fn arrived(&self) -> bool {
        self.at + 1 >= self.way.len()
    }
}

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
        }
    }
}

/// A walk by hand and what makes it harder.
#[derive(Default)]
pub(super) struct PlayState {
    /// A walk by hand between the picked cells.
    pub(super) play: Option<Play>,
    /// When the walk began and, once it reached the goal, how long it took.
    pub(super) clock: Option<(Instant, Option<Duration>)>,
    pub(super) modes: Modes,
    /// Where the walker has been.
    trail: Vec<Node>,
    rival: Option<Rival>,
    /// How many steps around the walker can be seen; none shows the whole maze.
    fog: Option<usize>,
    /// The code of this maze and the ends it is meant to be played between.
    pub(super) challenge: Option<(String, Node, Node)>,
}

pub(super) struct Session {
    pub(super) canvas: Canvas,
    /// The file the maze was loaded from or last saved to.
    pub(super) path: Option<PathBuf>,
    pub(super) selection: Selection,
    /// Whether the goal was chosen by the app rather than picked, so a new maze may choose again.
    pub(super) auto_goal: bool,
    /// A blank grid waiting to be generated.
    pub(super) draft: bool,
    /// Whether the maze differs from the file at `path`.
    pub(super) unsaved: bool,
    pub(super) editor: Editor,
    pub(super) view: RunView,
    pub(super) game: PlayState,
    /// Cached statistics of the maze; cleared when it changes.
    stats: Option<MazeStats>,
    pub(super) message: Option<String>,
}

impl Session {
    fn new(canvas: Canvas, path: Option<PathBuf>, draft: bool) -> Self {
        Self {
            canvas,
            path,
            selection: Selection::default(),
            auto_goal: false,
            draft,
            unsaved: false,
            editor: Editor::default(),
            view: RunView::default(),
            game: PlayState::default(),
            stats: None,
            message: None,
        }
    }

    pub(super) fn open(path: PathBuf, maze: Maze, scheme: &ColorScheme) -> Self {
        Self::new(Canvas::new(maze, scheme), Some(path), false)
    }

    pub(super) fn blank(shape: UnitShape, rows: usize, cols: usize, scheme: &ColorScheme) -> Self {
        Self::new(Canvas::new(blank_maze(shape, rows, cols, 1.0), scheme), None, true)
    }

    /// A blank grid cut to the outline in `mask`.
    pub(super) fn masked(
        shape: UnitShape,
        rows: usize,
        cols: usize,
        mask: &image::RgbaImage,
        scheme: &ColorScheme,
    ) -> Result<Self, String> {
        let mut maze = blank_maze(shape, rows, cols, 1.0);
        let dropped = apply_mask(&mut maze, mask)?;
        let mut session = Self::new(Canvas::new(maze, scheme), None, true);
        if dropped > 0 {
            session.message = Some(format!("Left out {dropped} unconnected part(s) of the mask."));
        }
        Ok(session)
    }

    /// Starts walking from the source towards the destination.
    pub(super) fn start_play(&mut self) {
        let Some((source, destination)) = self.selection.endpoints() else {
            return;
        };
        if self.draft {
            return;
        }
        self.stop();
        let maze = &self.canvas.maze;
        let mut play = Play::new(source, destination);
        // The same maze and ends always get the same keys and chaser.
        let place = |node: Node| (node.row * maze.cols() + node.col) as u32;
        let seed = place(source).wrapping_mul(31).wrapping_add(place(destination));
        play.keys = place_keys(maze, source, destination, self.game.modes.keys, seed);
        play.chaser = self
            .game
            .modes
            .chaser
            .and_then(|solver| place_chaser(maze, solver, source, destination, seed));
        if let Some((solver, pace)) = self.game.modes.rival {
            match tour(maze, solver, source, &play.keys, destination) {
                Some(way) => self.game.rival = Some(Rival { way, pace, at: 0 }),
                None => {
                    self.message = Some(format!("{solver} finds no way through this maze."));
                    return;
                }
            }
        }
        self.game.play = Some(play);
        self.game.clock = Some((Instant::now(), None));
        self.draw_play();
    }

    /// Whether the clock of a walk is still going.
    pub(super) fn walking(&self) -> bool {
        self.game.play.is_some() && self.game.clock.is_some_and(|(_, taken)| taken.is_none())
    }

    /// Moves the rival to where it is `seconds` into the walk.
    pub(super) fn rival_after(&mut self, seconds: f64) {
        if !self.walking() {
            return;
        }
        let Some(rival) = &mut self.game.rival else { return };
        let at = ((seconds * f64::from(rival.pace)) as usize).min(rival.way.len().saturating_sub(1));
        if at == rival.at {
            return;
        }
        rival.at = at;
        if rival.arrived() {
            self.message = Some("The solver arrived first. Finish if you like.".to_owned());
        }
        self.draw_play();
    }

    /// What to draw over the maze at a size that shows at any zoom: the ends and, in a walk, the
    /// keys, the rival, the chaser and the walker, in that order.
    pub(super) fn pins(&self) -> Vec<(Node, Pin)> {
        let mut pins: Vec<_> = self.selection.sources.iter().map(|&node| (node, Pin::Start)).collect();
        pins.extend(self.selection.destination.map(|node| (node, Pin::Goal)));
        if let Some(play) = &self.game.play {
            pins.extend(play.keys.iter().map(|&node| (node, Pin::Key)));
            let rival = self.game.rival.as_ref().and_then(|r| r.way.get(r.at));
            pins.extend(rival.map(|&node| (node, Pin::Rival)));
            pins.extend(play.chaser.map(|chaser| (chaser.position, Pin::Chaser)));
            pins.push((play.position, Pin::Walker));
        }
        pins
    }

    /// Colours the walk as it stands.
    fn draw_play(&mut self) {
        let Some(play) = &self.game.play else { return };
        let mut marks = self.selection.marks();
        marks.extend(self.game.trail.iter().map(|&node| (node, Mark::Traversed)));
        marks.extend(play.keys.iter().map(|&node| (node, Mark::Key)));
        marks.extend(
            self.game
                .rival
                .as_ref()
                .and_then(|r| r.way.get(r.at))
                .map(|&node| (node, Mark::Rival)),
        );
        marks.extend(play.chaser.map(|chaser| (chaser.position, Mark::Enemy)));
        marks.push((play.position, Mark::Visiting(Rank::MAX)));
        self.canvas.reset_colors();
        self.canvas.apply(&marks);
        self.show_fog();
    }

    /// A maze that came with its own ends, ready to be played.
    pub(super) fn challenge(maze: Maze, code: String, start: Node, goal: Node, scheme: &ColorScheme) -> Self {
        let mut session = Self::new(Canvas::new(maze, scheme), None, false);
        session.game.challenge = Some((code, start, goal));
        session.unsaved = true;
        session.pick_challenge_ends();
        session
    }

    pub(super) fn pick_challenge_ends(&mut self) {
        let Some((_, start, goal)) = &self.game.challenge else { return };
        self.selection = Selection {
            sources: vec![*start],
            destination: Some(*goal),
        };
        self.stop();
    }

    /// The code, if the picked ends are the ones it gives.
    pub(super) fn challenged(&self) -> Option<&str> {
        let (code, start, goal) = self.game.challenge.as_ref()?;
        (self.selection.endpoints() == Some((*start, *goal))).then_some(code)
    }

    /// Lets a blank grid be drawn on by hand instead of generated.
    pub(super) fn draw_by_hand(&mut self) {
        if self.draft && !self.is_running() {
            self.clear_selection();
            self.draft = false;
            self.unsaved = true;
            self.editor.edited = true;
        }
    }

    pub(super) fn set_fog(&mut self, radius: Option<usize>) {
        if self.game.fog != radius {
            self.game.fog = radius;
            self.show_fog();
        }
    }

    /// Hides what the walker cannot see. The whole maze returns at the goal.
    fn show_fog(&mut self) {
        // A shared maze is hidden before the walk too, so it cannot be studied off the clock.
        let waiting = self.challenged().and(self.selection.source());
        let eye = match &self.game.play {
            Some(play) => (!play.is_won()).then_some(play.position),
            None => waiting,
        };
        let seen = eye
            .zip(self.game.fog)
            .map(|(cell, radius)| visible(&self.canvas.maze, cell, radius));
        self.canvas.set_fog(seen);
    }

    /// Moves the walker onto a neighbouring open cell.
    pub(super) fn play_to(&mut self, (row, col): (usize, usize)) {
        let Some(to) = self.canvas.node(row, col) else { return };
        let Some(play) = &mut self.game.play else { return };
        let before = play.caught;
        let Some(left) = play.step(&self.canvas.maze, to) else { return };
        let (won, moves, cost) = (play.is_won(), play.moves, play.cost);
        let locked = to == play.destination && !play.keys.is_empty();
        let keys = play.keys.len();
        let caught = play.caught > before;
        self.game.trail.push(left);
        self.draw_play();
        if locked {
            self.message = Some(format!("Locked: {keys} keys left."));
        }
        if caught {
            self.message = Some("Caught! 10 s added; the chaser is back in its lair.".to_owned());
        }
        if won {
            self.finish_play(moves, cost);
        }
    }

    /// Stops the clock, shows the best route and says how the walk compares with it.
    fn finish_play(&mut self, moves: usize, cost: u32) {
        self.stop_clock();
        let beaten = self.game.rival.as_ref().map(Rival::arrived);
        let caught = self.game.play.as_ref().map_or(0, |play| play.caught);
        let maze = &self.canvas.maze;
        let Some((source, destination)) = self.selection.endpoints() else {
            return;
        };
        let route = |solver| {
            let options = SolveOptions {
                solver,
                heuristic: Heuristic::Dijkstra,
                weight: DEFAULT_WEIGHT,
                all_paths: false,
                max_paths: 0,
                heatmap: None,
            };
            solve_maze(maze, source, destination, &options)
        };
        let shortest = route(SolverKind::Bfs);
        // Every route includes both ends, so moves are one fewer than cells.
        let best = shortest.len().saturating_sub(1);
        let (shown, message) = if maze.has_terrain() {
            // On costly ground the cheapest route wins, however long it is.
            let cheapest = route(SolverKind::AStar);
            let least: u32 = cheapest.iter().skip(1).map(|n| maze.terrain(n.row, n.col).cost()).sum();
            (cheapest, format!("Reached at a cost of {cost}; the cheapest route costs {least}."))
        } else {
            (shortest, format!("Reached in {moves} moves; the shortest takes {best}."))
        };
        let marks: Vec<_> = shown
            .iter()
            .filter(|node| !self.selection.is_pinned(**node))
            .map(|&node| (node, Mark::Path))
            .collect();
        self.canvas.apply(&marks);
        let mut message = match beaten {
            Some(true) => format!("{message} The solver was there first."),
            Some(false) => format!("{message} You beat the solver."),
            None => message,
        };
        if caught > 0 {
            message += &format!(" Caught {caught} times.");
        }
        self.message = Some(message);
    }

    fn stop_clock(&mut self) {
        if let Some((started, taken)) = &mut self.game.clock {
            let caught = self.game.play.as_ref().map_or(0, |play| play.caught);
            *taken = Some(started.elapsed() + CATCH_PENALTY * caught as u32);
        }
    }

    /// Moves towards the neighbour lying closest to the direction `(x, y)` on screen.
    pub(super) fn play_towards(&mut self, (x, y): (f32, f32)) {
        let Some(play) = &self.game.play else { return };
        let maze = &self.canvas.maze;
        let from = self.canvas.centre_of(play.position);
        let best = play
            .position
            .neighbours_open_iter(maze, &maze.unit_shape)
            .map(|node| {
                let to = self.canvas.centre_of(node);
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                ((dx * x + dy * y) / dx.hypot(dy).max(f32::EPSILON), node)
            })
            // Cells more than about 70 degrees off are not "that way".
            .filter(|(alignment, _)| *alignment > 0.35)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, node)) = best {
            self.play_to((node.row, node.col));
        }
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

    /// The route currently shown without animation; empty when there is none.
    pub(super) fn route(&self) -> &[Node] {
        self.view.live.path()
    }

    pub(super) fn toggle_pause(&mut self) {
        match &mut self.view.run {
            Run::Idle => {}
            Run::Generating(run) => run.toggle_pause(),
            Run::Solving(run) => run.toggle_pause(),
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

    /// Advances a paused run by one step.
    pub(super) fn step(&mut self) {
        if self.is_running() && self.is_paused() {
            self.view.owed += 1;
        }
    }

    pub(super) fn can_step_back(&self) -> bool {
        self.is_running() && self.is_paused() && self.view.history.can_go_back()
    }

    /// Takes the latest step of a paused run off the screen. Going forward again shows it again.
    pub(super) fn step_back(&mut self) {
        if self.can_step_back() && self.view.history.back(&mut self.canvas) {
            self.view.steps -= 1;
            self.view.owed = 0;
        }
    }

    /// Statistics of the maze, once there is one.
    pub(super) fn maze_stats(&mut self) -> Option<MazeStats> {
        if self.draft {
            return None;
        }
        Some(*self.stats.get_or_insert_with(|| maze_stats(&self.canvas.maze)))
    }

    /// Records statistics and draws the heatmap for the picked ends.
    fn describe_solve(&mut self, options: SolveOptions) {
        let Some((source, destination)) = self.selection.endpoints() else {
            return;
        };
        let maze = &self.canvas.maze;
        self.view.report = Some(solve_report(maze, source, destination, &options));
        let Some(kind) = options.heatmap else { return };
        self.view.heat = heat(maze, source, destination, &options, kind);
        // The route and the picked cells stay on top.
        let route = self
            .view
            .report
            .as_ref()
            .map(|report| report.path.as_slice())
            .unwrap_or_default();
        let marks: Vec<_> = self
            .view
            .heat
            .iter()
            .filter(|(node, _)| !self.selection.is_pinned(*node) && !route.contains(node))
            .map(|&(node, level)| (node, Mark::Heat(level)))
            .collect();
        self.canvas.apply(&marks);
    }

    pub(super) fn can_undo(&self) -> bool {
        !self.editor.undo.is_empty() && !self.is_running()
    }

    /// Opens or blocks a cell of a finished maze. Cells outside the maze stay outside.
    pub(super) fn paint(&mut self, (row, col): (usize, usize), value: i8, terrain: Terrain) {
        let old = self.canvas.maze.data[row][col];
        let old_terrain = self.canvas.maze.terrain(row, col);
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
        self.game.challenge = None;
        self.unsaved = true;
        self.editor.edited = true;
    }

    /// Removes a cell from the picks. Returns whether it was one.
    fn drop_pick(&mut self, (row, col): (usize, usize)) -> bool {
        let here = |node: &Node| (node.row, node.col) == (row, col);
        let before = (self.selection.sources.len(), self.selection.destination);
        self.selection.sources.retain(|node| !here(node));
        self.selection.destination = self.selection.destination.filter(|node| !here(node));
        before != (self.selection.sources.len(), self.selection.destination)
    }

    pub(super) fn end_stroke(&mut self) {
        self.editor.stroke_open = false;
    }

    pub(super) fn can_redo(&self) -> bool {
        !self.editor.redo.is_empty() && !self.is_running()
    }

    pub(super) fn undo(&mut self) {
        if self.can_undo()
            && let Some(stroke) = self.editor.undo.pop()
        {
            let back = self.restore(stroke);
            self.editor.redo.push(back);
        }
    }

    pub(super) fn redo(&mut self) {
        if self.can_redo()
            && let Some(stroke) = self.editor.redo.pop()
        {
            let back = self.restore(stroke);
            self.editor.undo.push(back);
        }
    }

    /// Puts back the cells of a stroke, returning what would undo that.
    fn restore(&mut self, stroke: Vec<Before>) -> Vec<Before> {
        self.editor.stroke_open = false;
        let mut back = vec![];
        for (cell, value, terrain) in stroke.into_iter().rev() {
            let (row, col) = cell;
            back.push((cell, self.canvas.maze.data[row][col], self.canvas.maze.terrain(row, col)));
            if value != OPEN {
                self.drop_pick(cell);
            }
            self.canvas.set_cell(cell, value);
            self.canvas.set_terrain(cell, terrain);
        }
        self.stop();
        self.stats = None;
        self.game.challenge = None;
        self.unsaved = true;
        self.editor.edited = true;
        back
    }

    /// Repaints the maze with only the picked cells marked.
    fn redraw(&mut self) {
        self.canvas.reset_colors();
        self.canvas.apply(&self.selection.marks());
    }

    /// Stops any run and removes its traces and routes, keeping the picked cells.
    pub(super) fn stop(&mut self) {
        if let Some(maze) = self.view.before_run.take()
            && self.is_running()
        {
            self.canvas.set_maze(maze);
        }
        self.view.run = Run::Idle;
        self.view.live = LiveSolve::default();
        self.view.steps = 0;
        self.view.budget = 0.0;
        self.view.owed = 0;
        self.view.history.clear();
        self.view.report = None;
        self.view.compared.clear();
        self.view.heat.clear();
        self.game.play = None;
        self.game.clock = None;
        self.game.trail.clear();
        self.game.rival = None;
        self.canvas.set_fog(None);
        self.message = None;
        self.redraw();
        self.show_fog();
    }

    pub(super) fn clear_selection(&mut self) {
        self.selection = Selection::default();
        self.auto_goal = false;
        self.stop();
    }

    /// Picks a cell as a starting point for generation. Only blank grids accept these.
    pub(super) fn pick_for_generation(&mut self, (row, col): (usize, usize), as_destination: bool) {
        if !self.draft || self.is_running() {
            return;
        }
        let Some(node) = self.canvas.node(row, col) else { return };
        self.selection.pick_for_generation(node, self.canvas.maze[node], as_destination);
        self.auto_goal &= !as_destination;
        self.redraw();
    }

    /// Picks an end of the route, and shows the route once both are chosen.
    pub(super) fn pick_for_solving(&mut self, (row, col): (usize, usize), as_destination: bool, options: SolveOptions) {
        if self.draft || self.is_running() {
            return;
        }
        let Some(node) = self.canvas.node(row, col) else { return };
        if self
            .selection
            .pick_for_solving(node, self.canvas.maze[node], as_destination)
            .is_empty()
        {
            return;
        }
        self.auto_goal &= !as_destination;
        self.solve(options);
    }

    /// Shows the route between the picked cells at once.
    pub(super) fn solve(&mut self, options: SolveOptions) {
        if self.draft {
            return;
        }
        self.stop();
        if self.selection.endpoints().is_none() {
            return;
        }
        let marks = self.view.live.solve(&self.canvas.maze, &self.selection, options);
        self.canvas.apply(&marks);
        if self.view.live.path_len() == 0 {
            self.message = Some("No path found.".to_owned());
        }
        self.describe_solve(options);
    }

    pub(super) fn animate_solve(&mut self, options: SolveOptions) {
        if self.draft {
            return;
        }
        self.stop();
        let mut run = Solving::default();
        if run.start(self.canvas.maze.clone(), &self.selection, options) {
            self.view.run = Run::Solving(run);
        }
    }

    pub(super) fn generate(&mut self, options: GenerateOptions) {
        let sources = self.selection.sources.len();
        if !self.draft
            || self.is_running()
            || !options.can_start(&self.selection)
            || options.generator.refusal(&self.canvas.maze, sources).is_some()
        {
            return;
        }
        let mut maze = self.canvas.maze.clone();
        let outcome = generate_maze(&mut maze, &self.selection.sources, self.selection.destination, &options);
        self.finish_generation(maze, outcome);
    }

    pub(super) fn animate_generate(&mut self, options: GenerateOptions) {
        if !self.draft || self.is_running() {
            return;
        }
        let mut run = Generation::default();
        if run.start(self.canvas.maze.clone(), &self.selection, options) {
            self.view.before_run = Some(self.canvas.maze.clone());
            self.view.steps = 0;
            self.view.history.clear();
            self.message = None;
            self.view.run = Run::Generating(run);
        }
    }

    /// Shows a made maze, with the goal the engine kept its routes to and anything it could not do.
    fn finish_generation(&mut self, maze: Maze, outcome: Outcome) {
        let made_for = outcome.goal;
        self.canvas.set_maze(maze);
        self.stats = None;
        self.view.owed = 0;
        self.view.history.clear();
        // An end the maze could not reach stays a wall, and cannot be solved from.
        let maze = &self.canvas.maze;
        let starts = self.selection.sources.len();
        self.selection.sources.retain(|&node| maze[node] == OPEN);
        let start_dropped = self.selection.sources.len() < starts;
        // Without a goal of its own, the maze gets the cell farthest from the start.
        let picked = self.selection.destination;
        let goal_dropped = picked.is_some_and(|node| maze[node] != OPEN);
        let goal = picked
            .or(made_for)
            .filter(|&node| maze[node] == OPEN)
            .or_else(|| self.selection.source().and_then(|source| farthest_from(maze, source)));
        self.auto_goal = goal.is_some() && goal != picked;
        self.selection.destination = goal;
        let mut notes = outcome.notes;
        if start_dropped {
            notes.push("A start could not be opened, so it was dropped.".to_owned());
        }
        if goal_dropped {
            notes.push(if goal.is_some() {
                "The goal could not be opened, so the cell farthest from the start is the goal instead.".to_owned()
            } else {
                "The goal could not be opened, so it was dropped.".to_owned()
            });
        }
        self.message = (!notes.is_empty()).then(|| notes.join(" "));
        self.canvas.apply(&self.selection.marks());
        self.draft = false;
        self.unsaved = true;
        self.view.before_run = None;
    }

    /// Advances the run by `steps` trace steps, which may be a fraction, and collects results.
    pub(super) fn tick(&mut self, steps: f32, options: SolveOptions) {
        if self.is_running() && !self.is_paused() {
            self.view.budget += steps;
        }
        let whole = self.view.budget.floor() as usize;
        self.view.budget -= whole as f32;

        // A requested step runs the paused work for just that long.
        if self.view.owed > 0 && self.is_running() && self.is_paused() {
            let before = self.view.steps;
            self.toggle_pause();
            self.advance(self.view.owed, options);
            if self.is_running() {
                self.toggle_pause();
            }
            self.view.owed = self.view.owed.saturating_sub(self.view.steps - before);
            return;
        }
        self.advance(whole, options);
    }

    fn advance(&mut self, whole: usize, options: SolveOptions) {
        let mut solved = false;
        let started = Instant::now();

        match &mut self.view.run {
            Run::Idle => {
                if !self.draft {
                    let marks = self.view.live.poll_alternatives(&self.canvas.maze, &self.selection, options);
                    self.canvas.apply(&marks);
                    if let Some(summary) = self.view.live.take_summary() {
                        self.message = Some(summary);
                    }
                }
            }
            Run::Generating(run) => {
                if !run.is_running() {
                    return;
                }
                // One at a time, to count the steps that show something.
                for _ in 0..whole {
                    if self.view.history.forward(&mut self.canvas) {
                        self.view.steps += 1;
                        continue;
                    }
                    let (marks, progress) = run.poll(1, &self.selection);
                    if !marks.is_empty() {
                        self.view.steps += 1;
                        self.view.history.record(self.canvas.apply_recorded(&marks));
                    }
                    match progress {
                        Progress::Running if started.elapsed() >= FRAME_BUDGET => break,
                        Progress::Running => {}
                        Progress::Finished(made) => {
                            self.finish_generation(made.maze, made.outcome);
                            break;
                        }
                        Progress::Failed => {
                            self.message = Some("Generation stopped unexpectedly.".to_owned());
                            break;
                        }
                    }
                }
            }
            Run::Solving(run) => {
                self.canvas.apply(&run.poll_alternatives(&self.selection));
                if let Some(summary) = run.take_summary() {
                    self.message = Some(summary);
                }
                if !run.is_running() {
                    return;
                }
                for _ in 0..whole {
                    if self.view.history.forward(&mut self.canvas) {
                        self.view.steps += 1;
                        continue;
                    }
                    let (marks, progress) = run.poll(1, &self.canvas.maze, &self.selection, options);
                    if !marks.is_empty() {
                        self.view.steps += 1;
                        self.view.history.record(self.canvas.apply_recorded(&marks));
                    }
                    match progress {
                        Progress::Running if started.elapsed() >= FRAME_BUDGET => break,
                        Progress::Running => {}
                        Progress::Finished(path) => {
                            self.view.history.clear();
                            solved = true;
                            self.message = Some(if path.is_empty() {
                                "No path found.".to_owned()
                            } else {
                                format!("Path of {} cells.", path.len())
                            });
                            break;
                        }
                        Progress::Failed => {
                            self.message = Some("Solving stopped unexpectedly.".to_owned());
                            break;
                        }
                    }
                }
            }
        }
        if solved {
            self.describe_solve(options);
        }
    }

    pub(super) fn save(&mut self, path: &Path) -> Result<(), String> {
        dump_maze_to_file(path, &self.canvas.maze)
            .map_err(|error| format!("could not save '{}': {error}", path.display()))?;
        self.path = Some(path.to_owned());
        self.unsaved = false;
        self.editor.edited = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GeneratorKind, HeatKind};
    use crate::file::load_maze_from_file;
    use crate::maze::BLOCK;
    use crate::maze::node::WeightDirection;

    const SOLVE: SolveOptions = SolveOptions {
        solver: SolverKind::Bfs,
        heuristic: crate::maze::heuristics::Heuristic::Manhattan,
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 10,
        heatmap: None,
    };

    fn generate_options() -> GenerateOptions {
        GenerateOptions {
            generator: GeneratorKind::Dfs,
            heuristic: crate::maze::heuristics::Heuristic::Manhattan,
            jumble_factor: 0,
            weight_direction: WeightDirection::Forward,
            max_extra_cycles: 0,
            braid: 0,
            sparse: 0,
            terrain: 0,
            mix: 50,
            seed: 5,
            routes: Default::default(),
        }
    }

    fn draft() -> Session {
        let mut session = Session::blank(UnitShape::Square, 9, 9, &ColorScheme::default());
        session.pick_for_generation((4, 4), false);
        assert_eq!(session.selection.sources.len(), 1);
        session
    }

    fn open_cells(maze: &Maze) -> Vec<(usize, usize)> {
        (0..maze.rows())
            .flat_map(|r| (0..maze.cols()).map(move |c| (r, c)))
            .filter(|&(r, c)| maze.data[r][c] == OPEN)
            .collect()
    }

    /// Runs frames until nothing more will happen.
    fn finish(session: &mut Session) {
        while session.is_busy() {
            session.tick(64.0, SOLVE);
            std::thread::yield_now();
        }
    }

    /// Run with `cargo test --release -- --ignored --nocapture animated_solve_cost`.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn animated_solve_cost() {
        let mut session = Session::blank(UnitShape::Square, 201, 201, &ColorScheme::default());
        session.pick_for_generation((100, 100), false);
        session.generate(generate_options());
        for solver in [SolverKind::Dfs, SolverKind::Bfs] {
            let options = SolveOptions { solver, ..SOLVE };
            session.animate_solve(options);
            let started = Instant::now();
            while session.is_busy() {
                session.tick(1_000_000.0, options);
            }
            let ms = started.elapsed().as_secs_f64() * 1000.0;
            println!("{solver} watched on 201x201: {} steps in {ms:.0} ms", session.view.steps);
        }
    }

    #[test]
    fn loops_the_maze_has_no_room_for_are_reported_both_ways() {
        let options = GenerateOptions {
            max_extra_cycles: 10_000,
            ..generate_options()
        };
        let mut session = draft();
        session.generate(options);
        let message = session.message.clone().unwrap_or_default();
        assert!(message.starts_with("Added ") && message.contains("of 10000 extra loops"), "{message}");

        let mut session = draft();
        session.animate_generate(options);
        finish(&mut session);
        assert_eq!(session.message.as_deref(), Some(message.as_str()));
    }

    #[test]
    fn generate_then_solve_and_save() {
        let mut session = draft();
        session.pick_for_solving((4, 4), false, SOLVE);
        session.generate(generate_options());
        assert!(!session.draft && session.unsaved);

        let open = open_cells(&session.canvas.maze);
        session.clear_selection();
        session.pick_for_solving(open[0], false, SOLVE);
        assert_eq!(session.path_len(), 0);
        session.pick_for_solving(*open.last().unwrap(), true, SOLVE);
        assert!(session.path_len() > 1);

        session.animate_solve(SOLVE);
        assert!(session.is_running());
        finish(&mut session);
        assert!(session.view.steps > 0);
        assert!(session.message.as_deref().unwrap().starts_with("Path of"));

        let path = std::env::temp_dir().join(format!("amazeing-session-{}.maze", std::process::id()));
        session.save(&path).unwrap();
        assert!(!session.unsaved);
        assert_eq!(load_maze_from_file(&path).unwrap().data, session.canvas.maze.data);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn instant_and_animated_generation_agree_for_a_seed() {
        let mut instant = draft();
        instant.generate(generate_options());
        let mut animated = draft();
        animated.animate_generate(generate_options());
        finish(&mut animated);
        assert_eq!(instant.canvas.maze.data, animated.canvas.maze.data);
    }

    #[test]
    fn a_paused_run_steps_back_and_forward_over_what_it_showed() {
        for solving in [false, true] {
            let mut session = draft();
            if solving {
                session.pick_for_solving((4, 4), false, SOLVE);
                session.generate(generate_options());
                let open = open_cells(&session.canvas.maze);
                session.clear_selection();
                session.pick_for_solving(open[0], false, SOLVE);
                session.pick_for_solving(*open.last().unwrap(), true, SOLVE);
                session.animate_solve(SOLVE);
            } else {
                session.animate_generate(generate_options());
            }
            session.toggle_pause();
            assert!(!session.can_step_back());
            let mut shown = vec![session.canvas.marks().to_vec()];
            for _ in 0..4 {
                session.step();
                settle(&mut session);
                shown.push(session.canvas.marks().to_vec());
            }
            for taken in (0..4).rev() {
                session.step_back();
                assert_eq!(session.view.steps, taken);
                assert_eq!(session.canvas.marks(), shown[taken], "solving {solving} step {taken}");
            }
            assert!(!session.can_step_back());
            // Two of the old steps again, then on past them.
            for (taken, marks) in shown.iter().enumerate().skip(1) {
                session.step();
                settle(&mut session);
                assert_eq!((session.view.steps, session.canvas.marks()), (taken, marks.as_slice()));
            }
            session.step();
            settle(&mut session);
            assert_eq!(session.view.steps, 5);
            session.stop();
            assert!(!session.can_step_back());
        }
    }

    /// Waits for owed steps to be taken.
    fn settle(session: &mut Session) {
        while session.is_busy() {
            session.tick(0.0, SOLVE);
            std::thread::yield_now();
        }
    }

    #[test]
    fn a_paused_run_advances_one_step_at_a_time() {
        let mut session = draft();
        session.step();
        session.animate_generate(generate_options());
        session.toggle_pause();
        assert!(!session.is_busy());
        for expected in 1..=3 {
            session.step();
            settle(&mut session);
            assert_eq!(session.view.steps, expected);
            assert!(session.is_paused());
        }
        while session.is_running() {
            session.step();
            settle(&mut session);
        }
        assert!(!session.draft);
    }

    #[test]
    fn solving_reports_statistics_and_draws_a_heatmap() {
        let maze = Maze::new(UnitShape::Square, 3, 4, OPEN);
        let mut session = Session::open(PathBuf::from("x.maze"), maze, &ColorScheme::default());
        assert_eq!(session.maze_stats().unwrap().open, 12);
        let options = SolveOptions {
            heatmap: Some(HeatKind::Distance),
            ..SOLVE
        };
        session.pick_for_solving((0, 0), false, options);
        session.pick_for_solving((0, 3), true, options);
        let report = session.view.report.as_ref().unwrap();
        assert_eq!((report.path.len(), report.shortest), (4, 4));
        assert_eq!(session.view.heat.len(), 12);

        session.animate_solve(options);
        assert!(session.view.report.is_none() && session.view.heat.is_empty());
        while session.is_busy() {
            session.tick(64.0, options);
            std::thread::yield_now();
        }
        assert!(session.view.report.is_some() && !session.view.heat.is_empty());

        session.paint((2, 2), BLOCK, Terrain::Plain);
        assert!(session.view.report.is_none() && session.view.heat.is_empty());
        assert_eq!(session.maze_stats().unwrap().open, 11);
    }

    #[test]
    fn a_walk_counts_moves_and_compares_with_the_shortest() {
        let maze = Maze::new(UnitShape::Square, 3, 3, OPEN);
        let mut session = Session::open(PathBuf::from("x.maze"), maze, &ColorScheme::default());
        session.start_play();
        assert!(session.game.play.is_none());
        session.pick_for_solving((0, 0), false, SOLVE);
        session.pick_for_solving((0, 2), true, SOLVE);
        session.start_play();
        session.play_towards((0.0, -1.0));
        assert_eq!(session.game.play.as_ref().unwrap().moves, 0, "nothing above");
        session.play_towards((0.0, 1.0));
        session.play_to((1, 1));
        session.play_to((0, 1));
        session.play_towards((1.0, 0.0));
        let play = session.game.play.as_ref().unwrap();
        assert!(play.is_won() && play.moves == 4);
        assert_eq!(session.message.as_deref(), Some("Reached in 4 moves; the shortest takes 2."));
        session.stop();
        assert!(session.game.play.is_none());
    }

    #[test]
    fn a_challenge_is_timed_and_terrain_is_judged_by_cost() {
        let mut maze = Maze::new(UnitShape::Square, 2, 3, OPEN);
        maze.set_terrain(0, 1, Terrain::Water);
        let f = crate::maze::NodeFactory::new(2, 3);
        let (start, goal) = (f.at(0, 0).unwrap(), f.at(0, 2).unwrap());
        let mut session = Session::challenge(maze, "code".to_owned(), start, goal, &ColorScheme::default());
        assert_eq!(session.challenged(), Some("code"));
        session.set_fog(Some(1));
        session.start_play();
        session.play_to((0, 1));
        assert!(session.game.clock.unwrap().1.is_none());
        session.play_to((0, 2));
        assert!(session.game.clock.unwrap().1.is_some());
        assert_eq!(session.message.as_deref(), Some("Reached at a cost of 11; the cheapest route costs 4."));

        session.pick_for_solving((1, 0), false, SOLVE);
        assert_eq!(session.challenged(), None, "other ends are another walk");
        session.pick_challenge_ends();
        assert_eq!(session.challenged(), Some("code"));
        session.paint((1, 1), BLOCK, Terrain::Plain);
        assert!(session.game.challenge.is_none(), "a changed maze no longer matches the code");
    }

    #[test]
    fn keys_a_chaser_and_a_rival_are_set_up_and_shown() {
        let maze = Maze::new(UnitShape::Square, 8, 8, OPEN);
        let mut session = Session::open(PathBuf::from("x.maze"), maze, &ColorScheme::default());
        session.pick_for_solving((0, 0), false, SOLVE);
        session.pick_for_solving((0, 1), true, SOLVE);
        session.game.modes = Modes {
            keys: 2,
            chaser: Some(SolverKind::Bfs),
            rival: Some((SolverKind::Bfs, 4)),
        };
        session.start_play();
        let play = session.game.play.as_ref().unwrap();
        assert_eq!(play.keys.len(), 2);
        assert!(play.chaser.is_some());
        let keys = play.keys.clone();
        session.play_to((0, 1));
        assert!(session.message.as_deref().unwrap().starts_with("Locked"));
        session.rival_after(1000.0);
        assert!(session.message.as_deref().unwrap().starts_with("The solver arrived"));
        session.start_play();
        assert_eq!(session.game.play.as_ref().unwrap().keys, keys, "the same walk again");
    }

    #[test]
    fn a_blank_grid_can_be_drawn_by_hand() {
        let mut session = Session::blank(UnitShape::Square, 5, 5, &ColorScheme::default());
        session.paint((2, 2), OPEN, Terrain::Plain);
        assert!(!session.can_undo(), "a draft is not painted");
        session.draw_by_hand();
        session.paint((2, 2), OPEN, Terrain::Plain);
        assert_eq!(session.canvas.maze.data[2][2], OPEN);
        assert!(session.unsaved && session.can_undo());
    }

    #[test]
    fn a_mask_shapes_the_blank_grid() {
        let black = image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 0, 255]));
        let session = Session::masked(UnitShape::Square, 5, 5, &black, &ColorScheme::default()).unwrap();
        assert!(session.draft && session.message.is_none());
        let white = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 255, 255, 255]));
        assert!(Session::masked(UnitShape::Square, 5, 5, &white, &ColorScheme::default()).is_err());
    }

    #[test]
    fn terrain_is_painted_removed_and_undone() {
        let maze = Maze::new(UnitShape::Square, 1, 3, OPEN);
        let mut session = Session::open(PathBuf::from("x.maze"), maze, &ColorScheme::default());
        session.paint((0, 1), OPEN, Terrain::Mud);
        session.end_stroke();
        assert!(session.unsaved && session.canvas.maze.terrain(0, 1) == Terrain::Mud);
        session.paint((0, 1), BLOCK, Terrain::Water);
        session.end_stroke();
        assert!(!session.canvas.maze.has_terrain());
        session.undo();
        assert_eq!(session.canvas.maze.terrain(0, 1), Terrain::Mud);
        session.undo();
        assert!(!session.canvas.maze.has_terrain());
    }

    #[test]
    fn painting_edits_cells_and_undoes_by_stroke() {
        let mut maze = Maze::new(UnitShape::Square, 2, 3, OPEN);
        maze.data[0][0] = VOID;
        let mut session = Session::open(PathBuf::from("x.maze"), maze.clone(), &ColorScheme::default());
        session.paint((0, 0), OPEN, Terrain::Plain);
        session.paint((0, 1), OPEN, Terrain::Plain);
        assert!(!session.unsaved && !session.can_undo());

        session.paint((0, 1), BLOCK, Terrain::Plain);
        session.paint((0, 2), BLOCK, Terrain::Plain);
        session.end_stroke();
        session.paint((1, 0), BLOCK, Terrain::Plain);
        session.end_stroke();
        assert_eq!(session.canvas.maze.data, [[VOID, BLOCK, BLOCK], [BLOCK, OPEN, OPEN]]);
        assert!(session.unsaved);

        session.undo();
        assert_eq!(session.canvas.maze.data, [[VOID, BLOCK, BLOCK], [OPEN, OPEN, OPEN]]);
        session.undo();
        assert_eq!(session.canvas.maze.data, maze.data);
        assert!(!session.can_undo());
    }

    #[test]
    fn animated_generation_can_pause_stop_and_finish() {
        let mut session = draft();
        let blank = session.canvas.maze.data.clone();
        session.animate_generate(generate_options());
        session.toggle_pause();
        session.tick(1000.0, SOLVE);
        assert!(session.is_paused() && session.view.steps == 0 && !session.is_busy());

        session.stop();
        assert!(!session.is_running() && session.draft);
        assert_eq!(session.canvas.maze.data, blank);

        session.animate_generate(generate_options());
        session.tick(0.5, SOLVE);
        assert_eq!(session.view.steps, 0, "half a step is carried over");
        finish(&mut session);
        assert!(!session.draft && session.unsaved && session.view.steps > 0);
        assert!(session.canvas.maze.data.iter().flatten().any(|&cell| cell == OPEN));
        assert!(session.canvas.maze.data.iter().flatten().any(|&cell| cell == BLOCK));
    }
}
