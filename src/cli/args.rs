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

fn positive_count(value: &str) -> Result<usize, &'static str> {
    value
        .parse()
        .ok()
        .filter(|count| *count > 0)
        .ok_or("expected a whole number of at least 1")
}

fn positive_number(value: &str) -> Result<f32, &'static str> {
    value
        .parse()
        .ok()
        .filter(|number: &f32| number.is_finite() && *number > 0.0)
        .ok_or("expected a number greater than 0")
}

/// A maze generator/solver application with simulation/visualization.
///
/// See https://eendroroy.github.io/amazeing for more details
#[derive(Debug, Clone, Parser)]
#[command(version, about, long_about, styles=CLAP_STYLE)]
pub struct AmazeingArgs {
    #[clap(subcommand)]
    pub command: ArgCommand,

    /// TOML file containing command options
    #[clap(global = true, long, display_order = 100, value_name = "FILE")]
    pub config: Option<PathBuf>,

    /// Display size (zoom)
    #[clap(global = true, long, short = 'Z', display_order = 101, default_value_t = 1f32, value_parser = positive_number)]
    pub zoom: f32,

    /// Color file (.toml) path
    #[clap(global = true, long, short = 'C', display_order = 102, value_name = "Colors.toml")]
    pub colors: Option<PathBuf>,

    /// Draw maze bound (perimeter)
    #[clap(global = true, long, short = 'P', display_order = 103, default_value_t = false)]
    pub show_perimeter: bool,
}

