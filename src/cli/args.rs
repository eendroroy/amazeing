use crate::engine::{GeneratorKind, Level, SolverKind};
use crate::maze::{UnitShape, Wrap};
use clap::builder::Styles;
use clap::builder::styling::Color::Ansi;
use clap::builder::styling::{
    AnsiColor::{Blue, Cyan, Green, Red, Yellow},
    Style,
};
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::fmt::Display;
use std::path::PathBuf;
use std::str::FromStr;

pub const CLAP_STYLE: Styles = Styles::styled()
    .header(Style::new().bold().fg_color(Some(Ansi(Green))))
    .usage(Style::new().bold().fg_color(Some(Ansi(Green))))
    .literal(Style::new().fg_color(Some(Ansi(Blue))).bold())
    .placeholder(Style::new().fg_color(Some(Ansi(Cyan))))
    .error(Style::new().fg_color(Some(Ansi(Red))).bold())
    .valid(Style::new().fg_color(Some(Ansi(Green))))
    .invalid(Style::new().fg_color(Some(Ansi(Yellow))));

fn shape(value: &str) -> Result<UnitShape, String> {
    value.parse()
}

/// Create and solve mazes. Without a command, opens the window.
///
/// See https://eendroroy.github.io/amazeing for more details
#[derive(Debug, Clone, Parser)]
#[command(version, about, long_about, styles=CLAP_STYLE)]
pub struct AmazeingArgs {
    #[clap(subcommand)]
    pub command: Option<ArgCommand>,

    /// Maze file to open
    pub maze: Option<PathBuf>,

    /// Color file (.toml) path
    #[clap(global = true, long, short = 'C', display_order = 100, value_name = "Colors.toml")]
    pub colors: Option<PathBuf>,

    /// Print no notes, and no seed after `generate`; errors still show
    #[clap(global = true, long, short = 'q', display_order = 101)]
    pub quiet: bool,
}

#[derive(Debug, Clone, PartialEq, Subcommand)]
pub enum ArgCommand {
    /// Open the window on Build
    Build(BuildArgs),
    /// Open the window on Solve
    Solve(SolveArgs),
    /// Write a new maze file, without opening a window
    Generate(GenerateArgs),
    /// Solve a maze file and print statistics, without opening a window
    Report(ReportArgs),
    /// Draw a maze as SVG, PNG, GIF or PDF, or write it as a micromouse map, without opening a window
    Export(ExportArgs),
    /// List the shapes, generators, solvers or themes, with what each is
    List(ListArgs),
    /// Draw a theme preview as SVG, without opening a window
    ThemePreview(ThemePreviewArgs),
    /// Draw a shape preview as SVG, without opening a window
    ShapePreview(ShapePreviewArgs),
    /// Draw a maze preview as SVG, without opening a window
    MazePreview(MazePreviewArgs),
}

/// `maze-preview`: one maze, or every built-in sample.
#[derive(Debug, Clone, PartialEq, Parser)]
pub struct MazePreviewArgs {
    /// A maze file, or a built-in sample by name; every built-in sample when left out
    #[clap(value_name = "MAZE")]
    pub maze: Option<PathBuf>,

    /// With MAZE, the SVG to write; without it, the folder [default: docs/assets/mazes]
    #[clap(short, long, value_name = "PATH")]
    pub output: Option<PathBuf>,

    /// Write into the current folder instead
    #[clap(long, conflicts_with = "output")]
    pub here: bool,
}

/// `shape-preview`: one shape, or every shape.
#[derive(Debug, Clone, PartialEq, Parser)]
pub struct ShapePreviewArgs {
    /// A cell shape to preview, such as hexagon; every shape when left out
    #[clap(value_name = "SHAPE", value_parser = shape)]
    pub shape: Option<UnitShape>,

    /// With SHAPE, the SVG to write; without it, the folder [default: docs/assets/shapes]
    #[clap(short, long, value_name = "PATH")]
    pub output: Option<PathBuf>,

    /// Write into the current folder instead
    #[clap(long, conflicts_with = "output")]
    pub here: bool,
}

