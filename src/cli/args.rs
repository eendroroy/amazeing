use crate::engine::{DEFAULT_WEIGHT, MAX_WEIGHT};
use crate::engine::{GeneratorKind, HeatKind, SolverKind};
use crate::maze::UnitShape;
use clap::builder::Styles;
use clap::builder::styling::Color::Ansi;
use clap::builder::styling::{
    AnsiColor::{Blue, Cyan, Green, Red, Yellow},
    Style,
};
use clap::{Parser, Subcommand, ValueEnum};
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

fn positive_number(value: &str) -> Result<f32, &'static str> {
    value
        .parse()
        .ok()
        .filter(|number: &f32| number.is_finite() && *number > 0.0)
        .ok_or("expected a number greater than 0")
}

/// Create, solve and edit mazes. Without a command, opens the window.
///
/// See https://eendroroy.github.io/amazeing for more details
#[derive(Debug, Clone, Parser)]
#[command(version, about, long_about, styles=CLAP_STYLE)]
pub struct AmazeingArgs {
    #[clap(subcommand)]
    pub command: Option<ArgCommand>,

    /// Color file (.toml) path
    #[clap(global = true, long, short = 'C', display_order = 100, value_name = "Colors.toml")]
    pub colors: Option<PathBuf>,

    /// Draw maze bound (perimeter)
    #[clap(global = true, long, short = 'P', display_order = 101, default_value_t = false)]
    pub show_perimeter: bool,
}

#[derive(Debug, Clone, PartialEq, Subcommand)]
pub enum ArgCommand {
    /// Open the window (the default)
    #[clap(visible_alias = "G")]
    Gui(GuiArgs),
    /// Export a Maze as SVG, PNG or GIF, without opening a window
    #[clap(visible_alias = "E")]
    Export(ExportArgs),
    /// Generate a maze file, without opening a window
    #[clap(visible_alias = "M")]
    Generate(GenerateArgs),
    /// Solve a maze file and print statistics, without opening a window
    #[clap(visible_alias = "S")]
    Solve(SolveArgs),
    /// Compare generators or solvers over many seeded mazes
    #[clap(visible_alias = "C")]
    Compare(CompareArgs),
}