/// {ui-name} amazeing create
#[derive(Debug, Clone, PartialEq, Subcommand)]
pub enum ArgCommand {
    /// Create a Maze
    #[clap(visible_alias = "C")]
    Create(CreateArgs),
    /// View a Maze
    #[clap(visible_alias = "V")]
    View(ViewArgs),
    /// Solve a Maze
    #[clap(visible_alias = "S")]
    Solve(SolveArgs),
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct CreateArgs {
    /// Unit shape
    #[clap(global = true, long, short, default_value_t = ArgUnitShape::default(), value_name = "UnitShape")]
    pub unit_shape: ArgUnitShape,

    /// File path to dump Maze data
    ///
    /// optional if '--verbose' flag provided
    ///
    /// if provided, generated maze will be dumped at path
    #[clap(global = true, long, short)]
    pub maze: Option<PathBuf>,

    /// Number of rows
    #[clap(long, short, value_parser = positive_count)]
    pub rows: usize,

    /// Number of columns
    #[clap(long, short, value_parser = positive_count)]
    pub cols: usize,

    /// Maze Generation Procedure
    #[clap(global = true, long, short, default_value_t = ArgProcedure::Dfs)]
    pub procedure: ArgProcedure,

    /// Heuristic function (to use with AStar)
    #[clap(global = true, long, short = 'H', default_value_t = ArgHeuristic::Dijkstra, required_if_eq("procedure", "a-star"))]
    pub heuristic_function: ArgHeuristic,

    /// Weight randomization factor (to use with AStar)
    #[clap(global = true, long, short, default_value_t = 2)]
    pub jumble_factor: u32,

    /// Maximum number of independent cycles to add after generation (0 disables).
    #[clap(long, default_value_t = 0)]
    pub max_extra_cycles: usize,

    /// Weight direction (ordering) (to use with AStar)
    #[clap(global = true, long, short, default_value_t = ArgWeightDirection::default())]
    pub weight_direction: ArgWeightDirection,

    /// Show a simulation of the generation process
    #[clap(global = true, long, short, default_value_t = false)]
    pub verbose: bool,

    /// Frame rate per second (controls simulation speed); only valid with --verbose
    #[clap(long, short = 'F', display_order = 103, default_value_t = 60., requires = "verbose", value_parser = positive_number)]
    pub fps: f32,

    /// Visual effect to apply during simulation; only valid with --verbose
    #[clap(long, short = 'E', display_order = 104, value_name = "Effect", action = clap::ArgAction::Append, requires = "verbose")]
    pub effect: Vec<ArgEffect>,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct ViewArgs {
    /// Maze file path
    #[clap(long, short)]
    pub maze: PathBuf,

    /// View and update
    #[clap(long, short, default_value_t = false)]
    pub update: bool,
}

#[derive(Debug, Clone, PartialEq, Parser)]
pub struct SolveArgs {
    /// Maze file path
    #[clap(long, short)]
    pub maze: PathBuf,

    /// Initial source cell as zero-based ROW,COL
    #[clap(long, value_name = "ROW,COL")]
    pub start: Option<SolveCoordinate>,

    /// Initial destination cell as zero-based ROW,COL
    #[clap(long, value_name = "ROW,COL")]
    pub end: Option<SolveCoordinate>,

    /// Maze Solving Procedure
    #[clap(long, short, default_value_t = ArgProcedure::Dfs)]
    pub procedure: ArgProcedure,

    /// Heuristic function (to use with AStar)
    #[clap(long, short = 'H', default_value_t = ArgHeuristic::default(), required_if_eq("procedure", "a-star"))]
    pub heuristic_function: ArgHeuristic,

    /// Find and show every simple path (alternative routes) from source to destination
    #[clap(long, default_value_t = false)]
    pub all_paths: bool,

    /// Maximum number of paths to enumerate with --all-paths
    #[clap(long, default_value_t = 100, requires = "all_paths", value_parser = clap::value_parser!(u32).range(1..))]
    pub max_paths: u32,

    /// Show a simulation of the solving process
    #[clap(long, short, default_value_t = false)]
    pub verbose: bool,

    /// Frame rate per second (controls simulation speed); only valid with --verbose
    #[clap(long, short = 'F', display_order = 103, default_value_t = 60., requires = "verbose", value_parser = positive_number)]
    pub fps: f32,

    /// Visual effect to apply during simulation; only valid with --verbose
    #[clap(long, short = 'E', display_order = 104, value_name = "Effect", action = clap::ArgAction::Append, requires = "verbose")]
    pub effect: Vec<ArgEffect>,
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
pub enum ArgUnitShape {
    #[clap(alias = "t")]
    Triangle,
    #[clap(alias = "s")]
    Square,
    #[clap(alias = "r")]
    Rhombus,
    #[default]
    #[clap(alias = "h")]
    Hexagon,
    #[clap(alias = "o")]
    Octagon,
    #[clap(alias = "os")]
    OctagonSquare,
    #[clap(alias = "b")]
    Brick,
    #[clap(alias = "c")]
    Cairo,
    #[clap(alias = "hb")]
    Herringbone,
}

impl Display for ArgUnitShape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgUnitShape::Triangle => write!(f, "triangle"),
            ArgUnitShape::Square => write!(f, "square"),
            ArgUnitShape::Rhombus => write!(f, "rhombus"),
            ArgUnitShape::Hexagon => write!(f, "hexagon"),
            ArgUnitShape::Octagon => write!(f, "octagon"),
            ArgUnitShape::OctagonSquare => write!(f, "octagon-square"),
            ArgUnitShape::Brick => write!(f, "brick"),
            ArgUnitShape::Cairo => write!(f, "cairo"),
            ArgUnitShape::Herringbone => write!(f, "herringbone"),
        }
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
pub enum ArgProcedure {
    #[clap(alias = "b")]
    Bfs,
    #[default]
    #[clap(alias = "d")]
    Dfs,
    #[clap(alias = "p")]
    Prim,
    #[clap(alias = "gbf")]
    GreedyBestFirst,
    #[clap(alias = "bs")]
    BeamSearch,
    #[clap(alias = "a")]
    AStar,
    #[clap(alias = "k")]
    Kruskal,
    #[clap(alias = "gt")]
    GrowingTree,
    #[clap(alias = "hk")]
    HuntAndKill,
    #[clap(alias = "def")]
    DeadEndFilling,
    #[clap(alias = "wf")]
    WallFollower,
}

impl Display for ArgProcedure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgProcedure::Bfs => write!(f, "bfs"),
            ArgProcedure::Dfs => write!(f, "dfs"),
            ArgProcedure::Prim => write!(f, "prim"),
            ArgProcedure::GreedyBestFirst => write!(f, "greedy-best-first"),
            ArgProcedure::BeamSearch => write!(f, "beam-search"),
            ArgProcedure::AStar => write!(f, "a-star"),
            ArgProcedure::Kruskal => write!(f, "kruskal"),
            ArgProcedure::GrowingTree => write!(f, "growing-tree"),
            ArgProcedure::HuntAndKill => write!(f, "hunt-and-kill"),
            ArgProcedure::DeadEndFilling => write!(f, "dead-end-filling"),
            ArgProcedure::WallFollower => write!(f, "wall-follower"),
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
    use clap::Parser;
    use std::path::Path;

    #[test]
    fn solve_coordinates_parse_independently_and_reject_invalid_values() {
        for (start, end) in [(None, None), (Some("1,2"), None), (None, Some("3,4")), (Some("1,2"), Some("3,4"))] {
            let mut args = vec!["amazeing", "solve", "--maze", "maze.maze"];
            if let Some(start) = start {
                args.extend(["--start", start]);
            }
            if let Some(end) = end {
                args.extend(["--end", end]);
            }
            let parsed = AmazeingArgs::try_parse_from(args).unwrap();
            let ArgCommand::Solve(solve) = parsed.command else {
                panic!("expected solve command");
            };
            assert_eq!(solve.start, start.map(|value| value.parse().unwrap()));
            assert_eq!(solve.end, end.map(|value| value.parse().unwrap()));
        }
        for value in ["1", "1,", ",2", "-1,2", "1,2,3", "x,2", "1.5,2"] {
            assert!(
                AmazeingArgs::try_parse_from(["amazeing", "solve", "--maze", "maze.maze", "--start", value]).is_err(),
                "{value}"
            );
        }
    }

    #[test]
    fn out_of_range_numbers_are_rejected() {
        let base = ["amazeing", "create", "--verbose"];
        for (rows, cols, zoom, fps) in [
            ("0", "5", "1", "60"),
            ("5", "0", "1", "60"),
            ("5", "5", "0", "60"),
            ("5", "5", "nan", "60"),
            ("5", "5", "1", "0"),
            ("5", "5", "1", "inf"),
        ] {
            let args = ["--rows", rows, "--cols", cols, "--zoom", zoom, "--fps", fps];
            let error = AmazeingArgs::try_parse_from(base.into_iter().chain(args)).unwrap_err();
            assert_eq!(error.kind(), clap::error::ErrorKind::ValueValidation, "{args:?}");
        }
        let args = ["--rows", "1", "--cols", "1", "--zoom", "0.5", "--fps", "0.5"];
        assert!(AmazeingArgs::try_parse_from(base.into_iter().chain(args)).is_ok());
    }

    #[test]
    fn parse_create_with_defaults() {
        let parsed = AmazeingArgs::try_parse_from(["amazeing", "create", "--rows", "9", "--cols", "11"])
            .expect("create args should parse");

        assert_eq!(parsed.zoom, 1.0);
        assert!(!parsed.show_perimeter);

        match parsed.command {
            ArgCommand::Create(create) => {
                assert_eq!(create.rows, 9);
                assert_eq!(create.cols, 11);
                assert_eq!(create.procedure, ArgProcedure::Dfs);
                assert_eq!(create.heuristic_function, ArgHeuristic::Dijkstra);
                assert_eq!(create.max_extra_cycles, 0);
                assert!(!create.verbose);
            }
            _ => panic!("expected create command"),
        }
    }

    #[test]
    fn removed_layout_arguments_are_rejected() {
        for option in ["--layout", "--rings"] {
            assert!(
                AmazeingArgs::try_parse_from(["amazeing", "create", "--rows", "9", "--cols", "11", option, "value"])
                    .is_err()
            );
        }
    }

    #[test]
    fn parse_unit_shape_short_values() {
        for (alias, expected) in [
            ("os", ArgUnitShape::OctagonSquare),
            ("b", ArgUnitShape::Brick),
            ("c", ArgUnitShape::Cairo),
            ("hb", ArgUnitShape::Herringbone),
        ] {
            let parsed =
                AmazeingArgs::try_parse_from(["amazeing", "create", "--rows", "31", "--cols", "31", "-u", alias])
                    .unwrap();
            match parsed.command {
                ArgCommand::Create(create) => assert_eq!(create.unit_shape, expected),
                _ => panic!("expected create command"),
            }
        }

        for removed_alias in ["bk", "cp"] {
            assert!(
                AmazeingArgs::try_parse_from([
                    "amazeing",
                    "create",
                    "--rows",
                    "31",
                    "--cols",
                    "31",
                    "-u",
                    removed_alias,
                ])
                .is_err()
            );
        }
    }

    #[test]
    fn all_paths_flags_parse_and_validate() {
        let parsed =
            AmazeingArgs::try_parse_from(["amazeing", "solve", "-m", "a.maze", "--all-paths", "--max-paths", "5"])
                .unwrap();
        match parsed.command {
            ArgCommand::Solve(solve) => assert!(solve.all_paths && solve.max_paths == 5),
            _ => panic!("expected solve command"),
        }
        assert!(AmazeingArgs::try_parse_from(["amazeing", "solve", "-m", "a.maze", "--max-paths", "5"]).is_err());
        assert!(
            AmazeingArgs::try_parse_from(["amazeing", "solve", "-m", "a.maze", "--all-paths", "--max-paths", "0"])
                .is_err()
        );
    }

    #[test]
    fn extra_cycles_are_nonnegative_and_create_only() {
        let parsed = AmazeingArgs::try_parse_from([
            "amazeing",
            "create",
            "--rows",
            "9",
            "--cols",
            "11",
            "--max-extra-cycles",
            "3",
        ])
        .unwrap();
        match parsed.command {
            ArgCommand::Create(create) => assert_eq!(create.max_extra_cycles, 3),
            _ => panic!("expected create command"),
        }
        assert!(
            AmazeingArgs::try_parse_from([
                "amazeing",
                "create",
                "--rows",
                "9",
                "--cols",
                "11",
                "--max-extra-cycles",
                "-1",
            ])
            .is_err()
        );
        assert!(
            AmazeingArgs::try_parse_from(["amazeing", "solve", "--maze", "maze.maze", "--max-extra-cycles", "3",])
                .is_err()
        );
    }

    #[test]
    fn parse_solve_with_global_flags() {
        let parsed = AmazeingArgs::try_parse_from([
            "amazeing",
            "--zoom",
            "1.5",
            "solve",
            "--maze",
            "assets/maze/001_005_005_square.maze",
            "--procedure",
            "a-star",
            "-H",
            "manhattan",
            "--verbose",
            "--fps",
            "24",
        ])
        .expect("solve args should parse");

        assert_eq!(parsed.zoom, 1.5);

        match parsed.command {
            ArgCommand::Solve(solve) => {
                assert_eq!(solve.procedure, ArgProcedure::AStar);
                assert_eq!(solve.heuristic_function, ArgHeuristic::Manhattan);
                assert_eq!(solve.fps, 24.0);
                assert_eq!(solve.maze, Path::new("assets/maze/001_005_005_square.maze"));
            }
            _ => panic!("expected solve command"),
        }
    }

    #[test]
    fn removed_procedures_and_aliases_are_rejected() {
        for procedure in [
            "iddfs",
            "i",
            "aldous-broder",
            "ab",
            "simulated-annealing-search",
            "sas",
            "bidirectional-bfs",
            "bb",
            "bidirectional-greedy-best-first",
            "bgbf",
            "bidirectional-a-start",
            "ba",
        ] {
            for arguments in [
                vec!["amazeing", "create", "--rows", "9", "--cols", "11", "--procedure", procedure],
                vec!["amazeing", "solve", "--maze", "maze.maze", "--procedure", procedure],
            ] {
                let error = AmazeingArgs::try_parse_from(arguments).unwrap_err();
                assert_eq!(error.kind(), clap::error::ErrorKind::InvalidValue, "{procedure}");
            }
        }
    }

    #[test]
    fn parse_create_with_prim_procedure() {
        let parsed =
            AmazeingArgs::try_parse_from(["amazeing", "create", "--rows", "9", "--cols", "11", "--procedure", "prim"])
                .expect("create args should parse for prim");

        match parsed.command {
            ArgCommand::Create(create) => {
                assert_eq!(create.procedure, ArgProcedure::Prim);
            }
            _ => panic!("expected create command"),
        }
    }

    #[test]
    fn parse_solve_with_greedy_best_first_procedure() {
        let parsed = AmazeingArgs::try_parse_from([
            "amazeing",
            "solve",
            "--maze",
            "assets/maze/001_005_005_square.maze",
            "--procedure",
            "greedy-best-first",
        ])
        .expect("solve args should parse for greedy-best-first");

        match parsed.command {
            ArgCommand::Solve(solve) => {
                assert_eq!(solve.procedure, ArgProcedure::GreedyBestFirst);
            }
            _ => panic!("expected solve command"),
        }
    }

    #[test]
    fn parse_create_with_beam_search_procedure() {
        let parsed = AmazeingArgs::try_parse_from([
            "amazeing",
            "create",
            "--rows",
            "9",
            "--cols",
            "11",
            "--procedure",
            "beam-search",
        ])
        .expect("create args should parse for beam-search");

        match parsed.command {
            ArgCommand::Create(create) => assert_eq!(create.procedure, ArgProcedure::BeamSearch),
            _ => panic!("expected create command"),
        }
    }
}
