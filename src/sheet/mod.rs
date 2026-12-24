//! Printable sheets: mazes laid out on pages of a PDF, a few to a page, each with its caption and
//! a QR code of its maze code, and pages of solutions after them if asked. The command line and the
//! window both make them here.

mod job;
mod pdf;
mod set;

use crate::cli::Paper;
use crate::geometry::Point;
use crate::geometry::centres::centre;
use crate::geometry::walls::{maze_walls, outlines};
use crate::maze::{Maze, Node};
pub(crate) use job::Job;
pub(crate) use job::Printed;
use pdf::{At, Document, Page, text_width};
pub(crate) use set::{Recipe, Set, route_between};

/// The most mazes in a set.
pub(crate) const MOST: u32 = 500;
/// The most cells a set made in the window has over all its mazes. The PDF takes about 45 bytes a cell and 30 kB a QR code,
/// twice that with solutions, and a browser holds it in memory.
const MOST_CELLS: usize = 1_000_000;

/// The most mazes of `cells` cells the window puts in one set.
pub(crate) fn most_of(cells: usize) -> u32 {
    (MOST_CELLS / cells.max(1)).clamp(1, MOST as usize) as u32
}

/// The most mazes across a page, and down it.
pub(crate) const MOST_ACROSS: u8 = 6;

/// The page's width and height, in points.
fn page_size(paper: Paper) -> (f32, f32) {
    match paper {
        Paper::A4 => (595.0, 842.0),
        Paper::Letter => (612.0, 792.0),
    }
}

/// How the mazes go on the pages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Layout {
    pub(crate) paper: Paper,
    /// Mazes across and down each page.
    pub(crate) across: usize,
    pub(crate) down: usize,
    /// Pages of solutions after the mazes.
    pub(crate) solutions: bool,
}

/// One maze for a sheet.
pub(crate) struct Entry {
    pub(crate) maze: Maze,
    /// Where the walk starts and ends, marked on the maze, and the route between them.
    pub(crate) ends: Option<(Node, Node)>,
    pub(crate) route: Vec<Node>,
    /// The words under the maze.
    pub(crate) caption: String,
    /// A maze code, shown as text and as a QR code to open the same maze in the window.
    pub(crate) code: Option<String>,
}

impl Layout {
    /// How many mazes a page holds.
    fn per_page(self) -> usize {
        (self.across * self.down).max(1)
    }

    /// How many pages `mazes` take, those of solutions included.
    pub(crate) fn pages(self, mazes: usize) -> usize {
        mazes.div_ceil(self.per_page()) * if self.solutions { 2 } else { 1 }
    }
}

const MARGIN: f32 = 36.0;
/// Room under each maze for its caption and QR code.
const FOOTER: f32 = 46.0;
const GAP: f32 = 14.0;
const INK: u32 = 0x00_00_00;
const START: u32 = 0x1e_9e_4a;
const GOAL: u32 = 0x00d6_3232;
const ROUTE: u32 = 0xe0_7b_1a;

/// The sheets as the bytes of a PDF.
pub(crate) fn sheets(entries: &[Entry], layout: Layout) -> Vec<u8> {
    let mut document = Document::new(page_size(layout.paper));
    for number in 0..layout.pages(entries.len()) {
        draw_page(&mut document, entries, layout, number);
    }
    document.bytes()
}

/// Draws page `number`, counted from 0, after those before it: the mazes first, then their solutions.
fn draw_page(document: &mut Document, entries: &[Entry], layout: Layout, number: usize) {
    let size = page_size(layout.paper);
    let of_mazes = entries.len().div_ceil(layout.per_page());
    let (solved, number) = (number >= of_mazes, number % of_mazes.max(1));
    let on_page = entries.iter().skip(number * layout.per_page()).take(layout.per_page());
    document.page(|page| {
        let width = (size.0 - 2.0 * MARGIN - GAP * (layout.across - 1) as f32) / layout.across as f32;
        let height = (size.1 - 2.0 * MARGIN - GAP * (layout.down - 1) as f32) / layout.down as f32;
        for (i, entry) in on_page.enumerate() {
            let (col, row) = (i % layout.across, i / layout.across);
            let corner = (MARGIN + col as f32 * (width + GAP), MARGIN + row as f32 * (height + GAP));
            draw_entry(page, entry, corner, (width, height), solved);
        }
    });
}