/// `theme-preview`: one scheme file, or every built-in theme.
#[derive(Debug, Clone, PartialEq, Parser)]
pub struct ThemePreviewArgs {
    /// A scheme file to preview; every built-in theme when left out
    #[clap(value_name = "FILE")]
    pub file: Option<PathBuf>,

    /// With FILE, the SVG to write; without it, the folder [default: docs/assets/themes]
    #[clap(short, long, value_name = "PATH")]
    pub output: Option<PathBuf>,

    /// Write into the current folder instead
    #[clap(long, conflicts_with = "output")]
    pub here: bool,
}

/// What `list` shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ListKind {
    Shapes,
    Generators,
    Solvers,
    Themes,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct ListArgs {
    /// What to list
    #[clap(value_enum)]
    pub kind: ListKind,

    /// Print JSON: an array of objects
    #[clap(long)]
    pub json: bool,
}

/// The two ends of a route, given together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Args)]
pub struct Ends {
    /// Zero-based ROW,COL cell to start from
    #[clap(long, value_name = "ROW,COL", requires = "goal")]
    pub start: Option<SolveCoordinate>,

    /// Zero-based ROW,COL cell to reach
    #[clap(long, value_name = "ROW,COL", requires = "start")]
    pub goal: Option<SolveCoordinate>,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct BuildArgs {
    /// A cell shape, such as square, hexagon or deltoidal
    #[clap(long, value_parser = shape)]
    pub shape: Option<UnitShape>,

    /// Join the left and right edges (horizontal: a cylinder) or all four (both: a torus); square, hexagon and triangle
    #[clap(long, value_enum)]
    pub wrap: Option<Wrap>,

    /// Lay tunnels under about this percent of straight passages, so passages cross (flat square and hexagon grids)
    #[clap(long, value_name = "PERCENT", value_parser = clap::value_parser!(u8).range(0..=100))]
    pub weave: Option<u8>,

    /// Stack this many floors of the maze, joined by stairs (flat square and hexagon grids)
    #[clap(long, value_parser = clap::value_parser!(u8).range(1..=8))]
    pub floors: Option<u8>,

    /// Cut the grid to a built-in shape (flat grids of one floor)
    #[clap(long, value_name = "SHAPE", conflicts_with = "text")]
    pub outline: Option<crate::engine::outline::Silhouette>,

    /// Cut the grid to these letters, at most 24 (flat grids of one floor)
    #[clap(long, value_name = "LETTERS")]
    pub text: Option<String>,

    /// Make one half and copy it onto the other: left to right in a mirror, or turned half way round (whole, flat grids
    /// of one floor; not every shape can)
    #[clap(long, value_enum)]
    pub symmetry: Option<crate::engine::Symmetry>,

    /// Stairs between each floor and the next
    #[clap(long, value_parser = clap::value_parser!(u8).range(1..=20))]
    pub stairs: Option<u8>,

    /// Rows of the area to cover
    #[clap(long, value_parser = clap::value_parser!(u32).range(1..=1000))]
    pub rows: Option<u32>,

    /// Columns of the area to cover
    #[clap(long, value_parser = clap::value_parser!(u32).range(1..=1000))]
    pub cols: Option<u32>,

    #[clap(long, value_enum)]
    pub generator: Option<GeneratorKind>,

    /// Repeat a maze: the same seed and settings give the same result
    #[clap(long)]
    pub seed: Option<u32>,

    /// Zero-based ROW,COL cell to start from; with --goal, the maze is made at once (needs --rows and --cols)
    #[clap(long, value_name = "ROW,COL", requires_all = ["goal", "rows", "cols"])]
    pub start: Option<SolveCoordinate>,

    /// Zero-based ROW,COL cell to reach
    #[clap(long, value_name = "ROW,COL", requires = "start")]
    pub goal: Option<SolveCoordinate>,

    /// Routes between start and goal besides the first, at most this many
    #[clap(long, value_name = "N", value_parser = clap::value_parser!(u8).range(0..=10))]
    pub routes: Option<u8>,

    /// Watch the maze being made
    #[clap(long, requires = "start")]
    pub watch: bool,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct SolveArgs {
    /// Maze file to open
    pub maze: PathBuf,

    #[clap(flatten)]
    pub ends: Ends,

    /// Solvers, separated by commas: the first is the chosen one, up to eight more are compared
    #[clap(long, value_enum, value_delimiter = ',', requires = "start")]
    pub solver: Vec<SolverKind>,

    /// Heuristics, separated by commas, one for each solver in the order of --solver (a solver that uses none
    /// ignores its own); the last one given repeats [default: auto]
    #[clap(long, value_enum, value_delimiter = ',', requires = "solver")]
    pub heuristic: Vec<ArgHeuristic>,

    /// Watch the run
    #[clap(long, requires = "start")]
    pub watch: bool,

    /// Open the statistics window
    #[clap(long, requires = "start")]
    pub stats: bool,
}

/// The grid `generate` covers: its shape, size, floors and outline, and how its passages cross.
#[derive(Debug, Clone, PartialEq, Parser)]
pub struct GridArgs {
    /// A cell shape, such as square, hexagon or deltoidal
    #[clap(long, default_value = "square", value_parser = shape)]
    pub shape: UnitShape,

    /// Join the left and right edges (horizontal: a cylinder) or all four (both: a torus); square, hexagon and triangle
    #[clap(long, value_enum, default_value_t)]
    pub wrap: Wrap,

    /// Lay tunnels under about this percent of straight passages, so passages cross (flat square and hexagon grids)
    #[clap(long, value_name = "PERCENT", default_value_t = 0, value_parser = clap::value_parser!(u8).range(0..=100))]
    pub weave: u8,

    /// Stack this many floors of the maze, joined by stairs (flat square and hexagon grids)
    #[clap(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=8))]
    pub floors: u8,

    /// Cut the grid to a built-in shape (flat grids of one floor)
    #[clap(long, value_name = "SHAPE", conflicts_with = "text")]
    pub outline: Option<crate::engine::outline::Silhouette>,

    /// Cut the grid to these letters, at most 24 (flat grids of one floor)
    #[clap(long, value_name = "LETTERS")]
    pub text: Option<String>,

    /// Make one half and copy it onto the other: left to right in a mirror, or turned half way round (whole, flat grids
    /// of one floor; not every shape can)
    #[clap(long, value_enum, default_value_t)]
    pub symmetry: crate::engine::Symmetry,

    /// Stairs between each floor and the next
    #[clap(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=20))]
    pub stairs: u8,

    /// Rows of the area to cover
    #[clap(long, value_parser = clap::value_parser!(u32).range(1..=1000))]
    pub rows: u32,

    /// Columns of the area to cover
    #[clap(long, value_parser = clap::value_parser!(u32).range(1..=1000))]
    pub cols: u32,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct GenerateArgs {
    /// Maze file to write
    #[clap(long, short)]
    pub output: PathBuf,

    #[clap(flatten)]
    pub grid: GridArgs,

    #[clap(long, value_enum, default_value_t)]
    pub generator: GeneratorKind,

    /// Repeat a maze: the same seed and settings give the same result
    #[clap(long)]
    pub seed: Option<u32>,

    /// Try up to 32 seeds, from --seed on, for a maze of this difficulty, walked from the middle to the farthest cell
    #[clap(long, value_enum)]
    pub difficulty: Option<Level>,

    /// Mazes to make, from --seed on, one seed each; more than one needs a .pdf --output
    #[clap(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..=i64::from(crate::sheet::MOST)))]
    pub count: u32,

    #[clap(flatten)]
    pub sheet: SheetArgs,
}

/// Paper for printable sheets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum Paper {
    /// 210 × 297 mm
    #[default]
    A4,
    /// 8.5 × 11 inches
    Letter,
}

/// How mazes are laid out in a .pdf output.
#[derive(Debug, Clone, PartialEq, Args)]
pub struct SheetArgs {
    /// Paper size of a .pdf output
    #[clap(long, value_enum, default_value_t)]
    pub paper: Paper,

    /// Mazes across and down each page of a .pdf output, as COLSxROWS (1 to 6 each)
    #[clap(long, value_name = "COLSxROWS", default_value = "1x1", value_parser = per_page)]
    pub per_page: (u8, u8),

    /// Add pages with each maze's route from start to goal after the mazes of a .pdf output
    #[clap(long)]
    pub solution: bool,
}

fn per_page(text: &str) -> Result<(u8, u8), String> {
    let bad = || format!("'{text}' is not COLSxROWS, such as 2x3, with each 1 to 6");
    let (across, down) = text.split_once(['x', 'X']).ok_or_else(bad)?;
    let (across, down): (u8, u8) = (across.trim().parse().map_err(|_| bad())?, down.trim().parse().map_err(|_| bad())?);
    let most = 1..=crate::sheet::MOST_ACROSS;
    if most.contains(&across) && most.contains(&down) {
        Ok((across, down))
    } else {
        Err(bad())
    }
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct ReportArgs {
    /// Maze file to solve
    pub maze: PathBuf,

    #[clap(long, value_name = "ROW,COL")]
    pub start: SolveCoordinate,

    #[clap(long, value_name = "ROW,COL")]
    pub goal: SolveCoordinate,

    #[clap(long, value_enum, default_value_t)]
    pub solver: SolverKind,

    /// Heuristic for a solver that uses one
    #[clap(long, value_enum, default_value_t = ArgHeuristic::Auto)]
    pub heuristic: ArgHeuristic,

    /// Print JSON: one object with every figure
    #[clap(long)]
    pub json: bool,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct ExportArgs {
    /// Maze file to draw
    pub maze: PathBuf,

    /// .svg, .png, .gif or .pdf file to write, or .txt for a micromouse map
    #[clap(long, short)]
    pub output: PathBuf,

    /// Draw passages as cells and walls as lines between them
    #[clap(long, group = "wall_style")]
    pub thin_walls: bool,
    /// Draw only walls, using the passage cell colors
    #[clap(long, group = "wall_style", conflicts_with = "thin_walls")]
    pub walls_only: bool,

    /// How thick thin walls are, in pixels: 0.5 to 10
    #[clap(long, value_name = "PIXELS", default_value_t = 3.0, value_parser = wall_width, requires = "wall_style")]
    pub wall_width: f32,

    /// Leave out the bars that mark passages across a wrapped grid's joined edges
    #[clap(long)]
    pub no_seam_marks: bool,

    /// Effects to draw into a GIF, comma-separated: torch, ripple (as colour), trail, reveal, flow, frontier,
    /// backtrack, beacon, calm; pop moves cells and is left out
    #[clap(long, value_enum, value_delimiter = ',', value_name = "EFFECTS")]
    pub effects: Vec<ArgEffect>,

    /// How far the effects reach and how strong they are: 0.5 to 2.0
    #[clap(long, value_name = "AMOUNT", default_value_t = 1.0, value_parser = strength, requires = "effects")]
    pub strength: f32,

    #[clap(flatten)]
    pub ends: Ends,

    #[clap(flatten)]
    pub sheet: SheetArgs,
}

fn strength(value: &str) -> Result<f32, String> {
    let strength: f32 = value.trim().parse().map_err(|_| "expected a number".to_owned())?;
    let range = crate::gui::effects::STRENGTHS;
    if range.contains(&strength) {
        Ok(strength)
    } else {
        Err(format!("must be from {} to {}", range.start(), range.end()))
    }
}

fn wall_width(value: &str) -> Result<f32, String> {
    let width: f32 = value.trim().parse().map_err(|_| "expected a number of pixels".to_owned())?;
    let range = crate::geometry::walls::WALL_WIDTHS;
    if range.contains(&width) {
        Ok(width)
    } else {
        Err(format!("must be from {} to {}", range.start(), range.end()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolveCoordinate {
    pub row: usize,
    pub col: usize,
}

impl FromStr for SolveCoordinate {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (row, col) = value.split_once(',').ok_or("expected zero-based ROW,COL")?;
        let row = row.trim().parse().map_err(|_| "row must be a non-negative integer")?;
        let col = col.trim().parse().map_err(|_| "column must be a non-negative integer")?;
        Ok(Self { row, col })
    }
}

#[derive(Debug, Clone, PartialEq, ValueEnum, Default)]
pub enum ArgWeightDirection {
    #[clap(alias = "f")]
    Forward,
    #[clap(alias = "b")]
    #[default]
    Backward,
}

impl Display for ArgWeightDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgWeightDirection::Forward => write!(f, "forward"),
            ArgWeightDirection::Backward => write!(f, "backward"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, ValueEnum, Default)]
pub enum ArgHeuristic {
    #[clap(alias = "m")]
    Manhattan,
    #[clap(alias = "e")]
    Euclidean,
    #[clap(alias = "c")]
    Chebyshev,
    #[clap(alias = "o")]
    Octile,
    /// Hexagonal (odd-r offset) distance. Exact for hexagon grids.
    #[clap(alias = "x")]
    Hex,
    #[default]
    #[clap(alias = "d")]
    Dijkstra,
    /// Straight line between cell centres. Safe on every shape.
    #[clap(alias = "g")]
    Geometric,
    /// The strongest safe estimate for the shape.
    #[clap(alias = "a")]
    Auto,
    /// The cheapest costs from a few far-apart cells, walls and terrain included. Safe on every maze.
    #[clap(alias = "l")]
    Landmarks,
}

impl ArgHeuristic {
    /// The name shown in the app; `Display` gives the id the CLI reads.
    pub fn title(&self) -> String {
        crate::engine::title_case(&self.to_string())
    }
}

impl Display for ArgHeuristic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgHeuristic::Manhattan => write!(f, "manhattan"),
            ArgHeuristic::Euclidean => write!(f, "euclidean"),
            ArgHeuristic::Chebyshev => write!(f, "chebyshev"),
            ArgHeuristic::Octile => write!(f, "octile"),
            ArgHeuristic::Hex => write!(f, "hex"),
            ArgHeuristic::Dijkstra => write!(f, "dijkstra"),
            ArgHeuristic::Geometric => write!(f, "geometric"),
            ArgHeuristic::Auto => write!(f, "auto"),
            ArgHeuristic::Landmarks => write!(f, "landmarks"),
        }
    }
}

/// The effect names kept in presets and taken by `--effects`: the light and the ripples around the newest cell,
/// then the effects along the run, then Calm.
#[derive(Debug, Clone, Copy, PartialEq, ValueEnum)]
pub enum ArgEffect {
    /// Cells fade toward the background away from the newest cell.
    #[clap(alias = "t")]
    Torch,
    /// Rings of light and shade travel out from each newly reached cell, pushing cells gently aside where
    /// cells may move.
    Ripple,
    /// Along the run: newly reached cells keep a fading glow in the accent.
    Trail,
    /// Fade between cell colours during watched runs. Not drawn in standalone GIFs.
    CellTransitions,
    /// Along the run: newly reached cells grow to full size.
    Pop,
    /// Along the run: cells not reached yet sit sunk toward the background.
    Reveal,
    /// Along the run: a bright band travels along the found route.
    Flow,
    /// Along the run: cells a run is done with that still have an unreached open cell beside them glow softly.
    Frontier,
    /// Along the run: cells the run stepped back past turn a muted grey.
    Backtrack,
    /// A soft halo in the accent around the start and the goal; still under Calm.
    Beacon,
    /// Calm: keeps the effects that only change colours and leaves out the ripples, pop and flow, which move.
    Calm,
}

impl Display for ArgEffect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgEffect::Torch => write!(f, "torch"),
            ArgEffect::Ripple => write!(f, "ripple"),
            ArgEffect::Trail => write!(f, "trail"),
            ArgEffect::CellTransitions => write!(f, "cell-transitions"),
            ArgEffect::Pop => write!(f, "pop"),
            ArgEffect::Reveal => write!(f, "reveal"),
            ArgEffect::Flow => write!(f, "flow"),
            ArgEffect::Frontier => write!(f, "frontier"),
            ArgEffect::Backtrack => write!(f, "backtrack"),
            ArgEffect::Beacon => write!(f, "beacon"),
            ArgEffect::Calm => write!(f, "calm"),
        }
    }
}

