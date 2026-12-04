//! Codes that give someone else the same maze to play.
//!
//! A code starting `r1` holds the settings and seed of a generated maze; one starting `m1` holds
//! the cells of a maze themselves, for mazes drawn or changed by hand.

use crate::engine::{blank_maze, farthest_pair, generate_maze, middle_cell};
use crate::gui::forms::{CreateForm, MAX_SIDE};
use crate::gui::presets::{name_of, parse};
use crate::maze::{BLOCK, Maze, Node, NodeFactory, OPEN, Random, Terrain, UnitShape, VOID};
use std::str::FromStr;

/// A maze to play, with the ends to play it between.
pub(super) struct Challenge {
    pub(super) code: String,
    pub(super) maze: Maze,
    pub(super) start: Node,
    pub(super) goal: Node,
}

/// The settings behind an `r1` code.
pub(super) struct Recipe {
    pub(super) form: CreateForm,
    /// Percentage of open cells given mud or water.
    pub(super) terrain: u8,
}

/// Keeps the terrain's random numbers apart from the generator's.
const TERRAIN_SALT: u32 = 0x7e11_a100;

impl Recipe {
    pub(super) fn code(&self) -> String {
        let (form, plain) = (&self.form, CreateForm::default());
        let mut code =
            format!("r1;{};{}x{};{};{}", form.shape, form.rows, form.cols, name_of(&form.generator), form.seed);
        // Only what differs from the starting settings is written.
        let mut add = |key: &str, value: String, usual: String| {
            if value != usual {
                code += &format!(";{key}={value}");
            }
        };
        add("h", name_of(&form.heuristic), name_of(&plain.heuristic));
        add("w", name_of(&form.direction), name_of(&plain.direction));
        add("j", form.jumble.to_string(), plain.jumble.to_string());
        add("l", form.extra_cycles.to_string(), "0".to_owned());
        add("b", form.braid.to_string(), "0".to_owned());
        add("s", form.sparse.to_string(), "0".to_owned());
        add("m", form.mix.to_string(), plain.mix.to_string());
        add("t", self.terrain.to_string(), "0".to_owned());
        code
    }

    fn parse(fields: &[&str]) -> Result<Self, String> {
        let [shape, size, generator, seed, rest @ ..] = fields else {
            return Err("the code is cut short".to_owned());
        };
        let (rows, cols) = parse_size(size)?;
        let mut recipe = Recipe {
            form: CreateForm {
                shape: UnitShape::from_str(shape)?,
                rows,
                cols,
                generator: parse(generator)?,
                seed: number(seed)?,
                keep_seed: true,
                ..Default::default()
            },
            terrain: 0,
        };
        for field in rest {
            let (key, value) = field.split_once('=').ok_or_else(|| format!("unknown part '{field}'"))?;
            let percent = || number::<u8>(value).map(|v| v.min(100));
            let form = &mut recipe.form;
            match key {
                "h" => form.heuristic = parse(value)?,
                "w" => form.direction = parse(value)?,
                "j" => form.jumble = number(value)?,
                "l" => form.extra_cycles = number::<usize>(value)?.min(10_000),
                "b" => form.braid = percent()?,
                "s" => form.sparse = percent()?,
                "m" => form.mix = percent()?,
                "t" => recipe.terrain = percent()?,
                _ => return Err(format!("unknown part '{field}'")),
            }
        }
        Ok(recipe)
    }

    /// Generates the maze. The source is chosen here, so that a code needs no cells.
    pub(super) fn build(&self) -> Result<Challenge, String> {
        let form = &self.form;
        let mut maze = blank_maze(form.shape, form.rows, form.cols, 1.0);
        let middle = (maze.rows() / 2, maze.cols() / 2);
        let factory = NodeFactory::new(maze.rows(), maze.cols());
        let from_middle = |node: &Node| node.row.abs_diff(middle.0).pow(2) + node.col.abs_diff(middle.1).pow(2);
        // Some generators can only start from a cell with all its neighbours.
        let inner: Vec<Node> = (0..maze.rows() * maze.cols())
            .filter_map(|i| factory.at(i / maze.cols(), i % maze.cols()))
            .filter(|&node| {
                maze[node] == BLOCK && node.neighbours_block_iter(&maze, &form.shape).count() == form.shape.sides(node)
            })
            .collect();
        let source = inner
            .iter()
            .copied()
            .min_by_key(from_middle)
            .or_else(|| middle_cell(&maze))
            .ok_or("the grid is empty")?;
        let destination = form
            .generator
            .needs_destination()
            .then(|| inner.iter().copied().max_by_key(from_middle).unwrap_or(source));
        if let Some(reason) = form.generator.refusal(&maze, 1) {
            return Err(format!("{} {reason}.", form.generator));
        }
        generate_maze(&mut maze, &[source], destination, &form.options());
        scatter_terrain(&mut maze, form.seed, self.terrain);
        let (start, goal) = farthest_pair(&maze).ok_or("this grid is too small to play")?;
        Ok(Challenge {
            code: self.code(),
            maze,
            start,
            goal,
        })
    }
}

