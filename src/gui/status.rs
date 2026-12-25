//! The status under the canvas: what the maze is and what the last run found on the left, and the cell under the pointer
//! and the zoom on the right. When it is short of room, the least useful pieces give way first, and a count says how
//! many; a click lists them all. Hovering any piece says what it is.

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
    /// Whether the bar shows the name too, or only the list, where the value speaks for itself.
    named: bool,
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
            named: true,
            value: text::number(&value.into()),
            tip,
        }
    }

    /// A piece whose name only the list shows.
    fn unnamed(zone: Zone, rank: u8, name: &'static str, value: impl Into<String>, tip: &'static str) -> Self {
        let piece = Self::new(zone, rank, name, value, tip);
        Self { named: false, ..piece }
    }
}

/// A line the status shows for a while after it changes.
#[derive(Default)]
pub(super) struct Fresh {
    text: String,
    /// For how many seconds it has shown, and when it last did, if it still does.
    shown: f64,
    last: Option<f64>,
}

impl Fresh {
    /// Whether `text`, said now, is new enough to show for `seconds`; asks for the frame that takes it away. While it is
    /// `covered` by something else its time stands still.
    fn shows(&mut self, ui: &egui::Ui, text: &str, seconds: f64, covered: bool) -> bool {
        let now = ui.input(|i| i.time);
        if self.text != text {
            *self = Self {
                text: text.to_owned(),
                ..Self::default()
            };
        }
        self.shown += self.last.map_or(0.0, |last| now - last);
        self.last = (!covered).then_some(now);
        let left = seconds - self.shown;
        let shows = !covered && left > 0.0 && !text.is_empty();
        if shows {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
        }
        shows
    }
}

/// What the status says in place of its pieces.
enum Said {
    Error(String),
    Notice(String),
    /// Why a pressed control is off, a run's message or a hint.
    Quiet(String),
}

impl Said {
    fn text(&self) -> &str {
        match self {
            Self::Error(text) | Self::Notice(text) | Self::Quiet(text) => text,
        }
    }

    fn rich(&self, ui: &egui::Ui) -> egui::RichText {
        let text = egui::RichText::new(self.text());
        match self {
            Self::Error(_) => text.color(ui.visuals().error_fg_color),
            Self::Notice(_) => text,
            Self::Quiet(_) => text.weak(),
        }
    }
}

/// The list of every piece, which a click on the status opens.
fn list_id() -> egui::Id {
    egui::Id::unique("status list")
}

pub(super) fn list_open(ctx: &egui::Context) -> bool {
    egui::Popup::is_id_open(ctx, list_id())
}

pub(super) fn close_list(ctx: &egui::Context) {
    if list_open(ctx) {
        egui::Popup::close_id(ctx, list_id());
    }
}