#[derive(Debug, Clone, Default, PartialEq, Parser)]
pub struct GuiArgs {
    /// Maze file to open
    #[clap(long, short)]
    pub maze: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct ExportArgs {
    /// Maze file path
    #[clap(long, short)]
    pub maze: PathBuf,

    /// .svg, .png or .gif file to write
    #[clap(long, short)]
    pub output: PathBuf,

    /// Most frames of a GIF
    #[clap(long, default_value_t = 200, value_parser = clap::value_parser!(u32).range(1..=2000))]
    pub frames: u32,

    /// Drawing size
    #[clap(long, short = 'Z', default_value_t = 1f32, value_parser = positive_number)]
    pub zoom: f32,

    /// Draw the shortest path from this zero-based ROW,COL cell (needs --end)
    #[clap(long, value_name = "ROW,COL", requires = "end")]
    pub start: Option<SolveCoordinate>,

    /// Draw the shortest path to this zero-based ROW,COL cell (needs --start)
    #[clap(long, value_name = "ROW,COL", requires = "start")]
    pub end: Option<SolveCoordinate>,

    /// Solver for the route
    #[clap(long, value_enum, default_value_t = SolverKind::Bfs, requires = "start")]
    pub solver: SolverKind,
}

fn weight(value: &str) -> Result<f32, String> {
    match value.parse() {
        Ok(weight) if (1.0..=MAX_WEIGHT).contains(&weight) => Ok(weight),
        _ => Err(format!("expected a number from 1 to {MAX_WEIGHT}")),
    }
}

fn shape(value: &str) -> Result<UnitShape, String> {
    value.parse()
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct GenerateArgs {
    /// Maze file to write
    #[clap(long, short)]
    pub output: PathBuf,

    /// triangle, square, rhombus, hexagon, octagon, octagon-square, brick, cairo or herringbone
    #[clap(long, default_value = "square", value_parser = shape)]
    pub shape: UnitShape,

    /// Rows of the area to cover
    #[clap(long, value_parser = clap::value_parser!(u32).range(1..=1000))]
    pub rows: u32,

    /// Columns of the area to cover
    #[clap(long, value_parser = clap::value_parser!(u32).range(1..=1000))]
    pub cols: u32,

    #[clap(long, value_enum, default_value_t)]
    pub generator: GeneratorKind,

    /// Repeat a maze: the same seed and settings give the same result
    #[clap(long)]
    pub seed: Option<u32>,

    /// PNG whose dark pixels give the maze its outline
    #[clap(long)]
    pub mask: Option<PathBuf>,

    /// Zero-based ROW,COL cell to grow from; may be repeated (default: the middle)
    #[clap(long, value_name = "ROW,COL")]
    pub source: Vec<SolveCoordinate>,

    /// Zero-based ROW,COL target for a-star and beam-search
    #[clap(long, value_name = "ROW,COL")]
    pub destination: Option<SolveCoordinate>,

    /// Guide for a-star and beam-search
    #[clap(long, value_enum, default_value_t)]
    pub heuristic: ArgHeuristic,

    /// Randomness added to a-star and beam-search
    #[clap(long, default_value_t = 2)]
    pub jumble: u32,

    /// Cost direction for a-star
    #[clap(long, value_enum, default_value_t)]
    pub weighting: ArgWeightDirection,

    /// Open up to this many extra routes
    #[clap(long, default_value_t = 0)]
    pub extra_loops: usize,

    /// Percentage of dead ends to remove, adding loops
    #[clap(long, default_value_t = 0, value_parser = clap::value_parser!(u8).range(0..=100))]
    pub braid: u8,

    /// Percentage of open cells to take back from the ends of dead ends
    #[clap(long, default_value_t = 0, value_parser = clap::value_parser!(u8).range(0..=100))]
    pub sparse: u8,

    /// How often growing-tree and growing-forest extend their newest cell, in percent
    #[clap(long, default_value_t = 50, value_parser = clap::value_parser!(u8).range(0..=100))]
    pub mix: u8,

    /// Also write an animated .gif of the generation
    #[clap(long)]
    pub gif: Option<PathBuf>,

    /// Drawing size of the GIF
    #[clap(long, short = 'Z', default_value_t = 0.5f32, value_parser = positive_number)]
    pub zoom: f32,

    /// Most frames of the GIF
    #[clap(long, default_value_t = 200, value_parser = clap::value_parser!(u32).range(1..=2000))]
    pub frames: u32,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct SolveArgs {
    /// Maze file to solve
    #[clap(long, short)]
    pub maze: PathBuf,

    /// Zero-based ROW,COL cell to start from
    #[clap(long, value_name = "ROW,COL")]
    pub start: SolveCoordinate,

    /// Zero-based ROW,COL cell to reach
    #[clap(long, value_name = "ROW,COL")]
    pub end: SolveCoordinate,

    #[clap(long, value_enum, default_value_t)]
    pub solver: SolverKind,

    /// Guide for greedy-best-first, beam-search, ida-star and the a-star variants
    #[clap(long, value_enum, default_value_t)]
    pub heuristic: ArgHeuristic,

    /// How strongly weighted-a-star follows its guide, from 1 to 10
    #[clap(long, default_value_t = DEFAULT_WEIGHT, value_parser = weight)]
    pub weight: f32,

    /// SVG file to write with the route drawn
    #[clap(long, short)]
    pub output: Option<PathBuf>,

    /// Colour the SVG by visit order or by distance from --start
    #[clap(long, value_enum, requires = "output")]
    pub heatmap: Option<HeatKind>,

    /// Drawing size of the SVG
    #[clap(long, short = 'Z', default_value_t = 1f32, value_parser = positive_number)]
    pub zoom: f32,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct CompareArgs {
    /// Cell shape of the mazes
    #[clap(long, default_value = "square", value_parser = shape)]
    pub shape: UnitShape,

    /// Rows of the area each maze covers
    #[clap(long, default_value_t = 41, value_parser = clap::value_parser!(u32).range(1..=500))]
    pub rows: u32,

    /// Columns of the area each maze covers
    #[clap(long, default_value_t = 41, value_parser = clap::value_parser!(u32).range(1..=500))]
    pub cols: u32,

    /// Generators to compare, separated by commas (default: all that suit the shape)
    #[clap(long, value_enum, value_delimiter = ',')]
    pub generator: Vec<GeneratorKind>,

    /// Solvers to run on every maze, separated by commas
    #[clap(long, value_enum, value_delimiter = ',')]
    pub solver: Vec<SolverKind>,

    /// How many seeds to average over
    #[clap(long, default_value_t = 20, value_parser = clap::value_parser!(u32).range(1..=10_000))]
    pub seeds: u32,

    /// The first seed; the rest follow it
    #[clap(long, default_value_t = 1)]
    pub first_seed: u32,

    /// Guide for the generators and solvers that use one
    #[clap(long, value_enum, default_value_t)]
    pub heuristic: ArgHeuristic,

    /// Print comma-separated values
    #[clap(long)]
    pub csv: bool,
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
        }
    }
}

#[derive(Debug, Clone, PartialEq, ValueEnum)]
pub enum ArgEffect {
    /// Torch-light effect: the visiting frontier illuminates nearby cells,
    /// with brightness falling off as distance grows.
    #[clap(alias = "t")]
    Torch,
    /// Fish-eye zoom effect: the visiting frontier is gently magnified; the
    /// bounded deformation composes with the other geometry effects.
    #[clap(alias = "fe")]
    FishEye,
    /// Glow effect: the visiting-peak color bleeds / glows onto nearby
    /// cells, with the tint intensity falling off smoothly with distance.
    #[clap(alias = "g")]
    Glow,
    /// Shockwave-pulse effect: a restrained animated radial ripple emanates
    /// from the visiting frontier and fades with distance.
    #[clap(alias = "sp")]
    ShockwavePulse,
    /// Gravity-well effect: vertices near the visiting frontier are gently
    /// pulled inward; the bounded deformation composes with other geometry effects.
    #[clap(alias = "gw")]
    GravityWell,
    /// Chromatic-wave effect: soft animated brightness rings radiate outward
    /// from the visiting frontier and fade with distance — no vertex displacement.
    #[clap(alias = "cw")]
    ChromaticWave,
}

impl Display for ArgEffect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgEffect::Torch => write!(f, "torch"),
            ArgEffect::FishEye => write!(f, "fish-eye"),
            ArgEffect::Glow => write!(f, "glow"),
            ArgEffect::ShockwavePulse => write!(f, "shockwave-pulse"),
            ArgEffect::GravityWell => write!(f, "gravity-well"),
            ArgEffect::ChromaticWave => write!(f, "chromatic-wave"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;

    fn parse(args: &[&str]) -> Result<AmazeingArgs, clap::Error> {
        AmazeingArgs::try_parse_from(["amazeing"].iter().chain(args))
    }

    #[test]
    fn no_command_means_the_window() {
        assert!(parse(&[]).unwrap().command.is_none());
        let parsed = parse(&["-P", "gui", "-m", "a.maze"]).unwrap();
        assert!(parsed.show_perimeter);
        assert!(matches!(parsed.command, Some(ArgCommand::Gui(GuiArgs { maze: Some(_) }))));
    }

    #[test]
    fn export_checks_its_arguments() {
        let base = ["export", "-m", "a.maze", "-o", "a.svg"];
        let with = |extra: &[&'static str]| parse(&base.iter().chain(extra).copied().collect::<Vec<_>>());
        assert!(with(&["--zoom", "0.5", "--start", "0,0", "--end", "1,2"]).is_ok());
        assert_eq!(with(&["--zoom", "0"]).unwrap_err().kind(), ErrorKind::ValueValidation);
        assert_eq!(with(&["--start", "0,0"]).unwrap_err().kind(), ErrorKind::MissingRequiredArgument);
        for value in ["1", "1,", ",2", "-1,2", "1,2,3", "x,2", "1.5,2"] {
            assert!(with(&["--end", "0,0", "--start", value]).is_err(), "{value}");
        }
    }

    #[test]
    fn removed_commands_are_rejected() {
        for command in ["create", "view"] {
            assert!(parse(&[command]).is_err(), "{command}");
        }
    }
}
