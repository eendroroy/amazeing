//! The status row under the canvas: what the maze is and what the last run found on the left, and
//! the cell under the pointer and the zoom on the right. When the row is short, the least useful
//! pieces give way first; hovering any piece says what it is.

use super::App;
use super::session::Session;
use super::text;
use crate::engine::{Difficulty, MazeStats};
use crate::maze::{BLOCK, OPEN, Terrain};
use eframe::egui;

/// Where a piece of the status sits.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Zone {
    /// What the maze is, on the left.
    Maze,
    /// The run in progress or the last one's result, after the maze.
    Run,
    /// The cell under the pointer and the zoom, on the right.
    Pointer,
}

/// One piece of the status: a quiet name, a value, and what it means.
#[derive(Clone, Debug, PartialEq)]
struct Piece {
    zone: Zone,
    /// 0 always shows; higher numbers give way first when the row is short.
    rank: u8,
    name: &'static str,
    value: String,
    tip: &'static str,
}

impl Piece {
    /// A piece whose value's digits are written in the language shown.
    fn new(zone: Zone, rank: u8, name: &'static str, value: impl Into<String>, tip: &'static str) -> Self {
        Self {
            zone,
            rank,
            name,
            value: text::number(&value.into()),
            tip,
        }
    }
}

/// Between the pieces of a zone, and between the maze and the run.
const SEPARATOR: &str = " · ";
const ZONE_SEPARATOR: &str = "  |  ";
/// Between a piece's name and its value, in points.
const NAME_GAP: f32 = 3.0;
/// The least space between the pieces on the left and those on the right, in points.
const GROUP_GAP: f32 = 24.0;

/// Which pieces to show in `room` points, given each one's rank and width: drops the highest rank
/// first, and of equal ranks the later one, until the rest fit, never dropping rank 0. `gap` is the
/// room each piece after the first takes besides its own width.
fn fit(pieces: &[(u8, f32)], gap: f32, room: f32) -> Vec<bool> {
    let mut kept = vec![true; pieces.len()];
    let width = |kept: &[bool]| {
        let shown: Vec<f32> = pieces.iter().zip(kept).filter(|(_, k)| **k).map(|((_, w), _)| *w).collect();
        shown.iter().sum::<f32>() + gap * shown.len().saturating_sub(1) as f32
    };
    let mut order: Vec<usize> = (0..pieces.len()).filter(|&i| pieces[i].0 > 0).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(pieces[i].0), std::cmp::Reverse(i)));
    for index in order {
        if width(&kept) <= room {
            break;
        }
        kept[index] = false;
    }
    kept
}

