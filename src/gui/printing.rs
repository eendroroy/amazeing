//! **Export → Printable sheet…**: the shown maze, or a set made from the Build settings, laid out on pages of a PDF.

use super::reasons::DisabledReason;
use super::storage::SaveError;
use super::text::{self, Digits};
use super::{App, CreateForm, look, maze_code};
use crate::cli::Paper;
use crate::engine::start_cell;
use crate::file::write_bytes;
use crate::maze::{BLOCK, Random};
use crate::sheet::{Entry, Job, Layout, MOST_ACROSS, Printed, Recipe, Set, most_of, route_between};
use eframe::egui;
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

/// What to print and how, and the sheets being written.
pub(super) struct Printing {
    pub(super) layout: Layout,
    /// Mazes to print: the one shown, or a set of new ones.
    pub(super) count: u32,
    writing: Option<Writing>,
}

impl Default for Printing {
    fn default() -> Self {
        Self {
            layout: Layout {
                paper: Paper::default(),
                across: 1,
                down: 1,
                solutions: false,
            },
            count: 1,
            writing: None,
        }
    }
}

/// Sheets on their way to a file: made on a thread of their own, or a little each frame in a browser, which has
/// only one.
struct Writing {
    path: PathBuf,
    #[cfg(not(target_arch = "wasm32"))]
    done: Receiver<Printed>,
    #[cfg(target_arch = "wasm32")]
    job: Job,
}

/// How long a browser works on the sheets each frame.
#[cfg(target_arch = "wasm32")]
const PER_FRAME: Duration = Duration::from_millis(30);
/// How often a window with nothing else to draw looks whether the sheets are done.
#[cfg(not(target_arch = "wasm32"))]
const LOOK_AGAIN: Duration = Duration::from_millis(100);

#[cfg(not(target_arch = "wasm32"))]
impl Writing {
    fn start(job: Job, path: PathBuf) -> Self {
        let (sender, done) = channel();
        super::in_background(move || {
            let _ = sender.send(job.finish());
        });
        Self { path, done }
    }

    /// The sheets once they are done, or how long to wait before asking again.
    fn go_on(&mut self) -> Result<Printed, Result<Duration, SaveError>> {
        self.done.try_recv().map_err(|error| match error {
            TryRecvError::Empty => Ok(LOOK_AGAIN),
            TryRecvError::Disconnected => Err(SaveError::save(&self.path, &error)),
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Writing {
    fn start(job: Job, path: PathBuf) -> Self {
        Self { path, job }
    }

    fn go_on(&mut self) -> Result<Printed, Result<Duration, SaveError>> {
        self.job.work_for(PER_FRAME).ok_or(Ok(Duration::ZERO))
    }
}

/// The most mazes of a set with these settings: fewer when they are large, so the file stays of a size to open.
fn most(create: &CreateForm) -> u32 {
    most_of(create.rows * create.cols * create.floors_here())
}

impl App {
    /// The **Printable sheet** window. Returns whether it is done with.
    pub(super) fn printing_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let most = most(&self.forms.create);
        let printing = &mut self.printing;
        printing.count = printing.count.clamp(1, most);
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut printing.count).digits().range(1..=most));
            ui.label(text::print_count());
        })
        .response
        .on_hover_text(text::print_count_hint());
        ui.weak(if printing.count == 1 { text::print_shown() } else { text::print_set() });