/// Between the pieces of a zone, and between the maze and the run.
const SEPARATOR: &str = " · ";
const ZONE_SEPARATOR: &str = "  |  ";
/// Between a piece's name and its value, in points.
const NAME_GAP: f32 = 3.0;
/// The least space between the pieces on the left and those on the right, in points.
const GROUP_GAP: f32 = 24.0;
/// The room at each end of the status, inside its outline, in points.
const SIDE: f32 = 6.0;
/// How long a run's message shows before the pieces come back, in seconds.
const MESSAGE_SECONDS: f64 = 8.0;
/// How wide the list's lines are at most, and what its frame and the gap under it take of its height, in points.
const LIST_WIDTH: f32 = 320.0;
const LIST_MARGIN: f32 = 24.0;
/// The room between the list's names and values, and between its lines, in points.
const LIST_SPACING: egui::Vec2 = egui::vec2(16.0, 3.0);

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
    /// The status, in the room `ui` has. `stats` describes the shown maze, when it is made and not being built.
    pub(super) fn status_row(
        &mut self,
        ui: &mut egui::Ui,
        cell: Option<(usize, usize)>,
        stats: Option<MazeStats>,
        difficulty: Option<Difficulty>,
    ) {
        let rect = ui.max_rect();
        let pieces = self.status_pieces(cell, stats, difficulty);
        let said = self.status_says(ui, cell.is_some());
        let button = self.status_button(ui, rect);

        let mut hovered = false;
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let inner = egui::UiBuilder::new()
            .max_rect(rect.shrink2(egui::vec2(SIDE, 0.0)))
            .layout(layout);
        ui.scope_builder(inner, |ui| {
            // A click is the button's under the text, whose values the list has to select and copy.
            ui.style_mut().interaction.selectable_labels = false;
            if let Some(said) = &said {
                let text = said.rich(ui);
                ui.add(egui::Label::new(text).truncate());
            } else {
                hovered = pieces_row(ui, &pieces, !list_open(ui.ctx()));
            }
        });

        // A screen reader hears the message, then every piece about the maze and the run, also those there was no room
        // for, and hears it again when it changes; the cell under the pointer is left out, as it changes all the time.
        let mut whole = spoken(&pieces);
        let mut live = egui::accesskit::Live::Polite;
        if let Some(Said::Error(text) | Said::Notice(text)) = &said {
            whole = format!("{text} {whole}");
        }
        if matches!(said, Some(Said::Error(_))) {
            live = egui::accesskit::Live::Assertive;
        }
        let node = ui.interact(rect, button.id.with("spoken"), egui::Sense::hover());
        announce(ui, &node, whole.trim(), live);

        if self.frame_held() {
            // It would land in the video.
            close_list(ui.ctx());
            return;
        }
        let hint = self.hint(self.style.touch);
        let mut lines: Vec<egui::RichText> = said.iter().map(|said| said.rich(ui)).collect();
        if said.as_ref().is_none_or(|said| said.text() != hint) {
            lines.push(egui::RichText::new(hint).weak());
        }
        if !hovered && !list_open(ui.ctx()) {
            button.clone().on_hover_ui(|ui| {
                for line in &lines {
                    ui.label(line.clone());
                }
                ui.label(text::status_all());
            });
        }
        egui::Popup::from_toggle_button_response(&button)
            .id(list_id())
            .align(egui::RectAlign::TOP_START)
            .gap(super::menus::MENU_GAP)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                // It grows with its pieces, and only a window too low for them all scrolls it.
                let room = button.rect.top() - LIST_MARGIN;
                let scroll = egui::ScrollArea::vertical().max_height(room).min_scrolled_height(room);
                scroll.show(ui, |ui| list(ui, &lines, &pieces));
            });
    }

    /// The button behind the status, which opens the list; off while the canvas is held for a video.
    fn status_button(&self, ui: &egui::Ui, rect: egui::Rect) -> egui::Response {
        let on = !self.frame_held();
        let sense = if on { egui::Sense::click() } else { egui::Sense::hover() };
        let button = ui.interact(rect, egui::Id::unique("status"), sense);
        let open = list_open(ui.ctx());
        button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, on, open, text::status_all()));
        if on && (button.hovered() || open) {
            let outline = ui.visuals().widgets.hovered.bg_stroke;
            let rounding = ui.visuals().widgets.hovered.corner_radius;
            ui.painter()
                .rect_stroke(rect.shrink2(egui::vec2(0.0, 3.0)), rounding, outline, egui::StrokeKind::Inside);
        }
        button
    }

    /// What the status says instead of its pieces: an error, the app's answer to a key, and unless the pointer is on a
    /// cell a notice, why a pressed control is off, a run's new message or a new hint.
    fn status_says(&mut self, ui: &egui::Ui, on_cell: bool) -> Option<Said> {
        // The answer to a key shows wherever the pointer is.
        let answer = super::reasons::said(ui.ctx(), super::HINT_SECONDS);
        // A press on an off control says why it is off, as a mouse's tooltip would.
        let reason = super::reasons::pressed(ui.ctx(), super::HINT_SECONDS).filter(|_| self.style.touch);
        let first = match (&self.prompts.error, answer, &self.prompts.notice) {
            (Some(error), ..) => Some(Said::Error(error.clone())),
            (_, Some(answer), _) => Some(Said::Quiet(answer)),
            _ if on_cell => None,
            (.., Some(notice)) => Some(Said::Notice(notice.clone())),
            _ => reason.map(Said::Quiet),
        };
        // A message shows nowhere else, so it waits its turn; the list always has the hint.
        let covered = on_cell || first.is_some();
        let message = self
            .session
            .as_ref()
            .and_then(|session| session.message.as_deref())
            .unwrap_or_default();
        let message = (self.style.message.shows(ui, message, MESSAGE_SECONDS, covered)).then(|| message.to_owned());
        let hint = self.hint(self.style.touch);
        let hint = (self.style.hint.shows(ui, hint, super::HINT_SECONDS, false)).then(|| hint.to_owned());
        if covered {
            return first;
        }
        message.or(hint).map(Said::Quiet)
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
        pieces.push(Piece::unnamed(Zone::Pointer, 1, text::status_zoom_word(), zoom, text::status_zoom_hint()));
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
            let order = order.join("  ");
            pieces.push(Piece::unnamed(Run, 2, text::status_places_word(), order, text::status_places_hint()));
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
        if session.view.steps > 0 && self.race.is_none() {
            let watched = clock(session.view.watched);
            pieces.push(Piece::new(Run, 4, text::status_watched_word(), watched, text::watched_hint()));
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
            pieces.push(Piece::unnamed(Run, 4, text::status_time_word(), ms, text::status_time_hint()));
        }
        pieces
    }
}