/// A count with its thousands grouped, as `12,345`.
fn grouped(count: usize) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// A watched run's length, as `0:04.2`.
pub(super) fn clock(seconds: f32) -> String {
    let tenths = (seconds.max(0.0) * 10.0) as u64;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

impl App {
    /// The status row. `stats` describes the shown maze, when it is made and not being built.
    pub(super) fn status_row(
        &self,
        ui: &mut egui::Ui,
        cell: Option<(usize, usize)>,
        stats: Option<MazeStats>,
        difficulty: Option<Difficulty>,
    ) {
        if let Some(error) = &self.prompts.error {
            let text = egui::RichText::new(error).color(ui.visuals().error_fg_color);
            let label = ui.add(egui::Label::new(text).truncate()).on_hover_text(error);
            announce(ui, &label, error, egui::accesskit::Live::Assertive);
            return;
        }
        if let Some(notice) = &self.prompts.notice
            && cell.is_none()
        {
            let label = ui.add(egui::Label::new(notice).truncate()).on_hover_text(notice);
            announce(ui, &label, notice, egui::accesskit::Live::Polite);
            return;
        }
        // A phone has no room for these in the playback row: a run's message, or a new hint for a while.
        if self.style.layout.compact() && cell.is_none() {
            // A press on an off control says why it is off, as a mouse's tooltip would.
            if let Some(reason) = super::reasons::pressed(ui.ctx(), super::HINT_SECONDS) {
                ui.add(egui::Label::new(egui::RichText::new(&reason).weak()).truncate())
                    .on_hover_text(&reason);
                return;
            }
            let message = self.session.as_ref().and_then(|session| session.message.as_deref());
            let (hint, since) = &self.style.hint;
            let fresh = ui.input(|i| i.time) - since < super::HINT_SECONDS;
            if let Some(text) = message
                .or_else(|| fresh.then_some(hint.as_str()))
                .filter(|text| !text.is_empty())
            {
                ui.add(egui::Label::new(egui::RichText::new(text).weak()).truncate())
                    .on_hover_text(text);
                return;
            }
        }
        let pieces = self.status_pieces(cell, stats, difficulty);
        let font = egui::TextStyle::Body.resolve(ui.style());
        let measure = |text: &str| {
            ui.painter()
                .layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE)
                .size()
                .x
        };
        let widths: Vec<(u8, f32)> = pieces
            .iter()
            .map(|piece| {
                let name = if piece.name.is_empty() { 0.0 } else { measure(piece.name) + NAME_GAP };
                (piece.rank, name + measure(&piece.value))
            })
            .collect();
        // Each piece after the first takes a separator, with a widget gap on each side of it. One of
        // them is the wider zone separator, and the left and right groups keep some space between them.
        let spacing = ui.spacing().item_spacing.x;
        let gap = measure(SEPARATOR) + 2.0 * spacing;
        let reserved = measure(ZONE_SEPARATOR) - measure(SEPARATOR) + GROUP_GAP;
        let kept = fit(&widths, gap, ui.available_width() - reserved);
        let shown = |zone: Zone| -> Vec<&Piece> {
            pieces
                .iter()
                .zip(&kept)
                .filter(|(piece, k)| **k && piece.zone == zone)
                .map(|(piece, _)| piece)
                .collect()
        };
        let row = ui.horizontal(|ui| {
            let maze = shown(Zone::Maze);
            let run = shown(Zone::Run);
            pieces_ui(ui, &maze);
            if !maze.is_empty() && !run.is_empty() {
                ui.weak(ZONE_SEPARATOR);
            }
            pieces_ui(ui, &run);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut pointer = shown(Zone::Pointer);
                pointer.reverse();
                for (index, piece) in pointer.iter().enumerate() {
                    if index > 0 {
                        ui.weak(SEPARATOR);
                    }
                    piece_ui(ui, piece, true);
                }
            });
        });
        // A screen reader hears every piece about the maze and the run, also those the row had no room for,
        // and hears it again when it changes; the cell under the pointer is left out, as it changes all the time.
        let spoken = spoken(&pieces);
        let whole = ui.interact(row.response.rect, ui.scope_id().with("status, spoken"), egui::Sense::hover());
        announce(ui, &whole, &spoken, egui::accesskit::Live::Polite);
    }

    /// Everything the status could show, in order within each zone.
    fn status_pieces(
        &self,
        cell: Option<(usize, usize)>,
        stats: Option<MazeStats>,
        difficulty: Option<Difficulty>,
    ) -> Vec<Piece> {
        let Some(session) = self.on_canvas() else { return vec![] };
        let mut pieces = maze_pieces(session, stats, difficulty);
        pieces.extend(self.run_pieces(session));
        if let Some(cell) = cell {
            pieces.extend(pointer_pieces(session, cell));
        }
        let zoom = format!("{:.0}%", session.canvas.zoom() * 100.0);
        pieces.push(Piece::new(Zone::Pointer, 0, "", zoom, text::status_zoom_hint()));
        pieces
    }

    /// The run's pieces: a race's places, landmarks being picked, search steps, or the report of a solve.
    fn run_pieces(&self, session: &Session) -> Vec<Piece> {
        use Zone::Run;
        let mut pieces = vec![];
        let race = self.race.as_ref().filter(|race| !race.instant);
        if let Some(race) = race.filter(|race| race.lanes.iter().any(|lane| lane.place.is_some())) {
            let mut placed: Vec<_> = race
                .lanes
                .iter()
                .filter_map(|lane| Some((lane.place?, &lane.contender)))
                .collect();
            placed.sort_by_key(|(place, _)| *place);
            let order = placed
                .iter()
                .take(3)
                .map(|(place, solver)| text::status_place(*place, &solver.title()))
                .collect::<Vec<_>>();
            pieces.push(Piece::new(Run, 2, "", order.join("  "), text::status_places_hint()));
        } else if let Some((picked, of)) = session.preparing() {
            let value = format!("{picked}/{of}");
            pieces.push(Piece::new(Run, 2, text::status_landmark(), value, text::status_landmark_hint()));
        } else if session.search_steps() > 0 {
            pieces.push(Piece::new(
                Run,
                2,
                text::status_step(),
                grouped(session.search_steps()),
                text::status_step_hint(),
            ));
        }
        if let Some(report) = session
            .view
            .report
            .as_ref()
            .filter(|_| self.race.is_none() && !session.is_running())
        {
            let route = match report.path.len() {
                0 => text::status_no_route().to_owned(),
                cells => grouped(cells),
            };
            pieces.push(Piece::new(Run, 2, text::status_route(), route, text::status_route_hint()));
            pieces.push(Piece::new(
                Run,
                3,
                text::status_visited(),
                grouped(report.visited),
                text::status_visited_hint(),
            ));
            if let Some((cost, cheapest)) = report.cost {
                let value = format!("{} / {}", grouped(cost as usize), grouped(cheapest as usize));
                pieces.push(Piece::new(Run, 3, text::status_cost(), value, text::status_cost_hint()));
            }
            let ms = text::status_ms(report.elapsed.as_secs_f64() * 1000.0);
            pieces.push(Piece::new(Run, 4, "", ms, text::status_time_hint()));
        }
        pieces
    }
}