        let title = |paper: &Paper| match paper {
            Paper::A4 => text::paper_a4(),
            Paper::Letter => text::paper_letter(),
        };
        let combo = egui::ComboBox::from_label(text::print_paper());
        look::drop_down(ui, combo, &mut printing.layout.paper, &[Paper::A4, Paper::Letter], title);
        ui.horizontal(|ui| {
            let side = 1..=usize::from(MOST_ACROSS);
            ui.add(egui::DragValue::new(&mut printing.layout.across).digits().range(side.clone()));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut printing.layout.down).digits().range(side));
            ui.label(text::print_per_page());
        })
        .response
        .on_hover_text(text::print_per_page_hint());

        let ends = self.printing.count > 1 || self.shown_ends();
        let mut solutions = self.printing.layout.solutions && ends;
        let checkbox = egui::Checkbox::new(&mut solutions, text::print_solutions());
        let checkbox = ui.add_enabled(ends, checkbox).on_hover_text(text::print_solutions_hint());
        if checkbox.on_disabled_reason(text::needs_ends()).changed() {
            self.printing.layout.solutions = solutions;
        }
        ui.weak(text::print_pages(self.print_layout().pages(self.printing.count as usize)));

        let refusal = self.print_refusal();
        let button = ui.add_enabled(refusal.is_none(), egui::Button::new(text::print_save()));
        let started = button.on_disabled_reason(refusal.unwrap_or_default()).clicked() && self.print();
        if let Some(error) = &self.prompts.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        started
    }

    fn shown_ends(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.selection().endpoints().is_some())
    }

    /// The layout as it applies: the shown maze has no solution without its ends.
    fn print_layout(&self) -> Layout {
        let solutions = self.printing.layout.solutions && (self.printing.count > 1 || self.shown_ends());
        Layout {
            solutions,
            ..self.printing.layout
        }
    }

    /// Why nothing can be printed, if it cannot.
    fn print_refusal(&self) -> Option<String> {
        if self.printing.writing.is_some() {
            Some(text::writing_pdf().to_owned())
        } else if self.printing.count > 1 {
            self.build_refusal()
        } else {
            (!self.savable()).then(|| text::print_needs_maze().to_owned())
        }
    }

    /// Starts writing the sheets next to the maze. Returns whether it could.
    pub(super) fn print(&mut self) -> bool {
        if self.print_refusal().is_some() {
            return false;
        }
        let job = if self.printing.count > 1 { self.set_job() } else { self.shown_job() };
        let job = match job {
            Ok(job) => job,
            Err(error) => {
                self.prompts.error = Some(error);
                return false;
            }
        };
        let path = PathBuf::from(self.library.save_as.trim()).with_extension("pdf");
        if !self.may_write(&path, false) {
            return false;
        }
        self.prompts.notice = Some(text::writing_pdf().to_owned());
        self.printing.writing = Some(Writing::start(job, path));
        true
    }

    /// The maze shown, however it came to be; only one made here and not changed since has a code.
    fn shown_job(&self) -> Result<Job, String> {
        let session = self.session.as_ref().ok_or_else(|| text::print_needs_maze().to_owned())?;
        let maze = session.canvas.maze().clone();
        let layout = self.print_layout();
        let ends = session.selection().endpoints();
        let route = ends.map(|ends| route_between(&maze, ends)).unwrap_or_default();
        if layout.solutions && route.is_empty() {
            return Err(text::print_no_route().to_owned());
        }
        let grid = format!("{} {}x{}", maze.unit_shape, maze.rows(), maze.cols());
        let caption = if let Some(recipe) = &session.recipe {
            format!("{grid} {}, seed {}", recipe.options.generator, recipe.options.seed)
        } else {
            let name = Path::new(self.library.save_as.trim()).file_stem().unwrap_or_default();
            format!("{}: {grid}", name.to_string_lossy())
        };
        let code = self.maze_code().map(str::to_owned);
        Ok(Job::of_one(
            Entry {
                maze,
                ends,
                route,
                caption,
                code,
            },
            layout,
        ))
    }

    /// New mazes from the Build settings, one seed each, from the ends picked for them if there are any.
    fn set_job(&self) -> Result<Job, String> {
        let mut form = self.forms.create.clone();
        let (blank, _) = form.blank().map_err(|error| error.to_string())?;
        let (mut starts, goal) = self.own_picks();
        starts.retain(|&node| blank[node] == BLOCK);
        let goal = goal.filter(|&node| blank[node] == BLOCK);
        if starts.is_empty() {
            starts.extend(form.symmetry_here().start_cell(&blank).or_else(|| start_cell(&blank)));
        }
        let options = form.options();
        let title = options.generator.title();
        if starts.is_empty() {
            return Err(text::print_needs_maze().to_owned());
        }
        if options.generator.needs_destination() && goal.is_none() {
            return Err(text::generator_needs_goal(&title));
        }
        if let Some(reason) = options.generator.refusal(&blank, starts.len()) {
            return Err(text::generator_refused(&title, &reason));
        }
        if let Some(refusal) = options.symmetry_refusal(&blank, &starts, goal) {
            return Err(text::symmetry_refused(&refusal));
        }
        let level = form.difficulty.filter(|_| !form.keep_seed);
        if !form.keep_seed {
            form.seed = Random::fresh_seed();
        }
        let (seed, size) = (form.seed, (form.rows, form.cols));
        let cell = |node: &crate::maze::Node| (node.row, node.col);
        let (picked, aim) = (starts.iter().map(cell).collect::<Vec<_>>(), goal.as_ref().map(cell));
        let coded = maze_code::holds(&form);
        let recipe: Recipe = Box::new(move |seed| {
            let form = CreateForm { seed, ..form.clone() };
            (coded.then(|| maze_code::encode(&form, &picked, aim)), form.options())
        });
        let set = Set {
            blank,
            size,
            starts,
            goal,
            level,
            recipe,
        };
        Ok(Job::of_set(set, seed, self.printing.count.min(most(&self.forms.create)), self.print_layout()))
    }

    /// Goes on with the sheets being written, and saves them, or offers them as a download, once they are done.
    pub(super) fn tick_printing(&mut self, ctx: &egui::Context) {
        let Some(writing) = &mut self.printing.writing else { return };
        let written = match writing.go_on() {
            Err(Ok(wait)) => return ctx.request_repaint_after(wait),
            Err(Err(error)) => Err(error.to_string()),
            Ok(printed) => write_bytes(&writing.path, &printed.bytes)
                .map(|()| {
                    let missed = Some(printed.missed).filter(|&missed| missed > 0);
                    let missed = missed.map(|missed| format!(" {}", text::print_missed(missed)));
                    text::exported(&writing.path) + &missed.unwrap_or_default()
                })
                .map_err(|error| text::could_not_write(&writing.path, &error)),
        };
        self.printing.writing = None;
        self.prompts.notice = None;
        match written {
            Ok(notice) => self.prompts.notice = Some(notice),
            Err(error) => self.prompts.error = Some(error),
        }
    }

    /// Waits for the sheets being written.
    #[cfg(test)]
    pub(super) fn finish_printing(&mut self) {
        let ctx = egui::Context::default();
        let start = std::time::Instant::now();
        while self.printing.writing.is_some() {
            assert!(start.elapsed() < Duration::from_secs(60), "the sheets take too long");
            self.tick_printing(&ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Launch, Options, settings};
    use super::*;
    use crate::cli::GenerateArgs;
    use crate::engine::GeneratorKind;
    use crate::maze::{OPEN, Terrain, UnitShape};
    use clap::Parser;

    /// An app on a 9 by 9 square grid of seed 3, exporting into a folder of the test's own.
    fn app(name: &str) -> (App, PathBuf) {
        let folder = std::env::temp_dir().join(format!("amazeing-print-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let options = Options {
            maze: None,
            scheme: None,
            launch: Launch::Open,
        };
        let mut app = App::new(options, settings::Settings::default());
        let create = &mut app.forms.create;
        (create.shape, create.rows, create.cols) = (UnitShape::Square, 9, 9);
        (create.seed, create.keep_seed) = (3, true);
        assert!(app.new_grid());
        app.library.save_as = folder.join("made.maze").display().to_string();
        (app, folder)
    }

    fn printed(app: &mut App, folder: &Path) -> Vec<u8> {
        assert!(app.print(), "{:?}", app.prompts.error);
        assert!(app.print_refusal().is_some(), "one at a time");
        app.finish_printing();
        assert_eq!(app.prompts.notice, Some(text::exported(&folder.join("made.pdf"))));
        let bytes = std::fs::read(folder.join("made.pdf")).unwrap();
        std::fs::remove_file(folder.join("made.pdf")).unwrap();
        bytes
    }

    fn holds(bytes: &[u8], text: &str) -> bool {
        bytes.windows(text.len()).any(|window| window == text.as_bytes())
    }

    /// What the command line prints for the same grid and seed.
    fn from_command_line(folder: &Path, more: &[&str]) -> Vec<u8> {
        let output = folder.join("cli.pdf");
        let grid = ["generate", "--shape", "square", "--rows", "9", "--cols", "9", "--seed", "3", "-o"];
        let args = grid.into_iter().chain([output.to_str().unwrap()]).chain(more.iter().copied());
        crate::app::generate::run(&GenerateArgs::parse_from(args));
        std::fs::read(output).unwrap()
    }

    #[test]
    fn a_sheet_is_the_command_lines_for_the_same_settings() {
        let (mut app, folder) = app("same");
        app.printing.count = 5;
        (app.printing.layout.across, app.printing.layout.down) = (2, 2);
        (app.printing.layout.paper, app.printing.layout.solutions) = (Paper::Letter, true);
        let set = printed(&mut app, &folder);
        let options = ["--count", "5", "--per-page", "2x2", "--paper", "letter", "--solution"];
        assert!(set == from_command_line(&folder, &options), "a set");
        assert!(app.session().draft(), "the grid shown is left alone");

        app.generate_maze(false);
        app.printing = Printing::default();
        let one = printed(&mut app, &folder);
        assert!(holds(&one, "seed=3") && one == from_command_line(&folder, &[]), "the maze shown");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_drawn_maze_prints_without_a_code_and_a_solution_needs_a_route() {
        let (mut app, folder) = app("drawn");
        assert!(!app.print(), "a blank grid is no maze");
        app.generate_maze(false);
        let wall = (0..9)
            .flat_map(|row| (0..9).map(move |col| (row, col)))
            .find(|&(row, col)| app.session().canvas.maze().data[row][col] == BLOCK);
        app.session_mut().paint(wall.unwrap(), OPEN, Terrain::Plain);
        let drawn = printed(&mut app, &folder);
        assert!(holds(&drawn, "made: square 9x9") && !holds(&drawn, "seed"));

        app.printing.layout.solutions = true;
        assert!(holds(&printed(&mut app, &folder), "Solution: made"));
        let (start, goal) = app.session().selection().endpoints().unwrap();
        let beside: Vec<_> = start
            .neighbours_open_iter(app.session().canvas.maze(), &UnitShape::Square)
            .collect();
        assert!(!beside.contains(&goal));
        for node in beside {
            app.session_mut().paint((node.row, node.col), BLOCK, Terrain::Plain);
        }
        assert!(!app.print());
        assert_eq!(app.prompts.error.as_deref(), Some(text::print_no_route()));
        app.session_mut().clear_selection();
        assert_eq!(app.print_layout().pages(1), 1, "no ends, no solution");
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_set_keeps_the_ends_picked_and_a_method_that_heads_for_a_goal_needs_one() {
        let (mut app, folder) = app("ends");
        app.printing.count = 2;
        app.forms.create.generator = GeneratorKind::AStar;
        assert!(app.print_refusal().is_some() && !app.print());
        app.session_mut().pick_for_generation((1, 1), false);
        app.session_mut().pick_for_generation((7, 7), true);
        let set = printed(&mut app, &folder);
        assert!(holds(&set, "seed=3;start=1,1;goal=7,7") && holds(&set, "seed=4;start=1,1;goal=7,7"));

        // An outline picture is in no code, but still prints.
        app.forms.create.generator = GeneratorKind::Dfs;
        let black = image::RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 0, 255]));
        let mut png = std::io::Cursor::new(vec![]);
        black.write_to(&mut png, image::ImageFormat::Png).unwrap();
        app.forms.create.mask_data = Some(png.into_inner().into());
        let cut = printed(&mut app, &folder);
        assert!(holds(&cut, "dfs, seed 4") && !holds(&cut, "seed="));
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn another_file_is_replaced_only_when_asked_twice() {
        let (mut app, folder) = app("twice");
        app.generate_maze(false);
        std::fs::write(folder.join("made.pdf"), "other").unwrap();
        assert!(!app.print() && app.prompts.error.is_some());
        assert!(app.print());
        app.finish_printing();
        assert!(std::fs::read(folder.join("made.pdf")).unwrap().starts_with(b"%PDF"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
