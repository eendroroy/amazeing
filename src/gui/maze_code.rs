//! The maze code: a line of text that makes a generated maze again, in parts split by `;`. Shape,
//! size and method come first, then `key=value` settings: the seed and the ends, and the options
//! that differ from their defaults and that the method uses.
//!
//! `hexagon;49x50;dfs;seed=1392627385;start=24,25;goal=3,7;braid=10`

use super::forms::{CreateForm, MAX_ALTERNATES, MAX_SIDE};
use super::presets;
use super::reasons::DisabledReason;
use super::share_link::{self, Shared};
use super::text;
use super::themes;
use super::{App, Discard};
use crate::cli::{ArgHeuristic, ArgWeightDirection};
use crate::engine::outline::{Outline, Silhouette, outlined_blank};
use crate::engine::{GenerateOptions, GeneratorKind, Symmetry, SymmetryRefusal, stacked_blank};
use crate::maze::{Maze, UnitShape, Wrap};
use clap::ValueEnum;
use eframe::egui;

/// A cell, as row and column.
type Cell = (usize, usize);

/// The box that shows and edits the maze code.
#[derive(Default)]
pub(super) struct CodeBox {
    pub(super) open: bool,
    /// The code as typed, while it differs from the shown maze's.
    draft: Option<String>,
    /// Why the typed code could not be read.
    error: Option<String>,
}

/// Everything a code sets; what it leaves out takes its default.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct MazeCode {
    shape: UnitShape,
    rows: usize,
    cols: usize,
    generator: GeneratorKind,
    heuristic: ArgHeuristic,
    direction: ArgWeightDirection,
    jumble: u32,
    mix: u8,
    extra_cycles: usize,
    braid: u8,
    alternates: u8,
    sparse: u8,
    terrain: u8,
    wrap: Wrap,
    weave: u8,
    floors: u8,
    stairs: u8,
    outline: Option<Outline>,
    symmetry: Symmetry,
    /// None draws a new seed.
    seed: Option<u32>,
    pub(super) starts: Vec<Cell>,
    pub(super) goal: Option<Cell>,
}

impl MazeCode {
    /// Puts the code's settings on Build, with no outline; the seed is kept for the next
    /// generation if the code has one.
    pub(super) fn apply(&self, form: &mut CreateForm) {
        form.shape = self.shape;
        (form.rows, form.cols) = (self.rows, self.cols);
        form.generator = self.generator;
        form.heuristic = self.heuristic.clone();
        form.direction = self.direction.clone();
        form.jumble = self.jumble;
        form.mix = self.mix;
        form.extra_cycles = self.extra_cycles;
        form.braid = self.braid;
        form.alternates = self.alternates;
        form.sparse = self.sparse;
        form.terrain = self.terrain;
        form.wrap = self.wrap;
        form.weave = self.weave;
        form.floors = self.floors;
        form.stairs = self.stairs;
        form.mask.clear();
        form.mask_data = None;
        form.outline = self.outline.clone();
        form.symmetry = self.symmetry;
        form.keep_seed = self.seed.is_some();
        if let Some(seed) = self.seed {
            form.seed = seed;
        }
    }
}

impl App {
    /// The code of the maze shown, if it was made from a plain grid and not changed since.
    pub(super) fn maze_code(&self) -> Option<&str> {
        let session = self.session.as_ref().filter(|session| !session.draft())?;
        session.recipe.as_ref()?.code.as_deref()
    }

    /// The button that opens the maze code.
    pub(super) fn code_button(&mut self, ui: &mut egui::Ui) {
        let tip = if self.maze_code().is_some() {
            text::code_show_hint()
        } else {
            text::code_type_hint()
        };
        let scheme = self.style.scheme.clone();
        if super::bars::bar_button(ui, &scheme, text::maze_code(), false, true)
            .on_hover_text(tip)
            .clicked()
        {
            self.open_code();
        }
    }

    /// Opens the maze code's box, showing the shown maze's code.
    pub(super) fn open_code(&mut self) {
        self.code_box = CodeBox {
            open: true,
            ..CodeBox::default()
        };
    }