/// The maze's pieces: size, seed, difficulty, dead ends and loops.
fn maze_pieces(session: &Session, stats: Option<MazeStats>, difficulty: Option<Difficulty>) -> Vec<Piece> {
    use Zone::Maze;
    let maze = session.canvas.maze();
    let mut pieces = vec![Piece::new(
        Maze,
        0,
        "",
        text::status_size(&super::pickers::shape_title(maze.unit_shape), maze.rows(), maze.cols()),
        text::status_size_hint(),
    )];
    if let Some(seed) = session.seed {
        // The seed is typed back in (`seed=42`), so it keeps ASCII digits.
        let mut piece = Piece::new(Maze, 4, text::status_seed(), "", text::status_seed_hint());
        piece.value = seed.to_string();
        pieces.push(piece);
    }
    if let Some(difficulty) = difficulty {
        pieces.push(Piece::new(
            Maze,
            3,
            text::status_difficulty(),
            format!("{} {}", difficulty.level.title(), difficulty.score),
            text::status_difficulty_hint(),
        ));
    }
    if let Some(stats) = stats {
        pieces.push(Piece::new(
            Maze,
            5,
            text::status_dead_ends(),
            grouped(stats.dead_ends),
            text::status_dead_ends_hint(),
        ));
        pieces.push(Piece::new(Maze, 6, text::status_loops(), grouped(stats.loops), text::status_loops_hint()));
    }
    pieces
}

/// The pointer's pieces: the cell under it, what it is, its role as an end, and its place along the route.
fn pointer_pieces(session: &Session, (row, col): (usize, usize)) -> Vec<Piece> {
    use Zone::Pointer;
    let maze = session.canvas.shown_maze();
    let mut pieces = vec![];
    pieces.push(Piece::new(Pointer, 1, text::status_cell(), format!("{row},{col}"), text::status_cell_hint()));
    let kind = match (maze.data[row][col], maze.terrain(row, col)) {
        (OPEN, Terrain::Mud) => text::status_mud(Terrain::Mud.cost()),
        (OPEN, Terrain::Water) => text::status_water(Terrain::Water.cost()),
        (OPEN, _) => text::status_open().to_owned(),
        (BLOCK, _) => text::status_wall().to_owned(),
        _ => text::status_outside().to_owned(),
    };
    pieces.push(Piece::new(Pointer, 2, "", kind, text::status_kind_hint()));
    let selection = session.selection();
    let at = |node: &crate::maze::Node| (node.row, node.col) == (row, col);
    let role = match selection.sources.iter().position(at) {
        Some(0) => Some(text::status_start_word().to_owned()),
        Some(index) => Some(text::status_start(index + 1)),
        None => selection
            .destination
            .as_ref()
            .filter(|node| at(node))
            .map(|_| text::status_goal().to_owned()),
    };
    if let Some(role) = role {
        pieces.push(Piece::new(Pointer, 2, "", role, text::status_end_hint()));
    }
    let route = session.route();
    if !session.is_running()
        && let Some(index) = route.iter().position(at)
    {
        let value = format!("{} / {}", grouped(index + 1), grouped(route.len()));
        pieces.push(Piece::new(Pointer, 3, text::status_route(), value, text::status_along_hint()));
    }
    pieces
}