/// Draws `entry` in the box at `corner`, `size` big: the maze above, its footer below.
fn draw_entry(page: &mut Page, entry: &Entry, corner: At, size: (f32, f32), solved: bool) {
    let room = (size.0, (size.1 - FOOTER).max(1.0));
    let shapes = outlines(&entry.maze, 1.0);
    let corners = shapes.iter().flatten();
    let (low, high) = corners.fold(((f32::MAX, f32::MAX), (f32::MIN, f32::MIN)), |(low, high), &(x, y)| {
        ((low.0.min(x), low.1.min(y)), (high.0.max(x), high.1.max(y)))
    });
    if low.0 > high.0 {
        return;
    }
    let (wide, high_) = ((high.0 - low.0).max(1.0), (high.1 - low.1).max(1.0));
    let scale = (room.0 / wide).min(room.1 / high_);
    let offset = (corner.0 + (room.0 - wide * scale) / 2.0, corner.1 + (room.1 - high_ * scale) / 2.0);
    let place = |(x, y): Point| (offset.0 + (x - low.0) * scale, offset.1 + (y - low.1) * scale);
    // About how wide a cell is on the page, for the thickness of lines and dots.
    let cell = shapes.iter().find(|shape| !shape.is_empty()).map_or(1.0, |shape| {
        let xs = shape.iter().map(|p| p.0);
        (xs.clone().fold(f32::MIN, f32::max) - xs.fold(f32::MAX, f32::min)) * scale
    });

    let walls: Vec<Vec<At>> = maze_walls(&entry.maze, &shapes, 1.0)
        .into_iter()
        .map(|(a, b)| vec![place(a), place(b)])
        .collect();
    page.stroke(&walls, (cell * 0.08).clamp(0.4, 2.0), INK);

    let cols = entry.maze.cols();
    let middle = |node: Node| place(centre(&shapes[node.row * cols + node.col]));
    if solved && entry.route.len() > 1 {
        // A step across a joined edge leaves the page and comes back: the line breaks there.
        let mut runs = vec![vec![middle(entry.route[0])]];
        for pair in entry.route.windows(2) {
            let (from, to) = (middle(pair[0]), middle(pair[1]));
            if (to.0 - from.0).hypot(to.1 - from.1) > cell * 2.5 {
                runs.push(vec![]);
            }
            runs.last_mut().unwrap().push(to);
        }
        page.stroke(&runs, (cell * 0.3).max(0.6), ROUTE);
    }
    if let Some((start, goal)) = entry.ends {
        page.dot(middle(start), cell * 0.3, START);
        page.dot(middle(goal), cell * 0.3, GOAL);
    }
    footer(page, entry, (corner.0, corner.1 + size.1 - FOOTER), size.0, solved);
}

/// The caption and maze code under a maze, and the code's QR at the right.
fn footer(page: &mut Page, entry: &Entry, corner: At, width: f32, solved: bool) {
    let qr = entry.code.as_deref().and_then(qr_modules);
    let qr_size = FOOTER - 6.0;
    let text_room = width - if qr.is_some() { qr_size + 8.0 } else { 0.0 };
    let caption = if solved {
        format!("Solution: {}", entry.caption)
    } else {
        entry.caption.clone()
    };
    let mut y = corner.1 + 14.0;
    for line in wrap(&caption, 9.0, text_room).into_iter().take(1) {
        page.text((corner.0, y), 9.0, &line);
        y += 11.0;
    }
    if let Some(code) = &entry.code {
        for line in wrap(code, 7.0, text_room).into_iter().take(3) {
            page.text((corner.0, y), 7.0, &line);
            y += 8.5;
        }
    }
    if let Some((count, dark)) = qr {
        let module = qr_size / count as f32;
        let left = corner.0 + width - qr_size;
        for (i, _) in dark.iter().enumerate().filter(|(_, dark)| **dark) {
            let at = (left + (i % count) as f32 * module, corner.1 + 4.0 + (i / count) as f32 * module);
            // A hair bigger, so neighbouring modules print without seams.
            page.square(at, module + 0.05, INK);
        }
    }
}