    /// Copies a link to the shown maze, or says why there is none.
    fn copy_link_button(&self, ui: &mut egui::Ui) {
        // A link is of the shown maze only: not of a code being typed.
        let link = self.maze_link().filter(|_| self.code_box.draft.is_none());
        let fits = link.as_ref().is_some_and(|link| link.len() <= share_link::MAX_LINK);
        let why_not = if link.is_none() {
            text::copy_link_needs_code()
        } else {
            text::copy_link_too_long()
        };
        let button = ui
            .add_enabled(fits, egui::Button::new(text::copy_link()))
            .on_hover_text(text::copy_link_hint())
            .on_disabled_reason(why_not);
        if button.clicked()
            && let Some(link) = link
        {
            ui.ctx().copy_text(link);
        }
    }

    /// The maze code in a box of its own: editable, with **Update** once it is changed. Enter makes
    /// the maze, Esc closes the box.
    pub(super) fn code_dialog(&mut self, ctx: &egui::Context) {
        if !self.code_box.open {
            return;
        }
        let current = self.maze_code().unwrap_or_default().to_owned();
        let mut text = self.code_box.draft.clone().unwrap_or_else(|| current.clone());
        let running = self.session.as_ref().is_some_and(|session| session.is_running());
        let free = !running && !self.recorder.is_busy();
        let mut update = false;
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::unique("maze code")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.strong(text::maze_code());
            ui.weak(
                "shape; rows x columns; method; then any of seed= start=row,col goal=row,col heuristic= \
                 jumble= weighting= mix= loops= braid= routes= sparse= terrain= wrap= weave= floors= stairs= outline= text= \
                 symmetry=",
            );
            if current.is_empty() {
                ui.weak(text::code_none());
            }
            let field = egui::TextEdit::multiline(&mut text)
                .hint_text("hexagon; 41x61; dfs; seed=42")
                .font(egui::TextStyle::Monospace)
                .desired_rows(3)
                .desired_width(f32::INFINITY)
                .return_key(None);
            let response = ui.add_enabled(free, field);
            if response.changed() {
                text.retain(|c| c != '\n');
                self.code_box.draft = (text != current).then(|| text.clone());
                self.code_box.error = None;
            }
            update |= response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if let Some(error) = &self.code_box.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            if !free {
                ui.weak(text::code_wait());
            }
            ui.horizontal(|ui| {
                if self.code_box.draft.is_some() {
                    let button = ui.add_enabled(free, egui::Button::new(text::code_update()));
                    update |= button.on_hover_text(text::code_update_hint()).clicked();
                }
                if ui.button(text::copy()).clicked() {
                    ui.ctx().copy_text(text.clone());
                }
                self.copy_link_button(ui);
                close |= ui.button(text::close()).clicked();
            });
        });
        if update
            && free
            && let Some(draft) = self.code_box.draft.clone()
        {
            match decode(&draft) {
                Ok(code) => {
                    self.code_box = CodeBox::default();
                    self.request_unless_replaceable(ctx, Discard::Code(code));
                    return;
                }
                Err(error) => self.code_box.error = Some(error.to_string()),
            }
        }
        if close || modal.should_close() {
            self.code_box = CodeBox::default();
        }
    }

    /// Opens a link. A solver or theme this version does not know is left as it is.
    pub(super) fn launch_link(&mut self, shared: Shared) {
        if let Some(solver) = shared.solver.and_then(|name| presets::parse(&name).ok()) {
            self.forms.solve.solver = solver;
        }
        if let Some(theme) = shared.theme {
            self.borrow_theme(&theme);
        }
        self.launch_code(shared.code);
    }

    /// Makes the maze of a code given at start; a code that does not read opens in the code box, with what is
    /// wrong with it.
    fn launch_code(&mut self, text: String) {
        match decode(&text) {
            Ok(code) => self.make_from_code(&code),
            Err(error) => {
                self.code_box = CodeBox {
                    open: true,
                    draft: Some(text),
                    error: Some(error.to_string()),
                };
            }
        }
    }

    /// The link that opens the shown maze, with the chosen solver and theme, in the browser app: this page in a browser, the published app elsewhere.
    pub(super) fn maze_link(&self) -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        let page = crate::web::page().unwrap_or_else(|| share_link::WEB_APP.to_owned());
        #[cfg(not(target_arch = "wasm32"))]
        let page = share_link::WEB_APP.to_owned();
        let shared = Shared {
            code: self.maze_code()?.to_owned(),
            solver: Some(presets::name_of(&self.forms.solve.solver)),
            // Colours of one's own have no name another browser knows.
            theme: Some(self.style.theme.clone()).filter(|theme| theme != themes::CUSTOM),
        };
        Some(share_link::link(&page, &shared))
    }

    /// Shows the grid a code describes, picks its ends and makes the maze at once.
    pub(super) fn make_from_code(&mut self, code: &MazeCode) {
        let keep = self.forms.create.keep_seed;
        code.apply(&mut self.forms.create);
        if self.new_grid() {
            if let Some(session) = &mut self.session {
                for &start in &code.starts {
                    session.pick_for_generation(start, false);
                }
                if let Some(goal) = code.goal {
                    session.pick_for_generation(goal, true);
                }
            }
            self.generate_maze(false);
        }
        // The code's seed was for this maze only.
        self.forms.create.keep_seed = keep;
    }
}