fn scatter_terrain(maze: &mut Maze, seed: u32, percent: u8) {
    let mut random = Random::new(seed ^ TERRAIN_SALT);
    for row in 0..maze.rows() {
        for col in 0..maze.cols() {
            if maze.data[row][col] == OPEN && random.below(100) < usize::from(percent) {
                maze.set_terrain(row, col, if random.coin() { Terrain::Mud } else { Terrain::Water });
            }
        }
    }
}

/// The code for a maze as it stands, to be played from `start` to `goal`.
pub(super) fn drawn_code(maze: &Maze, start: Node, goal: Node) -> String {
    let mut cells = String::new();
    let mut run = (0usize, ' ');
    let mut push = |run: (usize, char)| match run.0 {
        0 => {}
        1 => cells.push(run.1),
        count => cells += &format!("{count}{}", run.1),
    };
    for row in 0..maze.rows() {
        for col in 0..maze.cols() {
            let cell = match (maze.data[row][col], maze.terrain(row, col)) {
                (OPEN, Terrain::Plain) => 'o',
                (OPEN, Terrain::Mud) => 'u',
                (OPEN, Terrain::Water) => 'w',
                (VOID, _) => 'v',
                _ => 'b',
            };
            if cell == run.1 {
                run.0 += 1;
            } else {
                push(run);
                run = (1, cell);
            }
        }
    }
    push(run);
    format!(
        "m1;{};{}x{};{}.{};{}.{};{cells}",
        maze.unit_shape,
        maze.rows(),
        maze.cols(),
        start.row,
        start.col,
        goal.row,
        goal.col
    )
}

fn number<T: FromStr>(text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("'{text}' is not a usable number"))
}

fn parse_size(text: &str) -> Result<(usize, usize), String> {
    let (rows, cols) = text.split_once('x').ok_or_else(|| format!("'{text}' is not a size"))?;
    let (rows, cols) = (number::<usize>(rows)?, number::<usize>(cols)?);
    // A grid made to cover an area can have up to twice as many rows or columns.
    let side = 1..=2 * MAX_SIDE;
    if !side.contains(&rows) || !side.contains(&cols) {
        return Err(format!("a grid of {rows} by {cols} is not offered"));
    }
    Ok((rows, cols))
}

fn parse_drawn(fields: &[&str], code: &str) -> Result<Challenge, String> {
    let [shape, size, start, goal, cells] = fields else {
        return Err("the code is cut short".to_owned());
    };
    let (rows, cols) = parse_size(size)?;
    let mut maze = Maze::new(UnitShape::from_str(shape)?, rows, cols, BLOCK);
    let (mut at, mut count) = (0usize, 0usize);
    for c in cells.chars() {
        if let Some(digit) = c.to_digit(10) {
            count = count.saturating_mul(10).saturating_add(digit as usize);
            continue;
        }
        let (value, terrain) = match c {
            'o' => (OPEN, Terrain::Plain),
            'u' => (OPEN, Terrain::Mud),
            'w' => (OPEN, Terrain::Water),
            'v' => (VOID, Terrain::Plain),
            'b' => (BLOCK, Terrain::Plain),
            _ => return Err(format!("'{c}' is not a kind of cell")),
        };
        let run = count.max(1);
        if run > rows * cols - at {
            return Err("the code has too many cells".to_owned());
        }
        for i in at..at + run {
            maze.data[i / cols][i % cols] = value;
            maze.set_terrain(i / cols, i % cols, terrain);
        }
        (at, count) = (at + run, 0);
    }
    if at != rows * cols {
        return Err("the code is cut short".to_owned());
    }
    let end = |text: &str| {
        let (row, col) = text.split_once('.').ok_or_else(|| format!("'{text}' is not a cell"))?;
        NodeFactory::new(rows, cols)
            .at(number(row)?, number(col)?)
            .filter(|&node| maze[node] == OPEN)
            .ok_or_else(|| format!("'{text}' is not an open cell"))
    };
    let (start, goal) = (end(start)?, end(goal)?);
    Ok(Challenge {
        code: code.to_owned(),
        maze,
        start,
        goal,
    })
}

/// The maze a code stands for.
pub(super) fn open_code(code: &str) -> Result<Challenge, String> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    let fields: Vec<&str> = code.split(';').collect();
    let read = match fields.split_first() {
        Some((&"r1", rest)) => Recipe::parse(rest).and_then(|recipe| recipe.build()),
        Some((&"m1", rest)) => parse_drawn(rest, &code),
        _ => Err("it does not start with 'r1' or 'm1'".to_owned()),
    };
    read.map_err(|error| format!("could not open the code: {error}"))
}

/// A short, stable name for a code, for remembering its best time.
pub(super) fn key(code: &str) -> String {
    // FNV-1a, which does not change between releases.
    let hash = code
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3));
    format!("{hash:016x}")
}