/// The modules of `text`'s QR code, row by row, and how many there are across; none if it does
/// not fit in one.
fn qr_modules(text: &str) -> Option<(usize, Vec<bool>)> {
    let code = qrcode::QrCode::with_error_correction_level(text, qrcode::EcLevel::L).ok()?;
    let dark = code.to_colors().into_iter().map(|color| color == qrcode::Color::Dark).collect();
    Some((code.width(), dark))
}

/// `text` in lines no wider than `room` at `size`, broken after `;` or a space where it can be.
fn wrap(text: &str, size: f32, room: f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split_inclusive([';', ' ']) {
        let line = lines.last_mut().unwrap();
        if !line.is_empty() && text_width(&format!("{line}{word}"), size) > room {
            lines.push(word.to_owned());
        } else {
            line.push_str(word);
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{GenerateOptions, blank_maze, start_cell};
    use crate::maze::UnitShape;
    use std::time::Duration;

    #[test]
    fn long_codes_break_after_their_separators() {
        let lines = wrap("square;40x40;dfs;seed=12345;start=20,20", 7.0, 60.0);
        assert!(lines.len() > 1);
        assert!(
            lines
                .iter()
                .all(|line| text_width(line.trim_end(), 7.0) <= 60.0 || !line.contains(';'))
        );
        assert_eq!(lines.concat(), "square;40x40;dfs;seed=12345;start=20,20");
    }

    #[test]
    fn a_code_makes_a_square_qr() {
        let (count, dark) = qr_modules("square;20x20;dfs;seed=1").unwrap();
        assert_eq!(dark.len(), count * count);
        assert!(dark[0], "the finder pattern's corner is dark");
    }

    /// A set of small mazes, one seed each.
    fn set() -> Set {
        let blank = blank_maze(UnitShape::Square, 9, 9, 1.0);
        Set {
            size: (9, 9),
            starts: start_cell(&blank).into_iter().collect(),
            goal: None,
            level: None,
            recipe: Box::new(|seed| (None, GenerateOptions { seed, ..Default::default() })),
            blank,
        }
    }

    #[test]
    fn sheets_written_step_by_step_are_those_written_at_once() {
        let layout = Layout {
            paper: Paper::A4,
            across: 2,
            down: 1,
            solutions: true,
        };
        let mut job = Job::of_set(set(), u32::MAX, 3, layout);
        let mut steps = 1;
        let stepped = loop {
            match job.work_for(Duration::ZERO) {
                Some(printed) => break printed,
                None => steps += 1,
            }
        };
        assert_eq!(steps, 3 + 4 + 1, "a maze or a page a step, then the file");
        let entries: Vec<Entry> = [u32::MAX, 0, 1].into_iter().map(|seed| set().make(seed).entry).collect();
        assert!(stepped.bytes == sheets(&entries, layout));
        assert_eq!(stepped.missed, 0);
        assert!(Job::of_set(set(), u32::MAX, 3, layout).finish().bytes == stepped.bytes);
    }

    #[test]
    fn sets_are_smaller_the_larger_their_mazes() {
        assert_eq!((most_of(0), most_of(41 * 41), most_of(500 * 500)), (MOST, MOST, 4));
        assert_eq!(most_of(usize::MAX), 1);
        let layout = |solutions| Layout {
            paper: Paper::A4,
            across: 2,
            down: 3,
            solutions,
        };
        assert_eq!([1, 6, 7].map(|mazes| layout(false).pages(mazes)), [1, 1, 2]);
        assert_eq!(layout(true).pages(7), 4);
    }
}
