//! Micromouse maze maps: the text drawings contest mazes are shared in, and the `mms` simulator reads.
//!
//! A room is four characters wide and two lines tall, with `+` or `o` posts at its corners and walls of `---` and
//! `|` between them. Here walls are cells of their own, so a map of 16 × 16 rooms is a grid of 33 × 33 cells.

use crate::file::FileError;
use crate::maze::{BLOCK, Ends, Maze, MazeData, OPEN, Terrain, UnitShape, Wrap};
use std::path::Path;

/// The file extension of a map.
pub(crate) const EXTENSION: &str = "txt";

/// Marks a contest file puts in the middle of a room.
const START: char = 'S';
const GOAL: char = 'G';

/// Whether `path` names a map rather than a maze file.
pub(crate) fn is_map_path(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION))
}

/// Whether the text is a map: its first line starts with a post and a wall, as no shape's name does.
pub(crate) fn is_map(text: &str) -> bool {
    let mut first = text.chars();
    matches!(first.next(), Some('+' | 'o')) && matches!(first.next(), Some('-' | ' '))
}

/// Reads a map. As in `mms`, anything but a space is a wall; a map must be whole and closed all round.
pub(crate) fn parse_map(text: &str) -> Result<Maze, FileError> {
    let lines: Vec<Vec<char>> = text.trim_end().lines().map(|line| line.trim_end().chars().collect()).collect();
    let found = lines.first().map_or(0, Vec::len);
    // The nearest width that holds whole rooms.
    let width = found.saturating_sub(1).div_ceil(4).max(1) * 4 + 1;
    for (index, line) in lines.iter().enumerate() {
        if line.len() != width {
            return Err(FileError::MapWidth {
                line: index + 1,
                expected: width,
                found: line.len(),
            });
        }
    }
    if lines.len() < 3 || lines.len().is_multiple_of(2) {
        return Err(FileError::MapCut { line: lines.len() });
    }

    let (rows, cols) = (lines.len(), width / 2 + 1);
    let mut data: MazeData = vec![vec![OPEN; cols]; rows];
    for (row, line) in lines.iter().enumerate() {
        for col in 0..cols {
            let wall = match (row % 2, col % 2) {
                (0, 0) => true,
                (1, 1) => false,
                _ => line[col * 2] != ' ',
            };
            if wall {
                data[row][col] = BLOCK;
            } else if row == 0 || col == 0 || row == rows - 1 || col == cols - 1 {
                return Err(FileError::MapGap { line: row + 1 });
            }
        }
    }
    let mut maze = Maze::from(UnitShape::Square, data);
    maze.ends = ends(&lines);
    maze.map = Some(text.into());
    Ok(maze)
}

/// A room as (row, column), counted in rooms.
type Room = (usize, usize);

/// The rooms marked `S` and `G`, or as in a contest the bottom left one and those in the middle, as cells; none in a
/// map of one room.
fn ends(lines: &[Vec<char>]) -> Option<Ends> {
    let (height, width) = (lines.len() / 2, lines[0].len() / 4);
    let marked = |mark: char| -> Vec<(usize, usize)> {
        (0..height)
            .flat_map(|row| (0..width).map(move |col| (row, col)))
            .filter(|&(row, col)| lines[row * 2 + 1][col * 4 + 2] == mark)
            .collect()
    };
    let start = marked(START).first().copied().unwrap_or((height - 1, 0));
    let marked = marked(GOAL);
    let goals = if marked.is_empty() { middle(height, width) } else { marked };
    let goals = nearest_first(start, goals);
    let cell = |(row, col): (usize, usize)| (row * 2 + 1, col * 2 + 1);
    (!goals.is_empty()).then(|| Ends {
        start: cell(start),
        goals: goals.into_iter().map(cell).collect(),
    })
}