/// The outline `--outline` or `--text` asks for, if either.
pub(crate) fn outline_of(
    outline: Option<crate::engine::outline::Silhouette>,
    text: &Option<String>,
) -> Option<crate::engine::outline::Outline> {
    use crate::engine::outline::Outline;
    outline.map(Outline::Shape).or_else(|| text.clone().map(Outline::Text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    fn parse(args: &[&str]) -> Result<AmazeingArgs, clap::Error> {
        AmazeingArgs::try_parse_from(["amazeing"].iter().chain(args))
    }

    fn command(args: &[&str]) -> ArgCommand {
        parse(args).unwrap().command.unwrap()
    }

    #[test]
    fn no_command_means_the_window() {
        assert!(parse(&[]).unwrap().command.is_none());
        let parsed = parse(&["-C", "c.toml", "a.maze"]).unwrap();
        assert!(parsed.command.is_none());
        assert_eq!(parsed.maze, Some(PathBuf::from("a.maze")));
        assert_eq!(parsed.colors, Some(PathBuf::from("c.toml")));
    }

    #[test]
    fn colors_go_with_a_command() {
        let parsed = parse(&["--colors", "c.toml", "build"]).unwrap();
        assert!(matches!(parsed.command, Some(ArgCommand::Build(_))));
        assert_eq!(parsed.colors, Some(PathBuf::from("c.toml")));
    }

    #[test]
    fn build_needs_a_size_to_place_the_ends() {
        assert!(parse(&["build", "--start", "0,0"]).is_err());
        assert!(parse(&["build", "--rows", "5", "--cols", "5", "--start", "0,0"]).is_err());
        assert!(parse(&["build", "--rows", "5", "--cols", "5", "--start", "0,0", "--goal", "4,4", "--watch"]).is_ok());
        assert!(parse(&["build", "--watch"]).is_err());
        assert!(parse(&["build", "--routes", "11"]).is_err());
        assert!(matches!(command(&["build", "--routes", "10"]), ArgCommand::Build(_)));
    }

    #[test]
    fn theme_preview_takes_one_file_and_an_output_or_here() {
        let ArgCommand::ThemePreview(all) = command(&["theme-preview"]) else {
            panic!("theme-preview")
        };
        assert_eq!((all.file, all.output, all.here), (None, None, false));
        let ArgCommand::ThemePreview(one) = command(&["theme-preview", "my.toml", "-o", "out/mine.svg"]) else {
            panic!("theme-preview")
        };
        assert_eq!(one.file, Some(PathBuf::from("my.toml")));
        assert_eq!(one.output, Some(PathBuf::from("out/mine.svg")));
        let ArgCommand::ThemePreview(here) = command(&["theme-preview", "--here"]) else {
            panic!("theme-preview")
        };
        assert!(here.here);
        assert!(parse(&["theme-preview", "my.toml", "--here", "-o", "x.svg"]).is_err());
        assert!(parse(&["theme-preview", "a.toml", "b.toml"]).is_err());
    }

    #[test]
    fn shape_preview_takes_one_shape_and_an_output_or_here() {
        let ArgCommand::ShapePreview(all) = command(&["shape-preview"]) else {
            panic!("shape-preview")
        };
        assert_eq!((all.shape, all.output, all.here), (None, None, false));
        let ArgCommand::ShapePreview(one) = command(&["shape-preview", "cairo", "-o", "out/c.svg"]) else {
            panic!("shape-preview")
        };
        assert_eq!(one.shape, Some(UnitShape::Cairo));
        assert_eq!(one.output, Some(PathBuf::from("out/c.svg")));
        assert!(parse(&["shape-preview", "blob"]).is_err());
        assert!(parse(&["shape-preview", "--here", "-o", "x.svg"]).is_err());
    }

    #[test]
    fn maze_preview_takes_one_maze_and_an_output_or_here() {
        let ArgCommand::MazePreview(all) = command(&["maze-preview"]) else {
            panic!("maze-preview")
        };
        assert_eq!((all.maze, all.output, all.here), (None, None, false));
        let ArgCommand::MazePreview(one) = command(&["maze-preview", "a.maze", "-o", "out/a.svg"]) else {
            panic!("maze-preview")
        };
        assert_eq!(one.maze, Some(PathBuf::from("a.maze")));
        assert_eq!(one.output, Some(PathBuf::from("out/a.svg")));
        assert!(parse(&["maze-preview", "--here", "-o", "x.svg"]).is_err());
        assert!(parse(&["maze-preview", "a.maze", "b.maze"]).is_err());
    }

    #[test]
    fn solve_takes_a_list_of_solvers() {
        let ArgCommand::Solve(solve) =
            command(&["solve", "a.maze", "--start", "0,0", "--goal", "1,2", "--solver", "a-star,bfs,dfs"])
        else {
            panic!("expected solve");
        };
        assert_eq!(solve.solver, [SolverKind::AStar, SolverKind::Bfs, SolverKind::Dfs]);
        assert!(parse(&["solve", "a.maze", "--start", "0,0"]).is_err());
        assert!(parse(&["solve", "a.maze", "--watch"]).is_err());
        assert!(parse(&["solve"]).is_err());
    }

    #[test]
    fn walls_only_export_accepts_width_and_rejects_conflicting_view() {
        let base = ["export", "a.maze", "-o", "a.png", "--walls-only"];
        let with = |extra: &[&str]| parse(&base.iter().chain(extra).copied().collect::<Vec<_>>());
        let Some(ArgCommand::Export(args)) = with(&["--wall-width", "6"]).unwrap().command else {
            panic!()
        };
        assert!(args.walls_only && !args.thin_walls);
        assert_eq!(args.wall_width, 6.0);
        assert!(with(&["--thin-walls"]).is_err());
    }

    #[test]
    fn export_ends_go_together() {
        let base = ["export", "a.maze", "-o", "a.svg"];
        let with = |extra: &[&'static str]| parse(&base.iter().chain(extra).copied().collect::<Vec<_>>());
        assert!(with(&["--start", "0,0", "--goal", "1,2"]).is_ok());
        assert_eq!(with(&["--start", "0,0"]).unwrap_err().kind(), ErrorKind::MissingRequiredArgument);
        for value in ["1", "1,", ",2", "-1,2", "1,2,3", "x,2", "1.5,2"] {
            assert!(with(&["--goal", "0,0", "--start", value]).is_err(), "{value}");
        }
    }

    #[test]
    fn removed_commands_are_not_commands() {
        for name in ["gui", "compare", "play"] {
            assert!(parse(&[name]).unwrap().command.is_none(), "{name}");
        }
    }

    #[test]
    fn export_takes_effects_and_their_strength() {
        let base = ["export", "a.maze", "-o", "a.gif", "--start", "0,0", "--goal", "1,2"];
        let with = |extra: &[&'static str]| parse(&base.iter().chain(extra).copied().collect::<Vec<_>>());
        let Some(ArgCommand::Export(args)) = with(&["--effects", "torch,ripple,flow,calm", "--strength", "1.5"])
            .unwrap()
            .command
        else {
            panic!("an export");
        };
        assert_eq!(args.effects, [ArgEffect::Torch, ArgEffect::Ripple, ArgEffect::Flow, ArgEffect::Calm]);
        for removed in
            ["glow", "magnify", "fish-eye", "ripple-colour", "ripple-shape", "chromatic-wave", "gravity-well"]
        {
            assert!(with(&["--effects", removed]).is_err(), "{removed}");
        }
        assert_eq!(args.strength, 1.5);
        assert_eq!(with(&["--strength", "1.5"]).unwrap_err().kind(), ErrorKind::MissingRequiredArgument);
        assert!(with(&["--effects", "torch", "--strength", "3"]).is_err());
        assert!(with(&["--effects", "sparkle"]).is_err());
    }
}