/// Whether a code can hold the settings: not an outline picture, nor letters with the `;` that splits a code.
pub(super) fn holds(form: &CreateForm) -> bool {
    let splits = matches!(&form.outline, Some(Outline::Text(text)) if text.contains(';'));
    form.mask.trim().is_empty() && form.mask_data.is_none() && !splits
}

/// The code of a maze made from `form`'s settings, as they are, from `starts` to `goal` (none for
/// a goal the maze picks itself).
pub(super) fn encode(form: &CreateForm, starts: &[Cell], goal: Option<Cell>) -> String {
    let usual = CreateForm::default();
    let row = form.generator.row();
    let mut parts = vec![
        form.shape.to_string(),
        format!("{}x{}", form.rows, form.cols),
        form.generator.to_string(),
        format!("seed={}", form.seed),
    ];
    if !starts.is_empty() {
        parts.push(format!("start={}", cells(starts)));
    }
    if let Some(goal) = goal {
        parts.push(format!("goal={}", cells(&[goal])));
    }
    let mut add = |key: &str, value: String, differs: bool| {
        if differs {
            parts.push(format!("{key}={value}"));
        }
    };
    if row.heuristic {
        add("heuristic", name(&form.heuristic), form.heuristic != usual.heuristic);
        add("jumble", form.jumble.to_string(), form.jumble != usual.jumble);
    }
    if row.direction {
        add("weighting", name(&form.direction), form.direction != usual.direction);
    }
    if row.mix.is_some() {
        add("mix", form.mix.to_string(), form.mix != usual.mix);
    }
    add("loops", form.extra_cycles.to_string(), form.extra_cycles != usual.extra_cycles);
    add("braid", form.braid.to_string(), form.braid != usual.braid);
    add("routes", form.alternates.to_string(), form.alternates != usual.alternates);
    add("sparse", form.sparse.to_string(), form.sparse != usual.sparse);
    add("terrain", form.terrain.to_string(), form.terrain != usual.terrain);
    add("wrap", form.wrap_here().to_string(), form.wrap_here() != Wrap::None);
    add("weave", form.weave_here().to_string(), form.weave_here() != 0);
    let floors = form.floors_here();
    add("floors", floors.to_string(), floors > 1);
    add("stairs", form.stairs.to_string(), floors > 1 && form.stairs != usual.stairs);
    match &form.outline {
        Some(Outline::Shape(silhouette)) => add("outline", silhouette.name().to_owned(), true),
        Some(Outline::Text(text)) => add("text", text.trim().to_owned(), true),
        None => {}
    }
    add("symmetry", form.symmetry_here().to_string(), form.symmetry_here() != Symmetry::None);
    parts.join(";")
}

/// The code of a maze made from `start` with Build's usual settings and these, and the options
/// that make it, so a printed code opens the same maze in the window.
#[allow(clippy::too_many_arguments)]
pub(crate) fn printed(
    shape: UnitShape,
    (rows, cols): (usize, usize),
    generator: GeneratorKind,
    seed: u32,
    wrap: Wrap,
    weave: u8,
    outline: Option<Outline>,
    symmetry: Symmetry,
    start: Cell,
) -> (String, GenerateOptions) {
    let form = CreateForm {
        shape,
        rows,
        cols,
        generator,
        seed,
        wrap,
        weave,
        outline,
        symmetry,
        ..CreateForm::default()
    };
    (encode(&form, &[start], None), form.options())
}