/// The pieces of a zone, left to right.
/// The maze and run pieces as one sentence-like line: each name, then its value.
fn spoken(pieces: &[Piece]) -> String {
    let said: Vec<String> = pieces
        .iter()
        .filter(|piece| piece.zone != Zone::Pointer)
        .map(|piece| {
            if piece.name.is_empty() {
                piece.value.clone()
            } else {
                format!("{} {}", piece.name, piece.value)
            }
        })
        .collect();
    said.join(", ")
}

/// Gives `response` the label `text` for screen readers, read out again as it changes, `live`.
pub(super) fn announce(ui: &egui::Ui, response: &egui::Response, text: &str, live: egui::accesskit::Live) {
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    ui.ctx().accesskit_node_builder(response.id, |node| node.set_live(live));
}

fn pieces_ui(ui: &mut egui::Ui, pieces: &[&Piece]) {
    for (index, piece) in pieces.iter().enumerate() {
        if index > 0 {
            ui.weak(SEPARATOR);
        }
        piece_ui(ui, piece, false);
    }
}

/// A piece: its name quiet, its value plain, and its meaning on hover. In a right-to-left row the
/// value is added first, so that it still reads name then value.
fn piece_ui(ui: &mut egui::Ui, piece: &Piece, right_to_left: bool) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = NAME_GAP;
        let name = |ui: &mut egui::Ui| (!piece.name.is_empty()).then(|| ui.weak(piece.name));
        let (first, second) = if right_to_left {
            let value = ui.label(&piece.value);
            (value, name(ui))
        } else {
            let name = name(ui);
            (ui.label(&piece.value), name)
        };
        let hovered = first.hovered() || second.as_ref().is_some_and(egui::Response::hovered);
        if hovered {
            first.show_tooltip_text(piece.tip);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_least_useful_pieces_give_way_first() {
        let pieces = [(0, 100.0), (3, 50.0), (1, 40.0), (3, 50.0), (0, 30.0)];
        // Everything fits.
        assert_eq!(fit(&pieces, 10.0, 1000.0), vec![true; 5]);
        // Of the two rank-3 pieces, the later goes first.
        assert_eq!(fit(&pieces, 10.0, 300.0), vec![true, true, true, false, true]);
        assert_eq!(fit(&pieces, 10.0, 200.0), vec![true, false, true, false, true]);
        // Rank 0 stays even when nothing fits.
        assert_eq!(fit(&pieces, 10.0, 10.0), vec![true, false, false, false, true]);
    }

    #[test]
    fn counts_and_times_read_easily() {
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1_000), "1,000");
        assert_eq!(grouped(1_234_567), "1,234,567");
        assert_eq!(clock(4.25), "0:04.2");
        assert_eq!(clock(65.0), "1:05.0");
    }

    #[test]
    fn the_cell_under_the_pointer_is_what_a_changing_maze_shows() {
        use crate::maze::living::Living;
        use crate::maze::{Maze, Random, UnitShape, generator};
        let mut maze = Maze::new(UnitShape::Square, 11, 11, BLOCK);
        let source = maze.factory().at(0, 0).unwrap();
        let random = &mut Random::new(3);
        generator::wilson(&mut maze, random, &[source]).run();
        let mut links = Living::of(&maze, source).unwrap();
        let mut session = Session::open("m.maze".into(), maze, &crate::cli::ColorScheme::default());
        let change = std::iter::repeat_with(|| links.shift(random, &[])).flatten().next().unwrap();
        let kinds = |session: &Session| {
            [change.opened, change.closed].map(|node| pointer_pieces(session, (node.row, node.col))[1].value.clone())
        };
        let (wall, open) = (text::status_wall().to_owned(), text::status_open().to_owned());
        assert_eq!(kinds(&session), [wall.clone(), open.clone()]);
        session.canvas.change_copy(&[change]);
        assert_eq!(kinds(&session), [open.clone(), wall.clone()]);
        session.canvas.take_back();
        assert_eq!(kinds(&session), [wall, open]);
    }
}