/// The maze's pieces: size, seed, difficulty, dead ends and loops.
fn maze_pieces(session: &Session, stats: Option<MazeStats>, difficulty: Option<Difficulty>) -> Vec<Piece> {
    use Zone::Maze;
    let maze = session.canvas.maze();
    let mut pieces = vec![Piece::unnamed(
        Maze,
        0,
        text::status_size_word(),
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
    pieces.push(Piece::unnamed(Pointer, 2, text::status_kind_word(), kind, text::status_kind_hint()));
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
        pieces.push(Piece::unnamed(Pointer, 2, text::status_end_word(), role, text::status_end_hint()));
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

/// The maze and run pieces as one sentence-like line: each name, then its value.
fn spoken(pieces: &[Piece]) -> String {
    let said: Vec<String> = pieces
        .iter()
        .filter(|piece| piece.zone != Zone::Pointer)
        .map(|piece| {
            if piece.named {
                format!("{} {}", piece.name, piece.value)
            } else {
                piece.value.clone()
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

/// The pieces there is room for, and how many there was none for. Hovering one says what it means where `tips` are
/// wanted; true when the pointer is on one.
fn pieces_row(ui: &mut egui::Ui, pieces: &[Piece], tips: bool) -> bool {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let measure = |ui: &egui::Ui, text: &str| {
        let galley = ui.painter().layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE);
        galley.size().x
    };
    let widths: Vec<(u8, f32)> = pieces
        .iter()
        .map(|piece| {
            let name = if piece.named { measure(ui, piece.name) + NAME_GAP } else { 0.0 };
            (piece.rank, name + measure(ui, &piece.value))
        })
        .collect();
    // Each piece after the first takes a separator, with a widget gap on each side of it. Between the maze and the run
    // it is a wider one, and between the left and the right group there is only some space.
    let spacing = ui.spacing().item_spacing.x;
    let gap = measure(ui, SEPARATOR) + 2.0 * spacing;
    let has = |zone: Zone| pieces.iter().any(|piece| piece.zone == zone);
    let zones = if has(Zone::Run) {
        measure(ui, ZONE_SEPARATOR) - measure(ui, SEPARATOR)
    } else {
        0.0
    };
    let room = ui.available_width();
    let most = room - zones - if has(Zone::Pointer) { GROUP_GAP - gap } else { 0.0 };
    let mut kept = fit(&widths, gap, most);
    let count = measure(ui, &text::number(&format!("+{}", pieces.len()))) + spacing;
    if kept.contains(&false) {
        kept = fit(&widths, gap, most - count);
    }
    let left_out = kept.iter().filter(|kept| !**kept).count();
    let shown = |zone: Zone| -> Vec<&Piece> {
        let kept = pieces.iter().zip(&kept).filter(|(piece, kept)| **kept && piece.zone == zone);
        kept.map(|(piece, _)| piece).collect()
    };
    let (maze, run, mut pointer) = (shown(Zone::Maze), shown(Zone::Run), shown(Zone::Pointer));
    let mut hovered = false;
    if pointer.is_empty() && run.is_empty() && widths.first().is_some_and(|(_, width)| width + count > room) {
        // Too little room even for the size: it is cut short, and the list has it whole.
        let size = egui::vec2((room - count).max(0.0), ui.available_height());
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| ui.add(egui::Label::new(&pieces[0].value).truncate()));
    } else {
        hovered |= pieces_ui(ui, &maze, tips, false);
        if !maze.is_empty() && !run.is_empty() {
            ui.weak(ZONE_SEPARATOR);
        }
        hovered |= pieces_ui(ui, &run, tips, false);
    }
    if left_out > 0 {
        ui.label(text::number(&format!("+{left_out}")));
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        pointer.reverse();
        hovered |= pieces_ui(ui, &pointer, tips, true);
    });
    hovered
}

/// The pieces of a zone, one after another; true when the pointer is on one.
fn pieces_ui(ui: &mut egui::Ui, pieces: &[&Piece], tips: bool, right_to_left: bool) -> bool {
    let mut hovered = false;
    for (index, piece) in pieces.iter().enumerate() {
        if index > 0 {
            ui.weak(SEPARATOR);
        }
        hovered |= piece_ui(ui, piece, tips, right_to_left);
    }
    hovered
}

/// A piece: its name quiet, its value plain, and its meaning on hover; true when hovered. In a right-to-left row the
/// value is added first, so that it still reads name then value.
fn piece_ui(ui: &mut egui::Ui, piece: &Piece, tips: bool, right_to_left: bool) -> bool {
    let shown = ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = NAME_GAP;
        let name = |ui: &mut egui::Ui| piece.named.then(|| ui.weak(piece.name));
        let (first, second) = if right_to_left {
            let value = ui.label(&piece.value);
            (value, name(ui))
        } else {
            let name = name(ui);
            (ui.label(&piece.value), name)
        };
        let hovered = first.hovered() || second.as_ref().is_some_and(egui::Response::hovered);
        if hovered && tips {
            first.show_tooltip_text(piece.tip);
        }
        hovered
    });
    shown.inner
}

/// The open list: what is said in full, then every piece by zone, its value to be selected and copied.
fn list(ui: &mut egui::Ui, lines: &[egui::RichText], pieces: &[Piece]) {
    ui.set_max_width(LIST_WIDTH.min(ui.ctx().content_rect().width() - 40.0));
    // Lines of text need no room for a finger.
    ui.spacing_mut().item_spacing = LIST_SPACING;
    ui.spacing_mut().interact_size.y = 0.0;
    for line in lines {
        ui.add(egui::Label::new(line.clone()).wrap());
    }
    for zone in [Zone::Maze, Zone::Run, Zone::Pointer] {
        let mut pieces = pieces.iter().filter(|piece| piece.zone == zone).peekable();
        if pieces.peek().is_none() {
            continue;
        }
        ui.add(egui::Separator::default().spacing(4.0));
        let grid = egui::Grid::new(("status list", zone as u8)).num_columns(2).min_col_width(80.0);
        grid.spacing(LIST_SPACING).show(ui, |ui| {
            for piece in pieces {
                ui.weak(piece.name).on_hover_text(piece.tip);
                ui.add(egui::Label::new(&piece.value).selectable(true)).on_hover_text(piece.tip);
                ui.end_row();
            }
        });
    }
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