/// What is wrong with a maze code; worded in `gui/errors.rs`.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum CodeError {
    /// No words at all.
    Empty,
    /// The first word names no shape.
    NotShape(String),
    /// No size after the shape.
    NeedsSize,
    /// The size word is not rows x columns in range.
    NotSize(String),
    /// No method after the size.
    NeedsMethod,
    /// The method word names no method.
    NotMethod(String),
    /// A setting without `=`.
    NotSettingForm(String),
    /// A wrap value that names no wrap.
    BadWrap(String),
    /// A floors value out of range.
    BadFloors(String),
    /// An outline value that names no silhouette.
    BadOutline(String),
    /// An outline asked of a wrapped grid or one of floors.
    OutlineFlat,
    /// The outline could not cut the grid.
    CannotCut(crate::engine::GridError),
    /// The grid cannot wrap this way.
    CannotWrap(crate::engine::GridError),
    /// The grid cannot stack these floors.
    CannotStack(crate::engine::GridError),
    /// A setting's value that does not read.
    BadValue { key: String, value: String },
    /// Weave asked of a grid that cannot weave.
    WeaveFlat,
    /// A maze that cannot be symmetric this way.
    NotSymmetric(SymmetryRefusal),
    /// A setting no code has.
    UnknownSetting(String),
}

/// Reads a code, or says what is wrong with it.
pub(super) fn decode(text: &str) -> Result<MazeCode, CodeError> {
    let usual = CreateForm::default();
    let mut words = text.split(';').map(str::trim).filter(|word| !word.is_empty());
    let word = words.next().ok_or(CodeError::Empty)?;
    let shape: UnitShape = word.parse().map_err(|_| CodeError::NotShape(word.to_owned()))?;
    let word = words.next().ok_or(CodeError::NeedsSize)?;
    let (rows, cols) = word
        .split_once(['x', 'X', '×'])
        .and_then(|(rows, cols)| Some((rows.parse().ok()?, cols.parse().ok()?)))
        .filter(|&(rows, cols)| (1..=MAX_SIDE).contains(&rows) && (1..=MAX_SIDE).contains(&cols))
        .ok_or_else(|| CodeError::NotSize(word.to_owned()))?;
    let word = words.next().ok_or(CodeError::NeedsMethod)?;
    let generator = GeneratorKind::from_str(word, true).map_err(|_| CodeError::NotMethod(word.to_owned()))?;
    let mut code = MazeCode {
        shape,
        rows,
        cols,
        generator,
        heuristic: usual.heuristic,
        direction: usual.direction,
        jumble: usual.jumble,
        mix: usual.mix,
        extra_cycles: usual.extra_cycles,
        braid: usual.braid,
        alternates: usual.alternates,
        sparse: usual.sparse,
        terrain: usual.terrain,
        wrap: Wrap::None,
        weave: 0,
        floors: 1,
        stairs: usual.stairs,
        outline: None,
        symmetry: Symmetry::None,
        seed: None,
        starts: vec![],
        goal: None,
    };
    // Some shapes lay out more rows or columns than asked for, as triangles do; ends are cells
    // of the grid as laid out.
    let settings: Vec<(&str, &str)> = words
        .map(|word| {
            word.split_once('=')
                .map(|(key, value)| (key.trim(), value.trim()))
                .ok_or_else(|| CodeError::NotSettingForm(word.to_owned()))
        })
        .collect::<Result<_, _>>()?;
    read_grid(&mut code, &settings)?;
    let blank = blank_of(&code)?;
    for (key, value) in settings {
        read_setting(&mut code, &blank, key, value)?;
    }
    match symmetry_refusal(&code, &blank) {
        Some(refusal) => Err(CodeError::NotSymmetric(refusal)),
        None => Ok(code),
    }
}

/// Why the maze of a code cannot be symmetric as it asks, if it cannot.
fn symmetry_refusal(code: &MazeCode, blank: &Maze) -> Option<SymmetryRefusal> {
    let options = GenerateOptions {
        generator: code.generator,
        weave: code.weave,
        symmetry: code.symmetry,
        ..GenerateOptions::default()
    };
    let factory = blank.factory();
    let node = |&(row, col): &Cell| factory.at(row, col);
    let starts: Vec<_> = code.starts.iter().filter_map(node).collect();
    options.symmetry_refusal(blank, &starts, code.goal.as_ref().and_then(node))
}