/// The start and goals of a contest maze that names none, as rooms; none for a maze of one room.
pub(crate) fn contest_ends(height: usize, width: usize) -> Option<(Room, Vec<Room>)> {
    if height == 0 || width == 0 {
        return None;
    }
    let start = (height - 1, 0);
    let goals = nearest_first(start, middle(height, width));
    (!goals.is_empty()).then_some((start, goals))
}

/// The rooms in the middle: an even side has two.
fn middle(height: usize, width: usize) -> Vec<Room> {
    let halves = |side: usize| (side - 1) / 2..=side / 2;
    halves(height)
        .flat_map(|row| halves(width).map(move |col| (row, col)))
        .collect()
}

/// The goals but the start itself, the nearest to it first.
fn nearest_first(start: Room, mut goals: Vec<Room>) -> Vec<Room> {
    goals.retain(|&goal| goal != start);
    goals.sort_by_key(|goal| goal.0.abs_diff(start.0) + goal.1.abs_diff(start.1));
    goals
}

/// Writes the maze as a map, adding the outer walls it lacks; none when a map cannot hold it.
pub(crate) fn map_text(maze: &Maze) -> Option<String> {
    let first = first_room(maze)?;
    let height = (maze.rows() - first.0).div_ceil(2);
    let width = (maze.cols() - first.1).div_ceil(2);
    // Where the map's first post is, one step out from the first room, may lie outside the grid.
    let wall = |row: usize, col: usize| {
        let outer = row == 0 || col == 0 || row == height * 2 || col == width * 2;
        outer || maze.data[row + first.0 - 1][col + first.1 - 1] == BLOCK
    };
    let mut text = String::with_capacity((height * 2 + 1) * (width * 4 + 2));
    for row in 0..=height * 2 {
        for col in 0..=width * 2 {
            text.push_str(match (row % 2, col % 2) {
                (0, 0) => "+",
                (1, 1) => "   ",
                (0, _) if wall(row, col) => "---",
                (0, _) => "   ",
                _ if wall(row, col) => "|",
                _ => " ",
            });
        }
        text.push('\n');
    }
    Some(text)
}

/// A map's text cut up by cell: what stands on each post, wall and room that is not blank.
#[derive(Debug, PartialEq)]
pub(crate) struct Pieces {
    /// The different pieces, one character or three.
    pub(crate) kinds: Vec<String>,
    /// Each piece's row and column on the maze's grid, and its place in `kinds`. The outer wall of a maze whose first
    /// room is in its corner lies one step outside the grid.
    pub(crate) at: Vec<(i32, i32, usize)>,
    /// The first row and column of the text on the maze's grid, and how many of each there are.
    pub(crate) first: (i32, i32),
    pub(crate) size: (usize, usize),
}

/// The text of the map the maze was read from while its walls are still those, else of the one that would be written
/// for it; none when a map cannot hold it.
pub(crate) fn pieces(maze: &Maze) -> Option<Pieces> {
    let first = first_room(maze)?;
    let own = maze
        .map
        .as_deref()
        .filter(|text| parse_map(text).is_ok_and(|read| read.data == maze.data));
    let text = own.map(str::to_owned).or_else(|| map_text(maze))?;
    let lines: Vec<Vec<char>> = text.trim_end().lines().map(|line| line.trim_end().chars().collect()).collect();
    let cols = lines.first()?.len() / 2 + 1;
    let first = (first.0 as i32 - 1, first.1 as i32 - 1);
    let mut kinds: Vec<String> = vec![];
    let mut at = vec![];
    for (row, line) in lines.iter().enumerate() {
        for col in 0..cols {
            // A post or a wall down is the character in the middle of its cell; a room or a wall across is three.
            let reach = col % 2;
            let piece: String = line[col * 2 - reach..=col * 2 + reach].iter().collect();
            if piece.trim().is_empty() {
                continue;
            }
            let kind = kinds.iter().position(|kind| *kind == piece).unwrap_or_else(|| {
                kinds.push(piece);
                kinds.len() - 1
            });
            at.push((row as i32 + first.0, col as i32 + first.1, kind));
        }
    }
    Some(Pieces {
        kinds,
        at,
        first,
        size: (lines.len(), cols),
    })
}