/// The year, month and day that is `days` after 1 January 1970.
pub(super) fn date(days: u64) -> (u64, u64, u64) {
    // Counts in 400-year cycles of years that start in March, so leap days fall last.
    let days = days + 719_468;
    let (era, day) = (days / 146_097, days % 146_097);
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let day = day - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    (era * 400 + year + u64::from(month <= 2), month, day)
}

/// The maze everyone gets on the day `days` after 1 January 1970.
pub(super) fn daily(days: u64) -> Recipe {
    use crate::engine::GeneratorKind::{Dfs, GrowingTree, HuntAndKill, Kruskal, Wilson};
    Recipe {
        form: CreateForm {
            shape: UnitShape::Square,
            rows: 31,
            cols: 31,
            generator: [Dfs, GrowingTree, Wilson, Kruskal, HuntAndKill][(days % 5) as usize],
            seed: days as u32,
            keep_seed: true,
            ..Default::default()
        },
        terrain: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::GeneratorKind;
    use clap::ValueEnum;

    fn recipe(shape: UnitShape, generator: GeneratorKind) -> Recipe {
        Recipe {
            form: CreateForm {
                shape,
                rows: 15,
                cols: 17,
                generator,
                seed: 99,
                ..Default::default()
            },
            terrain: 20,
        }
    }

    #[test]
    fn a_code_gives_the_same_maze_every_time() {
        for &generator in GeneratorKind::value_variants() {
            let Ok(first) = recipe(UnitShape::Square, generator).build() else {
                continue;
            };
            let again = open_code(&first.code).unwrap_or_else(|e| panic!("{generator}: {e}"));
            assert_eq!(again.maze.data, first.maze.data, "{generator}");
            assert_eq!((again.start, again.goal, &again.code), (first.start, first.goal, &first.code));
        }
    }

    #[test]
    fn every_shape_makes_a_playable_code() {
        for shape in UnitShape::ALL {
            let made = recipe(shape, GeneratorKind::Dfs)
                .build()
                .unwrap_or_else(|e| panic!("{shape}: {e}"));
            assert_ne!(made.start, made.goal, "{shape}");
        }
    }

    #[test]
    fn settings_survive_the_code() {
        let mut made = recipe(UnitShape::Hexagon, GeneratorKind::GrowingTree);
        (made.form.mix, made.form.braid, made.form.jumble) = (80, 30, 7);
        let code = made.code();
        assert_eq!(code, "r1;hexagon;15x17;growing-tree;99;j=7;b=30;m=80;t=20");
        let fields: Vec<&str> = code.split(';').skip(1).collect();
        assert_eq!(Recipe::parse(&fields).unwrap().code(), code);
    }

    #[test]
    fn a_drawn_maze_survives_the_code() {
        let mut maze = Maze::new(UnitShape::Square, 3, 5, OPEN);
        maze.data[0][0] = VOID;
        maze.data[1] = vec![BLOCK; 5];
        maze.data[1][4] = OPEN;
        maze.set_terrain(2, 1, Terrain::Mud);
        maze.set_terrain(2, 2, Terrain::Water);
        let f = NodeFactory::new(3, 5);
        let (start, goal) = (f.at(0, 1).unwrap(), f.at(2, 0).unwrap());
        let code = drawn_code(&maze, start, goal);
        let read = open_code(&format!(" {code}\n")).unwrap();
        assert_eq!(read.maze.data, maze.data);
        assert_eq!((read.maze.terrain(2, 1), read.maze.terrain(2, 2)), (Terrain::Mud, Terrain::Water));
        assert_eq!((read.start, read.goal), (start, goal));
    }

    #[test]
    fn bad_codes_are_refused_with_a_reason() {
        for code in [
            "",
            "x1;square",
            "r1;square;9x9;dfs",
            "r1;circle;9x9;dfs;1",
            "r1;square;0x9;dfs;1",
            "r1;square;99999x99999;dfs;1",
            "r1;square;9x9;dfs;-1",
            "r1;square;9x9;dfs;1;z=2",
            "r1;square;1x1;dfs;1",
            "m1;square;2x2;0.0;1.1;3o",
            "m1;square;2x2;0.0;1.1;99999999999999999999999o",
            "m1;square;2x2;0.0;1.1;oobb",
            "m1;square;2x2;0.0;5.5;4o",
        ] {
            let error = open_code(code).err().unwrap_or_else(|| panic!("{code} was accepted"));
            assert!(error.starts_with("could not open the code: "), "{code}: {error}");
        }
    }

    #[test]
    fn dates_follow_the_calendar() {
        for (days, expected) in
            [(0, (1970, 1, 1)), (59, (1970, 3, 1)), (11_016, (2000, 2, 29)), (20_791, (2026, 12, 4))]
        {
            assert_eq!(date(days), expected, "{days}");
        }
        assert_ne!(daily(1).code(), daily(2).code());
        assert!(daily(20_791).build().is_ok());
    }
}