/// Reads a code for the fuzz targets, or gives the words for what is wrong with it.
#[cfg(any(test, fuzzing))]
pub(crate) fn check(text: &str) -> Result<(), String> {
    decode(text).map(drop).map_err(|error| error.to_string())
}

/// The settings that lay out the grid, on which the others are read.
fn read_grid(code: &mut MazeCode, settings: &[(&str, &str)]) -> Result<(), CodeError> {
    // Ends are read on the grid as laid out, which a wrap can trim; so the wrap comes first.
    if let Some(&(_, value)) = settings.iter().find(|(key, _)| *key == "wrap") {
        code.wrap = Wrap::from_str(value, true).map_err(|_| CodeError::BadWrap(value.to_owned()))?;
    }
    // And the floors, which stack the grid.
    if let Some(&(_, value)) = settings.iter().find(|(key, _)| *key == "floors") {
        let most = crate::maze::floors::MOST_FLOORS;
        code.floors = value
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=most).contains(n))
            .ok_or_else(|| CodeError::BadFloors(value.to_owned()))? as u8;
    }
    // And the outline, which cuts it.
    for &(key, value) in settings {
        match key {
            "outline" => {
                let silhouette = Silhouette::named(value).ok_or_else(|| CodeError::BadOutline(value.to_owned()))?;
                code.outline = Some(Outline::Shape(silhouette));
            }
            "text" => code.outline = Some(Outline::Text(value.to_owned())),
            // And the symmetry, which trims it.
            "symmetry" => {
                code.symmetry = Symmetry::from_str(value, true).map_err(|_| CodeError::BadValue {
                    key: key.to_owned(),
                    value: value.to_owned(),
                })?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// The grid a code is for, before a maze is made on it.
fn blank_of(code: &MazeCode) -> Result<Maze, CodeError> {
    let (shape, rows, cols) = (code.shape, code.rows, code.cols);
    let mut blank = match &code.outline {
        Some(_) if code.wrap != Wrap::None || code.floors > 1 => {
            return Err(CodeError::OutlineFlat);
        }
        Some(outline) => outlined_blank(shape, rows, cols, outline).map_err(CodeError::CannotCut)?.0,
        None => {
            stacked_blank(shape, rows, cols, code.wrap, usize::from(code.floors), 1.0).map_err(|refusal| match code
                .floors
            {
                1 => CodeError::CannotWrap(refusal),
                _ => CodeError::CannotStack(refusal),
            })?
        }
    };
    code.symmetry.trim(&mut blank);
    Ok(blank)
}

/// Any other setting, whose cells must lie on `blank`.
fn read_setting(code: &mut MazeCode, blank: &Maze, key: &str, value: &str) -> Result<(), CodeError> {
    let grid = (blank.rows(), blank.cols());
    let inside = |cells: &[Cell]| cells.iter().all(|&(row, col)| blank.data[row][col] != crate::maze::VOID);
    let bad = || CodeError::BadValue {
        key: key.to_owned(),
        value: value.to_owned(),
    };
    let number = |most: usize| value.parse::<usize>().ok().filter(|&n| n <= most).ok_or_else(bad);
    match key {
        "seed" => code.seed = Some(value.parse().map_err(|_| bad())?),
        "start" => code.starts = parse_cells(value, grid).filter(|cells| inside(cells)).ok_or_else(bad)?,
        "goal" => {
            let goal = parse_cells(value, grid)
                .filter(|cells| cells.len() == 1 && inside(cells))
                .ok_or_else(bad)?;
            code.goal = goal.first().copied();
        }
        "heuristic" => code.heuristic = ArgHeuristic::from_str(value, true).map_err(|_| bad())?,
        "weighting" => code.direction = ArgWeightDirection::from_str(value, true).map_err(|_| bad())?,
        "jumble" => code.jumble = number(20)? as u32,
        "mix" => code.mix = number(100)? as u8,
        "loops" => code.extra_cycles = number(10_000)?,
        "braid" => code.braid = number(100)? as u8,
        "routes" => code.alternates = number(MAX_ALTERNATES.into())? as u8,
        "sparse" => code.sparse = number(100)? as u8,
        "terrain" => code.terrain = number(50)? as u8,
        "wrap" | "floors" | "outline" | "text" | "symmetry" => {}
        "stairs" => code.stairs = number(20)?.max(1) as u8,
        "weave" if !crate::maze::weave::allows(code.shape, code.wrap) => {
            return Err(CodeError::WeaveFlat);
        }
        "weave" => code.weave = number(100)? as u8,
        _ => return Err(CodeError::UnknownSetting(key.to_owned())),
    }
    Ok(())
}

fn name(value: &impl ValueEnum) -> String {
    value
        .to_possible_value()
        .map(|value| value.get_name().to_owned())
        .unwrap_or_default()
}

/// Cells as `row,col`, several split by `/`.
fn cells(cells: &[Cell]) -> String {
    cells
        .iter()
        .map(|(row, col)| format!("{row},{col}"))
        .collect::<Vec<_>>()
        .join("/")
}

/// Cells inside a grid of `(rows, cols)`; none if any is not.
fn parse_cells(text: &str, (rows, cols): Cell) -> Option<Vec<Cell>> {
    text.split('/')
        .map(|cell| {
            let (row, col) = cell.split_once(',')?;
            let (row, col) = (row.trim().parse().ok()?, col.trim().parse().ok()?);
            (row < rows && col < cols).then_some((row, col))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::SolverKind;

    #[test]
    fn a_code_lists_only_what_differs_and_what_the_method_uses() {
        let form = CreateForm {
            seed: 7,
            braid: 10,
            jumble: 5,
            ..CreateForm::default()
        };
        assert_eq!(encode(&form, &[(20, 30)], None), "hexagon;41x61;dfs;seed=7;start=20,30;braid=10");
        let form = CreateForm {
            shape: UnitShape::Voronoi(42),
            generator: GeneratorKind::GrowingTree,
            mix: 30,
            alternates: 2,
            ..form
        };
        assert_eq!(
            encode(&form, &[(1, 2), (3, 4)], Some((5, 6))),
            "voronoi-42;41x61;growing-tree;seed=7;start=1,2/3,4;goal=5,6;mix=30;braid=10;routes=2"
        );
    }

    #[test]
    fn a_code_reads_back_as_it_was_written() {
        let form = CreateForm {
            shape: UnitShape::Voronoi(42),
            rows: 12,
            cols: 30,
            generator: GeneratorKind::AStar,
            heuristic: ArgHeuristic::Manhattan,
            jumble: 5,
            alternates: 3,
            terrain: 20,
            seed: 99,
            ..CreateForm::default()
        };
        let text = encode(&form, &[(1, 2)], Some((10, 20)));
        let code = decode(&text).unwrap();
        let mut back = CreateForm::default();
        code.apply(&mut back);
        assert_eq!(encode(&back, &code.starts, code.goal), text);
        assert!(back.keep_seed);
    }

    #[test]
    fn a_wrap_is_kept_in_the_code_and_read_before_the_ends() {
        let form = CreateForm {
            shape: UnitShape::Triangle,
            rows: 6,
            cols: 9,
            wrap: Wrap::Both,
            ..CreateForm::default()
        };
        let text = encode(&form, &[(7, 1)], None);
        assert!(text.ends_with(";wrap=both"), "{text}");
        // Six rows of triangles lay out as eleven, eight of them on a torus.
        assert!(decode(&text.replace("start=7,1", "start=9,1")).is_err());
        let mut back = CreateForm::default();
        decode(&text).unwrap().apply(&mut back);
        assert_eq!(back.wrap, Wrap::Both);
        let flat = CreateForm {
            wrap: Wrap::Both,
            shape: UnitShape::Circular,
            ..CreateForm::default()
        };
        assert!(!encode(&flat, &[], None).contains("wrap"), "a shape that cannot wrap says nothing of it");
    }

    #[test]
    fn a_symmetry_is_kept_in_the_code_where_the_grid_can_have_one() {
        for symmetry in [Symmetry::Mirrored, Symmetry::HalfTurn] {
            let form = CreateForm {
                shape: UnitShape::Square,
                rows: 21,
                cols: 31,
                symmetry,
                ..CreateForm::default()
            };
            let text = encode(&form, &[(10, 7)], None);
            assert!(text.ends_with(&format!(";symmetry={symmetry}")), "{text}");
            let mut back = CreateForm::default();
            decode(&text).unwrap().apply(&mut back);
            assert_eq!((back.symmetry, back.options().symmetry), (symmetry, symmetry));
            for plain in [
                CreateForm {
                    shape: UnitShape::Voronoi(0),
                    ..form.clone()
                },
                CreateForm {
                    wrap: Wrap::Both,
                    ..form.clone()
                },
                CreateForm { floors: 2, ..form.clone() },
                CreateForm { weave: 20, ..form.clone() },
                CreateForm {
                    outline: Some(Outline::Shape(Silhouette::Heart)),
                    ..form
                },
            ] {
                assert!(!encode(&plain, &[], None).contains("symmetry"), "{plain:?}");
                assert_eq!(plain.options().symmetry, Symmetry::None);
            }
        }
    }

    #[test]
    fn a_link_to_a_symmetric_maze_of_any_shape_makes_the_one_it_was_taken_from() {
        for shape in UnitShape::ALL {
            for symmetry in [Symmetry::Mirrored, Symmetry::HalfTurn] {
                if symmetry.size_refusal(shape, 15, 18).is_some() {
                    continue;
                }
                let app = launched(&format!("{shape};15x18;dfs;seed=5;symmetry={symmetry}"));
                assert_eq!(app.prompts.error, None, "{shape} {symmetry}");
                let code = app.maze_code().unwrap();
                assert!(code.ends_with(&format!(";symmetry={symmetry}")), "{code}");
                let again = launched(code);
                assert_eq!(again.maze_code().as_ref(), Some(&code));
                let [maze, other] = [&app, &again].map(|app| &app.session().canvas.maze().data);
                assert!(maze == other, "{code}");
            }
        }
    }

    #[test]
    fn a_link_to_a_symmetric_maze_makes_matching_halves() {
        let app = launched("square;21x31;dfs;seed=5;symmetry=half-turn");
        assert!(!app.code_box.open);
        let session = app.session.as_ref().unwrap();
        assert!(!session.draft());
        let maze = session.canvas.maze();
        for (row, cells) in maze.data.iter().enumerate() {
            assert!(cells.iter().eq(maze.data[20 - row].iter().rev()), "row {row}");
        }
        // The start is on the left, so the goal is on the right.
        let (start, goal) = session.selection().endpoints().unwrap();
        assert!(start.col < 15 && goal.col > 15, "{start:?} to {goal:?}");
        assert!(app.maze_code().unwrap().ends_with(";symmetry=half-turn"), "{:?}", app.maze_code());
    }

    #[test]
    fn a_bad_code_says_what_is_wrong() {
        for (text, says) in [
            ("", "empty"),
            ("blob;4x4;dfs", "not a shape"),
            ("square;4", "not a size"),
            ("square;0x4;dfs", "not a size"),
            ("square;4x4", "needs a method"),
            ("square;4x4;nope", "not a method"),
            ("square;4x4;dfs;seed", "should be a setting"),
            ("square;4x4;dfs;colour=red", "not a setting"),
            ("square;4x4;dfs;braid=101", "not a value for braid"),
            ("square;4x4;dfs;start=4,0", "not a value for start"),
            ("square;4x4;dfs;goal=1,1/2,2", "not a value for goal"),
            ("square;4x4;dfs;wrap=torus", "not a value for wrap"),
            ("circular;9x9;dfs;wrap=both", "Cannot wrap"),
            ("square;21x21;dfs;outline=moon", "not an outline"),
            ("square;9x9;dfs;symmetry=thirds", "not a value for symmetry"),
            ("cairo;9x9;dfs;symmetry=mirrored", "no upright mirror line"),
            ("kisrhombille;19x19;dfs;symmetry=half-turn", "no cell or side to turn"),
            ("hexagon;9x10;dfs;wrap=horizontal;symmetry=mirrored", "flat grid of one floor"),
            ("square;9x9;dfs;symmetry=mirrored;weave=5", "flat grid of one floor"),
            ("square;8x10;dfs;symmetry=half-turn", "odd number of rows or columns"),
            ("square;9x9;dfs;symmetry=half-turn;start=1,4", "on the middle line"),
            ("square;20x20;classical;symmetry=mirrored", "on half of the grid"),
            ("square;21x21;dfs;outline=heart;wrap=both", "flat grid of one floor"),
            ("square;21x21;dfs;text=   ", "Cannot cut the outline"),
            // A corner falls outside a heart.
            ("square;21x21;dfs;outline=heart;start=0,0", "not a value for start"),
        ] {
            let error = decode(text).unwrap_err().to_string();
            assert!(error.contains(says), "{text}: {error}");
        }
        let code = decode(" square ; 4x4 ;d; ").unwrap();
        assert_eq!((code.generator, code.seed), (GeneratorKind::Dfs, None), "aliases, and no seed draws one");
    }

    #[test]
    fn an_outline_or_text_round_trips_through_its_code() {
        for outline in [Outline::Shape(Silhouette::Star), Outline::Text("Hi there".to_owned())] {
            let form = CreateForm {
                outline: Some(outline.clone()),
                ..CreateForm::default()
            };
            let text = encode(&form, &[], None);
            let code = decode(&text).unwrap();
            assert_eq!(code.outline, Some(outline), "{text}");
            let mut again = CreateForm::default();
            code.apply(&mut again);
            assert_eq!(encode(&again, &[], None), text);
        }
    }

    #[test]
    fn a_printed_code_opens_the_same_maze_in_the_window() {
        for generator in [GeneratorKind::Dfs, GeneratorKind::Kruskal, GeneratorKind::Prim] {
            let (text, options) =
                printed(UnitShape::Square, (15, 15), generator, 9, Wrap::None, 30, None, Symmetry::None, (7, 7));
            let code = decode(&text).unwrap();
            let mut form = CreateForm::default();
            code.apply(&mut form);
            assert_eq!(format!("{:?}", form.options()), format!("{options:?}"), "{text}");
            assert_eq!(code.starts, [(7, 7)]);
            assert_eq!(code.goal, None);
        }
    }

    fn launched(code: &str) -> App {
        launched_with(share_link::read(&format!("#code={code}")).unwrap())
    }

    fn launched_with(shared: Shared) -> App {
        let options = super::super::Options {
            maze: None,
            scheme: None,
            launch: super::super::launch::Launch::Link(shared),
        };
        App::new(options, super::super::settings::Settings::default())
    }

    #[test]
    fn a_link_opens_its_maze_and_links_back_to_it() {
        let app = launched("square;9x11;dfs;seed=5;start=0,0;goal=8,10");
        assert!(!app.code_box.open);
        let session = app.session.as_ref().unwrap();
        assert!(!session.draft());
        assert_eq!((session.canvas.maze().rows(), session.canvas.maze().cols()), (9, 11));
        let link = app.maze_link().unwrap();
        assert!(link.starts_with(&format!("{}#code=square;9x11;dfs;seed=5", share_link::WEB_APP)), "{link}");
        let shared = share_link::read(link.split_once('#').unwrap().1).unwrap();
        assert_eq!(Some(shared.code.as_str()), app.maze_code());
    }

    #[test]
    fn a_link_opens_with_its_solver_and_theme_but_keeps_neither_unknown_names_nor_the_theme() {
        let shared = share_link::read("#code=square;9x11;dfs;seed=5&solve=a-star&theme=fjord").unwrap();
        let mut app = launched_with(shared.clone());
        assert_eq!((app.forms.solve.solver, app.style.theme.as_str()), (SolverKind::AStar, "fjord"));
        let link = app.maze_link().unwrap();
        let again = share_link::read(link.split_once('#').unwrap().1).unwrap();
        assert_eq!((again.solver, again.theme), (shared.solver, shared.theme));
        assert_eq!(app.current_settings().theme, None, "a link's theme is not kept");
        app.set_theme("fjord");
        assert_eq!(app.current_settings().theme.as_deref(), Some("fjord"), "a chosen one is");

        let app = launched_with(share_link::read("#code=square;9x11;dfs&solve=nope&theme=custom").unwrap());
        assert!(!app.session.as_ref().unwrap().draft());
        assert_eq!(app.forms.solve.solver, SolverKind::default());
        assert_eq!(app.style.theme, themes::DEFAULT);
    }

    #[test]
    fn a_link_with_a_bad_code_opens_the_code_box_with_the_reason() {
        let app = launched("square;9x11;nope");
        assert!(app.code_box.open);
        assert_eq!(app.code_box.draft.as_deref(), Some("square;9x11;nope"));
        assert!(app.code_box.error.is_some());
        assert!(app.maze_link().is_none());
    }
}