/// Whether a map can hold the maze.
pub(crate) fn fits(maze: &Maze) -> bool {
    first_room(maze).is_some()
}

/// The first room of a flat square maze laid out in rooms: open cells on every other row and column, with walls where
/// their corners meet. None for any other maze, or one with terrain, bridges, floors or cells left out.
pub(crate) fn first_room(maze: &Maze) -> Option<(usize, usize)> {
    if maze.unit_shape != UnitShape::Square
        || maze.wrap() != Wrap::None
        || maze.floors() > 1
        || maze.crossings().next().is_some()
    {
        return None;
    }
    let (rows, cols) = (maze.rows(), maze.cols());
    let laid_out = |first: (usize, usize)| {
        (0..rows).all(|row| {
            (0..cols).all(|col| {
                let value = maze.data[row][col];
                match (row % 2 == first.0, col % 2 == first.1) {
                    (true, true) => value == OPEN && maze.terrain(row, col) == Terrain::Plain,
                    (false, false) => value == BLOCK,
                    _ => value == BLOCK || value == OPEN && maze.terrain(row, col) == Terrain::Plain,
                }
            })
        })
    };
    [(1, 1), (0, 0), (0, 1), (1, 0)]
        .into_iter()
        .filter(|first| first.0 < rows && first.1 < cols)
        .find(|&first| laid_out(first))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GenerateOptions, GeneratorKind, blank_maze};
    use crate::file::{maze_text, parse_maze};

    /// The start, and the goal nearest to it.
    fn nearest(maze: &Maze) -> Option<((usize, usize), (usize, usize))> {
        maze.ends.as_ref().map(|ends| (ends.start, ends.goals[0]))
    }

    const MAP: &str = "\
+---+---+---+
|       |   |
+   +---+   +
|   |       |
+   +   +---+
|           |
+---+---+---+
";

    #[test]
    fn a_map_opens_as_cells_from_the_bottom_left_to_the_middle() {
        let maze = parse_maze(MAP).unwrap();
        let cells: Vec<String> = maze
            .data
            .iter()
            .map(|row| row.iter().map(|&cell| if cell == OPEN { '.' } else { '#' }).collect())
            .collect();
        assert_eq!(cells, ["#######", "#...#.#", "#.###.#", "#.#...#", "#.#.###", "#.....#", "#######"]);
        assert_eq!((maze.unit_shape, nearest(&maze)), (UnitShape::Square, Some(((5, 1), (3, 3)))));
        assert_eq!(map_text(&maze).as_deref(), Some(MAP));
    }

    #[test]
    fn contest_files_read_with_their_marks_and_posts() {
        let marked = MAP.replace('+', "o").replacen("|       |   |", "| G     | S |", 1);
        let maze = parse_maze(&marked).unwrap();
        assert_eq!(maze.data, parse_maze(MAP).unwrap().data);
        assert_eq!(nearest(&maze), Some(((1, 5), (1, 1))));
        // Windows line ends, spaces after a line and lines after the map change nothing.
        let spaced = format!("{}\r\n  \r\n", MAP.replace('\n', "  \r\n"));
        assert_eq!(parse_maze(&spaced).unwrap().data, maze.data);
    }

    #[test]
    fn a_contest_size_map_starts_and_ends_where_contests_do() {
        let mut maze = blank_maze(UnitShape::Square, 33, 33, 1.0);
        for (row, line) in maze.data.iter_mut().enumerate() {
            for (col, cell) in line.iter_mut().enumerate() {
                *cell = if row % 2 == 1 && col % 2 == 1 { OPEN } else { BLOCK };
            }
        }
        let map = map_text(&maze).unwrap();
        assert_eq!((map.lines().count(), map.lines().next().unwrap().len()), (33, 65));
        // The middle four rooms are 7 and 8 each way; the one by the start is on the left, below.
        let read = parse_maze(&map).unwrap();
        assert_eq!(nearest(&read), Some(((31, 1), (17, 15))));
        assert_eq!(read.ends.unwrap().goals.len(), 4);
        let two = "+---+---+\n|       |\n+   +   +\n|       |\n+---+---+";
        let (start, goal) = nearest(&parse_maze(two).unwrap()).unwrap();
        assert_ne!(start, goal);
        assert_eq!(parse_maze("+---+\n|   |\n+---+").unwrap().ends, None, "one room is no route");
    }

    /// The pieces put together again, as lines without the spaces they end in.
    fn joined(pieces: &Pieces) -> String {
        let mut lines = vec![vec![' '; pieces.size.1 * 2 - 1]; pieces.size.0];
        for &(row, col, kind) in &pieces.at {
            let (row, col) = ((row - pieces.first.0) as usize, (col - pieces.first.1) as usize);
            let from = col * 2 - col % 2;
            for (index, letter) in pieces.kinds[kind].chars().enumerate() {
                lines[row][from + index] = letter;
            }
        }
        lines.iter().map(|line| line.iter().collect::<String>() + "\n").collect()
    }

    #[test]
    fn a_map_is_cut_into_the_pieces_its_file_has() {
        let marked = MAP.replace('+', "o").replacen("|       |   |", "| G     | S |", 1);
        for text in [MAP, &marked, "+---+\n|   |\n+---+\n"] {
            let maze = parse_maze(text).unwrap();
            assert_eq!(maze.map.as_deref(), Some(text));
            assert_eq!(joined(&pieces(&maze).unwrap()), text);
        }
        // Walls drawn as other letters stay as they are.
        let odd = MAP.replace("+   +---+   +", "+   +=~=+   +");
        assert_eq!(joined(&pieces(&parse_maze(&odd).unwrap()).unwrap()), odd);
    }

    #[test]
    fn a_maze_changed_since_or_from_no_map_shows_the_map_it_would_be_saved_as() {
        let marked = MAP.replace('+', "o");
        let mut maze = parse_maze(&marked).unwrap();
        maze.data[1][4] = OPEN;
        let written = map_text(&maze).unwrap();
        assert_ne!(written, MAP);
        assert_eq!(joined(&pieces(&maze).unwrap()), written);
        maze.data[1][4] = BLOCK;
        assert_eq!(joined(&pieces(&maze).unwrap()), marked, "undone, it is the file's again");

        // The outer wall of rooms in the corner lies outside the grid.
        let corner = parse_maze("square\n 1  1  1\n 0  0  1\n 1  1  1").unwrap();
        let cut = pieces(&corner).unwrap();
        assert!(corner.map.is_none());
        assert_eq!((cut.first, cut.size), ((-1, -1), (5, 5)));
        assert_eq!(joined(&cut), map_text(&corner).unwrap());
        assert_eq!(pieces(&parse_maze("hexagon\n 1  1\n 1  0").unwrap()), None);
    }

    #[test]
    fn made_mazes_read_back_as_they_were_written() {
        let mut held = 0;
        for generator in [GeneratorKind::Eller, GeneratorKind::Wilson, GeneratorKind::Sidewinder] {
            for (rows, cols) in [(33, 33), (32, 21), (9, 14), (1, 7)] {
                for corner in [(0, 0), (1, 1)] {
                    let mut maze = blank_maze(UnitShape::Square, rows, cols, 1.0);
                    let Some(source) = maze.factory().at(corner.0, corner.1) else { continue };
                    let options = GenerateOptions {
                        generator,
                        seed: 7,
                        ..Default::default()
                    };
                    crate::engine::generate_maze(&mut maze, &[source], None, &options);
                    let map = map_text(&maze).unwrap_or_else(|| panic!("{generator} {rows}x{cols} from {corner:?}"));
                    let back = parse_maze(&map).unwrap();
                    assert_eq!(map_text(&back).as_deref(), Some(map.as_str()));
                    assert!(fits(&parse_maze(&maze_text(&back)).unwrap()), "a maze file keeps the rooms");
                    // Only outer walls are added: every cell inside them is as it was.
                    let first = first_room(&maze).unwrap();
                    for (row, line) in maze.data.iter().enumerate().skip(first.0) {
                        for (col, &cell) in line.iter().enumerate().skip(first.1) {
                            let (to_row, to_col) = (row + 1 - first.0, col + 1 - first.1);
                            if to_row + 1 < back.rows() && to_col + 1 < back.cols() {
                                assert_eq!(back.data[to_row][to_col], cell, "{row},{col}");
                            }
                        }
                    }
                    held += 1;
                }
            }
        }
        assert!(held > 15, "{held}");
    }

    #[test]
    fn a_gap_in_the_outer_wall_is_closed_when_written() {
        let mut maze = parse_maze(MAP).unwrap();
        maze.data[0][1] = OPEN;
        maze.data[5][6] = OPEN;
        assert_eq!(map_text(&maze).as_deref(), Some(MAP));
    }

    #[test]
    fn broken_maps_are_refused_with_the_line() {
        let changed = |line: usize, to: &str| {
            let mut lines: Vec<&str> = MAP.lines().collect();
            lines[line - 1] = to;
            lines.join("\n")
        };
        let width = |line, found| FileError::MapWidth { line, expected: 13, found };
        for (map, error) in [
            (changed(4, "|   |      |"), width(4, 12)),
            (changed(4, "|   |        |"), width(4, 14)),
            (changed(4, ""), width(4, 0)),
            (changed(1, "+---+---+---"), width(1, 12)),
            (changed(1, "+---+   +---+"), FileError::MapGap { line: 1 }),
            (changed(4, "    |       |"), FileError::MapGap { line: 4 }),
            (changed(7, "+---+---+- -+"), FileError::MapGap { line: 7 }),
            (MAP.lines().take(6).collect::<Vec<_>>().join("\n"), FileError::MapCut { line: 6 }),
            ("+---+".to_owned(), FileError::MapCut { line: 1 }),
        ] {
            let found = parse_maze(&map).unwrap_err();
            assert!(!found.to_string().is_empty());
            assert_eq!(found, error, "{map}");
        }
    }

    #[test]
    fn mazes_a_map_cannot_hold_are_not_written() {
        let rooms = parse_maze(MAP).unwrap();
        assert!(fits(&rooms));
        let changed = |change: fn(&mut Maze)| {
            let mut maze = rooms.clone();
            change(&mut maze);
            maze
        };
        for (what, maze) in [
            ("a shape without square rooms", changed(|m| m.unit_shape = UnitShape::Hexagon)),
            ("joined edges", changed(|m| m.set_wrap(Wrap::Both))),
            ("terrain", changed(|m| m.set_terrain(1, 1, Terrain::Mud))),
            ("a cell left out", changed(|m| m.data[0][1] = crate::maze::VOID)),
            ("a filled room", changed(|m| m.data[1][1] = BLOCK)),
            ("an open corner", changed(|m| m.data[2][2] = OPEN)),
            ("no rooms", Maze::new(UnitShape::Square, 4, 4, OPEN)),
        ] {
            assert_eq!(map_text(&maze), None, "{what}");
        }
    }

    #[test]
    fn the_extension_tells_a_map_from_a_maze_file() {
        assert!(is_map_path(Path::new("a/b.txt")) && is_map_path(Path::new("B.TXT")));
        assert!(!is_map_path(Path::new("a.maze")) && !is_map_path(Path::new("txt")));
        assert!(is_map(MAP) && !is_map("octagon-square\n1") && !is_map(""));
    }
}
