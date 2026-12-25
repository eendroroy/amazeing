//! Every piece of text the window shows, looked up in the language chosen. The languages are the files in
//! `assets/language`, built into the program; `English.toml` is the table every other one follows, and a key a
//! language lacks is shown in English.
//!
//! Text is named for what it does, not for its words: the cell tool **Open** and opening a file are apart. Text with
//! values in it is a function that fills them into the whole sentence. Names a file, preset, setting or option keeps
//! (effect names, file extensions, key glyphs) are not here: they are not display text. Theme names and groups
//! are keys too, looked up in their own tables, `[theme_names]` and `[theme_categories]`.

use serde::Deserialize;
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

// `LANGUAGES`, each bundled language file by its name, English first; `FONTS`, each font file beside them.
include!(concat!(env!("OUT_DIR"), "/languages.rs"));

/// The language every other one follows, and the one shown at first.
pub(super) const ENGLISH: &str = "English";

/// One language: its file's name, the name it calls itself and its text by key.
struct Language {
    id: &'static str,
    name: &'static str,
    /// The language's own digits, zero to nine; ASCII digits when it sets none.
    digits: [char; 10],
    text: HashMap<&'static str, &'static str>,
    /// Theme names by their name key.
    theme_names: HashMap<&'static str, &'static str>,
    /// Theme groups by their category key.
    theme_categories: HashMap<&'static str, &'static str>,
}

#[derive(Deserialize)]
struct File {
    language: About,
    #[serde(default)]
    text: HashMap<String, String>,
    #[serde(default)]
    theme_names: HashMap<String, String>,
    #[serde(default)]
    theme_categories: HashMap<String, String>,
}

#[derive(Deserialize)]
struct About {
    name: String,
    #[serde(default)]
    digits: Option<String>,
}

/// The bundled languages, read once and kept for the life of the program.
static TABLES: LazyLock<Vec<Language>> = LazyLock::new(|| {
    let leak = |text: String| -> &'static str { Box::leak(text.into_boxed_str()) };
    LANGUAGES
        .iter()
        .map(|(id, source)| {
            let file: File = toml::from_str(source).unwrap_or_else(|error| panic!("{id}.toml: {error}"));
            let table =
                |map: HashMap<String, String>| map.into_iter().map(|(key, value)| (leak(key), leak(value))).collect();
            let digits = match file.language.digits {
                Some(digits) => digits
                    .chars()
                    .collect::<Vec<_>>()
                    .try_into()
                    .unwrap_or_else(|_| panic!("{id}.toml: digits must be ten characters, zero to nine")),
                None => std::array::from_fn(|digit| char::from(b'0' + digit as u8)),
            };
            Language {
                id,
                name: leak(file.language.name),
                digits,
                text: table(file.text),
                theme_names: table(file.theme_names),
                theme_categories: table(file.theme_categories),
            }
        })
        .collect()
});

/// The language shown, by its place in `TABLES`.
#[cfg(not(test))]
static CURRENT: AtomicUsize = AtomicUsize::new(0);

// Tests run side by side, so each one's thread has a language of its own.
#[cfg(test)]
thread_local! {
    static CURRENT: &'static AtomicUsize = Box::leak(Box::new(AtomicUsize::new(0)));
}

/// The place in `TABLES` of the language shown.
fn current() -> &'static AtomicUsize {
    #[cfg(not(test))]
    return &CURRENT;
    #[cfg(test)]
    CURRENT.with(|current| *current)
}

/// Each language there is, as its file's name and the name it calls itself, English first.
pub(super) fn languages() -> Vec<(&'static str, &'static str)> {
    TABLES.iter().map(|language| (language.id, language.name)).collect()
}

/// The language shown, by its file's name.
pub(super) fn language() -> &'static str {
    TABLES[current().load(Ordering::Relaxed)].id
}

/// Shows the language of this file name; one there is not leaves the language as it is.
pub(super) fn set_language(id: &str) -> bool {
    let Some(index) = TABLES.iter().position(|language| language.id == id) else {
        return false;
    };
    current().store(index, Ordering::Relaxed);
    true
}

/// The fonts that came with the languages, to add after the usual ones so that every script can be drawn.
pub(super) fn add_fonts(fonts: &mut eframe::egui::FontDefinitions) {
    for (name, bytes) in FONTS {
        fonts
            .font_data
            .insert(name.to_owned(), std::sync::Arc::new(eframe::egui::FontData::from_static(bytes)));
        for family in [eframe::egui::FontFamily::Proportional, eframe::egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push(name.to_owned());
        }
    }
}

/// The text of a key in the language shown, else in English.
fn lookup(key: &'static str) -> &'static str {
    let tables = &*TABLES;
    let shown = &tables[current().load(Ordering::Relaxed)];
    shown.text.get(key).or_else(|| tables[0].text.get(key)).copied().unwrap_or(key)
}

/// A key looked up in one table of the language shown, else of English, else the key itself.
fn lookup_in(table: fn(&Language) -> &HashMap<&'static str, &'static str>, key: &str) -> &str {
    let tables = &*TABLES;
    let shown = &tables[current().load(Ordering::Relaxed)];
    table(shown)
        .get(key)
        .or_else(|| table(&tables[0]).get(key))
        .copied()
        .unwrap_or(key)
}

/// A theme's name, by its name key. A custom file's name is in no table, so it shows as written.
pub(super) fn theme_name(key: &str) -> &str {
    lookup_in(|language| &language.theme_names, key)
}

/// A theme group's heading.
pub(super) fn theme_category(category: crate::cli::Category) -> &'static str {
    lookup_in(|language| &language.theme_categories, category.key())
}

/// `text` with its ASCII digits written in the shown language's own.
pub(super) fn number(text: &str) -> String {
    with_digits(text, &TABLES[current().load(Ordering::Relaxed)].digits)
}

/// `text` with the shown language's digits read back as ASCII ones.
fn ascii_number(text: &str) -> String {
    let digits = &TABLES[current().load(Ordering::Relaxed)].digits;
    text.chars()
        .map(|c| {
            digits
                .iter()
                .position(|&digit| digit == c)
                .map_or(c, |digit| char::from(b'0' + digit as u8))
        })
        .collect()
}

/// A slider or number field that shows and reads its value in the language's own digits.
pub(super) trait Digits {
    fn digits(self) -> Self;
}

fn format_number(value: f64, decimals: std::ops::RangeInclusive<usize>) -> String {
    number(&eframe::egui::emath::format_with_decimals_in_range(value, decimals))
}

fn parse_number(text: &str) -> Option<f64> {
    ascii_number(text).trim().parse().ok()
}

impl Digits for eframe::egui::Slider<'_> {
    fn digits(self) -> Self {
        self.custom_formatter(format_number).custom_parser(parse_number)
    }
}

impl Digits for eframe::egui::DragValue<'_> {
    fn digits(self) -> Self {
        self.custom_formatter(format_number).custom_parser(parse_number)
    }
}

fn with_digits(text: &str, digits: &[char; 10]) -> String {
    text.chars()
        .map(|c| c.to_digit(10).map_or(c, |digit| digits[digit as usize]))
        .collect()
}

/// Whether a filled-in value reads as a number (a count, a measure, a time), not a name or path with digits in it.
fn is_number(value: &str) -> bool {
    value.chars().any(|c| c.is_ascii_digit())
        && value
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | ':' | '/' | '%' | ' '))
}

/// The text of a key with each `{name}` in it filled in; numbers take the language's own digits.
fn fill_in(key: &'static str, values: &[(&str, &dyn Display)]) -> String {
    let mut out = String::new();
    let mut rest = lookup(key);
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('}').map(|close| open + close) else {
            break;
        };
        let name = &rest[open + 1..close];
        match values.iter().find(|(wanted, _)| *wanted == name) {
            Some((_, value)) => {
                let value = value.to_string();
                if is_number(&value) {
                    out.push_str(&number(&value));
                } else {
                    out.push_str(&value);
                }
            }
            None => out.push_str(&rest[open..=close]),
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    out
}

/// Text with no values in it, each a function of the same name as its key.
macro_rules! fixed {
    ($($(#[$meta:meta])* $name:ident,)*) => {$(
        $(#[$meta])*
        pub(super) fn $name() -> &'static str {
            lookup(stringify!($name))
        }
    )*};
}

// ── Race ─────────────────────────────────────────────────────────────────────────────────────────

/// A race asked of too few or too many solvers.
pub(super) fn race_lanes(least: usize, most: usize) -> String {
    fill_in("race_lanes", &[("least", &least), ("most", &most)])
}
fixed! {
    race_needs_ends,
}

// ── Unsaved changes ──────────────────────────────────────────────────────────────────────────────

fixed! {
    discard_ask,
    discard,
    cancel,
}

// ── Pickers ──────────────────────────────────────────────────────────────────────────────────────

fixed! {
    shape,
    method,
}

// ── Canvas, read aloud ───────────────────────────────────────────────────────────────────────────

/// The canvas of a maze on one floor.
pub(super) fn canvas_one_floor(shape: &dyn std::fmt::Display, rows: usize, cols: usize) -> String {
    fill_in("canvas_one_floor", &[("shape", &shape), ("rows", &rows), ("cols", &cols)])
}
/// The canvas of a maze on several floors.
pub(super) fn canvas_floors(shape: &dyn std::fmt::Display, floors: usize, rows: usize, cols: usize) -> String {
    fill_in("canvas_floors", &[("shape", &shape), ("floors", &floors), ("rows", &rows), ("cols", &cols)])
}
/// The floor shown, counted from one.
pub(super) fn canvas_floor_shown(floor: usize) -> String {
    fill_in("canvas_floor_shown", &[("floor", &floor)])
}
fixed! {
    canvas_start,
    canvas_goal,
}
/// Where an end is on a maze of one floor.
pub(super) fn canvas_end(name: &str, row: usize, col: usize) -> String {
    fill_in("canvas_end", &[("name", &name), ("row", &row), ("col", &col)])
}
/// Where an end is on a maze of several floors; the floor counted from one.
pub(super) fn canvas_end_on_floor(name: &str, floor: usize, row: usize, col: usize) -> String {
    fill_in("canvas_end_on_floor", &[("name", &name), ("floor", &floor), ("row", &row), ("col", &col)])
}

// ── Effects modes ────────────────────────────────────────────────────────────────────────────────

fixed! {
    effects_none,
    effects_calm,
    effects_all,
    effects_custom,
    effects_none_about,
    effects_calm_about,
    effects_all_about,
    effects_custom_about,
}

// ── Race view ────────────────────────────────────────────────────────────────────────────────────

/// The title over a race's overlay of two solvers.
pub(super) fn race_overlay(first: &str, second: &str) -> String {
    fill_in("race_overlay", &[("first", &first), ("second", &second)])
}

// ── Run controls ─────────────────────────────────────────────────────────────────────────────────

fixed! {
    resume,
    pause,
    reset,
    back,
    step,
    watched_hint,
    key_pause,
    key_back,
    key_step,
    key_reset,
}

// ── Session messages ─────────────────────────────────────────────────────────────────────────────

/// Parts of a mask left out because they did not join the rest.
pub(super) fn mask_parts_dropped(count: usize) -> String {
    fill_in("mask_parts_dropped", &[("count", &count)])
}
fixed! {
    /// A picture with more pixels than it may have.
    picture_too_large,
    /// A picture with no pixels at so small a zoom.
    picture_empty,
    /// A GIF of a maze whose recipe no longer makes it.
    gif_not_remade,
    /// A GIF of a generation that stopped without a maze.
    gif_stopped,
}
/// A GIF frame wider or taller than a GIF holds.
pub(super) fn gif_too_wide(length: u32) -> String {
    fill_in("gif_too_wide", &[("length", &length)])
}
fixed! {
    /// A mask picture with no pixels.
    mask_empty,
    /// A mask whose dark parts cover no cell.
    mask_no_cells,
    /// An outline of text with no text.
    outline_no_text,
    /// An outline of text the font has no letters for.
    outline_no_letters,
    /// A game whose start or goal is closed.
    play_ends_not_open,
    /// A game whose goal is its start.
    play_same_ends,
    /// A game whose goal cannot be reached.
    play_unreachable,
}
/// An outline of more letters than it takes.
pub(super) fn outline_too_long(most: usize) -> String {
    fill_in("outline_too_long", &[("most", &most)])
}
/// The outline's font would not load.
pub(super) fn outline_font(error: &dyn Display) -> String {
    fill_in("outline_font", &[("error", &error)])
}
fixed! {
    no_path,
    start_dropped,
    goal_moved,
    goal_dropped,
    generation_failed,
    solving_failed,
}
/// A route found, by its cells.
pub(super) fn path_of(cells: usize) -> String {
    fill_in("path_of", &[("cells", &cells)])
}
/// A file that could not be saved.
pub(super) fn could_not_save(path: &std::path::Path, error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_save", &[("path", &path.display()), ("error", &error)])
}
/// A picture that could not be saved.
pub(super) fn could_not_save_image(error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_save_image", &[("error", &error)])
}
/// A folder that could not be listed.
/// The settings could not be put into words.
pub(super) fn could_not_encode_settings(error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_encode_settings", &[("error", &error)])
}
pub(super) fn could_not_list(folder: &std::path::Path, error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_list", &[("folder", &folder.display()), ("error", &error)])
}

// ── Status row ───────────────────────────────────────────────────────────────────────────────────

/// The maze's shape and size.
pub(super) fn status_size(shape: &str, rows: usize, cols: usize) -> String {
    fill_in("status_size", &[("shape", &shape), ("rows", &rows), ("cols", &cols)])
}
fixed! {
    status_size_hint,
    status_size_word,
    status_seed,
    status_seed_hint,
    status_difficulty,
    status_difficulty_hint,
    status_dead_ends,
    status_dead_ends_hint,
    status_loops,
    status_loops_hint,
}
/// A solver's place in a race.
pub(super) fn status_place(place: usize, solver: &str) -> String {
    fill_in("status_place", &[("place", &place), ("solver", &solver)])
}
fixed! {
    status_places_hint,
    status_places_word,
    status_step,
    status_step_hint,
    status_watched_word,
    status_landmark,
    status_landmark_hint,
    status_no_route,
    status_route,
    status_route_hint,
    status_visited,
    status_visited_hint,
    status_cost,
    status_cost_hint,
}
/// How long one solve takes, in milliseconds.
pub(super) fn status_ms(ms: f64) -> String {
    fill_in("status_ms", &[("ms", &format!("{ms:.2}"))])
}
fixed! {
    status_time_hint,
    status_time_word,
    status_cell,
    status_cell_hint,
}
/// Mud under the pointer, with what entering it costs.
pub(super) fn status_mud(cost: u32) -> String {
    fill_in("status_mud", &[("cost", &cost)])
}
/// Water under the pointer, with what entering it costs.
pub(super) fn status_water(cost: u32) -> String {
    fill_in("status_water", &[("cost", &cost)])
}
fixed! {
    status_open,
    status_wall,
    status_outside,
    status_kind_hint,
    status_kind_word,
    status_start_word,
}
/// A start after the first, counted from one.
pub(super) fn status_start(number: usize) -> String {
    fill_in("status_start", &[("number", &number)])
}
fixed! {
    status_goal,
    status_end_hint,
    status_end_word,
    status_along_hint,
    status_zoom_hint,
    status_zoom_word,
    status_all,
}

// ── Files and exports ────────────────────────────────────────────────────────────────────────────

fixed! {
    filter_maze,
    filter_micromouse,
    save_micromouse,
    save_micromouse_hint,
    /// A maze a micromouse map cannot hold.
    not_micromouse,
    filter_preset,
}
/// A file written.
pub(super) fn exported(path: &std::path::Path) -> String {
    fill_in("exported", &[("path", &path.display())])
}
/// A maze saved.
pub(super) fn saved(path: &std::path::Path) -> String {
    fill_in("saved", &[("path", &path.display())])
}
/// A built-in sample that would not read.
pub(super) fn invalid_sample(name: &str, error: &str) -> String {
    fill_in("invalid_sample", &[("name", &name), ("error", &error)])
}
/// A file in the way; the second press writes over it.
pub(super) fn exists_press_again(path: &std::path::Path) -> String {
    fill_in("exists_press_again", &[("path", &path.display())])
}
/// A file that could not be written.
pub(super) fn could_not_write(path: &std::path::Path, error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_write", &[("path", &path.display()), ("error", &error)])
}
fixed! {
    writing_gif,
    writing_pdf,
    wrapped_no_outline,
    floors_no_outline,
    no_preset_folder,
}

// ── Printable sheet ──────────────────────────────────────────────────────────────────────────────

fixed! {
    print_count,
    print_count_hint,
    /// One maze: the one shown.
    print_shown,
    /// More: new ones.
    print_set,
    print_paper,
    paper_a4,
    paper_letter,
    print_per_page,
    print_per_page_hint,
    print_solutions,
    print_solutions_hint,
    print_save,
    print_needs_maze,
    print_no_route,
}
/// How many pages the sheets take.
pub(super) fn print_pages(count: usize) -> String {
    fill_in("print_pages", &[("count", &count)])
}
/// Mazes of a set for which no seed gave the difficulty asked for.
pub(super) fn print_missed(count: usize) -> String {
    fill_in("print_missed", &[("count", &count)])
}

// ── Window ───────────────────────────────────────────────────────────────────────────────────────

fixed! {
    speed_hint,
    #[cfg(target_arch = "wasm32")]
    save_before_drop,
}
/// A maze file that would not read.
pub(super) fn invalid_maze_file(path: &std::path::Path, error: &dyn std::fmt::Display) -> String {
    fill_in("invalid_maze_file", &[("path", &path.display()), ("error", &error)])
}
fixed! {
    /// A maze file with no lines.
    maze_file_empty,
    /// A maze file with a shape and no rows.
    maze_no_rows,
}
/// A maze file whose first line names no shape.
pub(super) fn maze_unknown_shape(shape: &str) -> String {
    fill_in("maze_unknown_shape", &[("shape", &shape)])
}
/// A word on a maze file's first line that is not `name=value`.
pub(super) fn maze_bad_setting(word: &str) -> String {
    fill_in("maze_bad_setting", &[("word", &word)])
}
/// A cell a maze file cannot hold.
pub(super) fn maze_bad_cell(line: usize, token: &str) -> String {
    fill_in("maze_bad_cell", &[("line", &line), ("token", &token)])
}
/// A row of a maze file unlike the first in length.
pub(super) fn maze_row_length(line: usize, expected: usize, found: usize) -> String {
    fill_in("maze_row_length", &[("line", &line), ("expected", &expected), ("found", &found)])
}
/// A line of a micromouse map of another length than the first line's.
pub(super) fn map_width(line: usize, expected: usize, found: usize) -> String {
    fill_in("map_width", &[("line", &line), ("expected", &expected), ("found", &found)])
}
/// A micromouse map without its bottom wall.
pub(super) fn map_cut(line: usize) -> String {
    fill_in("map_cut", &[("line", &line)])
}
/// A micromouse map with a gap in its outer wall.
pub(super) fn map_gap(line: usize) -> String {
    fill_in("map_gap", &[("line", &line)])
}
fixed! {
    no_maze_yet,
}

// ── Presets ──────────────────────────────────────────────────────────────────────────────────────

fixed! {
    preset_name_rule,
}
/// A stored value the app does not know.
pub(super) fn unknown_value(value: &str) -> String {
    fill_in("unknown_value", &[("value", &value)])
}
fixed! {
    mask_not_hex,
}
/// A mask picture that could not be read.
pub(super) fn could_not_read_mask(mask: &str, error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_read_mask", &[("mask", &mask), ("error", &error)])
}
/// A preset that could not be written as TOML.
pub(super) fn could_not_encode_preset(error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_encode_preset", &[("error", &error)])
}
/// A preset that would not read.
pub(super) fn invalid_preset(path: &std::path::Path, error: &str) -> String {
    fill_in("invalid_preset", &[("path", &path.display()), ("error", &error)])
}
/// A file that could not be read.
pub(super) fn could_not_read(path: &std::path::Path, error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_read", &[("path", &path.display()), ("error", &error)])
}
/// An outline a preset names that the app does not know.
pub(super) fn unknown_outline(stored: &str) -> String {
    fill_in("unknown_outline", &[("stored", &stored)])
}
/// An effect a preset names that the app does not know.
pub(super) fn unknown_effect(name: &str) -> String {
    fill_in("unknown_effect", &[("name", &name)])
}

// ── Play ─────────────────────────────────────────────────────────────────────────────────────────

fixed! {
    play_needs_maze,
    play_needs_still,
    play_needs_ends,
    play_reached,
    play_how,
    play_time,
    play_moves,
    play_shortest,
    play_hints,
    play_score,
    play_best_label,
}
/// The best result kept for a maze.
pub(super) fn play_best(percent: f32, time: &str) -> String {
    fill_in("play_best", &[("percent", &format!("{percent:.0}")), ("time", &time)])
}
fixed! {
    play_new_best,
    play_best_needs_code,
    play_fog,
    play_fog_hint,
    play_changing,
    play_changing_hint,
    play_changing_rate,
    play_changing_no_best,
    /// Mazes that cannot keep changing.
    play_changing_needs_rooms,
    play_changing_needs_no_loops,
    play_changing_needs_one_piece,
    play_left,
}
/// The keys while playing.
pub(super) fn play_keys(hint_cost: usize) -> String {
    fill_in("play_keys", &[("hint_cost", &hint_cost)])
}
fixed! {
    play_hint,
    play_hint_hint,
    play_again,
    play_again_hint,
    play_stop,
    play_stop_hint,
    play,
    play_about,
    play_needs_a_maze,
}

// ── Recording ────────────────────────────────────────────────────────────────────────────────────

fixed! {
    video_canvas_size,
    quality_low,
    quality_standard,
    quality_high,
    frame_area,
    area_canvas,
    area_maze,
    record,
    encoder_stopped,
}
fixed! {
    /// A video finished before any picture came.
    nothing_recorded,
}
/// A video size the encoder cannot take.
pub(super) fn video_bad_size(width: usize, height: usize) -> String {
    fill_in("video_bad_size", &[("width", &width), ("height", &height)])
}
/// A video encoder that would not start.
pub(super) fn could_not_start_encoder(error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_start_encoder", &[("error", &error)])
}
/// A video encoder that failed on a frame.
pub(super) fn encoder_failed(error: &dyn std::fmt::Display) -> String {
    fill_in("encoder_failed", &[("error", &error)])
}
/// A video that could not be saved.
pub(super) fn could_not_save_video(error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_save_video", &[("error", &error)])
}
fixed! {
    #[cfg(target_arch = "wasm32")]
    browser_cannot_record,
    /// The browser would not keep the settings.
    #[cfg(target_arch = "wasm32")]
    browser_would_not_keep,
}
/// A browser recording that would not start.
#[cfg(target_arch = "wasm32")]
pub(super) fn could_not_start_recording(error: &dyn std::fmt::Display) -> String {
    fill_in("could_not_start_recording", &[("error", &error)])
}
/// The browser refused a download.
#[cfg(target_arch = "wasm32")]
pub(super) fn browser_refused_download(error: &dyn std::fmt::Display) -> String {
    fill_in("browser_refused_download", &[("error", &error)])
}

// ── Recording, in the window ─────────────────────────────────────────────────────────────────────

fixed! {
    recording_aborted,
}
/// Frames the encoder could not keep up with.
pub(super) fn frames_repeated(dropped: u64) -> String {
    fill_in("frames_repeated", &[("dropped", &dropped)])
}
fixed! {
    filter_video,
}
/// A video saved, with any note on it.
pub(super) fn video_saved(path: &std::path::Path, note: &str) -> String {
    fill_in("video_saved", &[("path", &path.display()), ("note", &note)])
}
fixed! {
    video_not_saved,
}
/// A video downloaded by the browser, with any note on it.
#[cfg(target_arch = "wasm32")]
pub(super) fn video_downloaded(file: &dyn std::fmt::Display, note: &str) -> String {
    fill_in("video_downloaded", &[("file", &file), ("note", &note)])
}
fixed! {
    recorder_on,
    recorder_on_alone,
    recorder_off,
    recorder_needs_maze,
    recorder_busy,
    video_settings,
    recording_stop,
    recording_stop_hint,
    recording_abort,
    recording_abort_hint,
}
/// Seconds left before recording starts.
pub(super) fn starting_in(seconds: u32) -> String {
    fill_in("starting_in", &[("seconds", &seconds)])
}
/// The time recorded so far.
pub(super) fn recording_for(time: &str) -> String {
    fill_in("recording_for", &[("time", &time)])
}
fixed! {
    finishing_video,
    abort_ask,
    keep_recording,
    video,
    video_size_label,
    video_quality,
    video_frame,
    video_frame_rate,
    video_area,
    video_margin,
    video_lead_in,
    video_end_pause,
}
/// What is recorded into what, and at what bit rate.
pub(super) fn video_size(area_x: f32, area_y: f32, width: impl Display, height: impl Display, rate: f32) -> String {
    fill_in(
        "video_size",
        &[
            ("area_x", &format!("{area_x:.0}")),
            ("area_y", &format!("{area_y:.0}")),
            ("width", &width),
            ("height", &height),
            ("rate", &rate),
        ],
    )
}
fixed! {
    video_soft,
    video_4k_60,
    video_race_area,
}
/// Effects that outlast the end pause.
pub(super) fn video_fade(seconds: f64) -> String {
    fill_in("video_fade", &[("seconds", &format!("{seconds:.0}"))])
}
fixed! {
    video_settings_wait,
}

// ── View panel ───────────────────────────────────────────────────────────────────────────────────

fixed! {
    effects,
    effects_hint,
    floors,
    walls,
    heatmap,
    theme,
    colours_button,
    colours_hint,
    all_floors,
}
/// One floor, counted from one.
pub(super) fn floor(number: usize) -> String {
    fill_in("floor", &[("number", &number)])
}
fixed! {
    floor_hint,
    perimeter,
    thin_walls,
    thin_walls_hint,
    walls_only,
    walls_only_hint,
    seam_marks,
    seam_marks_hint,
    seam_marks_needs_wrap,
    thickness,
    thickness_hint,
    thickness_needs_thin,
    heat_off,
    heat_order,
    heat_distance,
    app_icon,
    app_icon_hint,
    app_icon_follows,
    app_icon_fixed,
    strength,
    strength_hint,
    effects_off_by_none,
    effects_off_by_calm,
    effects_off_by_race,
    torch,
    torch_about,
    torch_snake_about,
    torch_mouse_about,
    ripple,
    ripple_about,
    ripple_solve_about,
    ripple_snake_about,
    ripple_mouse_about,
    trail,
    trail_about,
    trail_snake_about,
    trail_mouse_about,
    cell_transitions,
    cell_transitions_about,
    cell_transitions_build_about,
    pop,
    pop_about,
    reveal,
    reveal_about,
    reveal_mouse_about,
    flow,
    flow_about,
    flow_build_about,
    frontier,
    frontier_about,
    backtrack,
    backtrack_about,
    beacon,
    beacon_about,
    all_effects,
    all_effects_hint,
}

// ── Colours window ───────────────────────────────────────────────────────────────────────────────

fixed! {
    colour_background,
    colour_background_about,
    colour_open,
    colour_open_about,
    colour_wall,
    colour_wall_about,
    colour_perimeter,
    colour_perimeter_about,
    colour_start,
    colour_start_about,
    colour_goal,
    colour_goal_about,
    colour_newest,
    colour_newest_about,
    colour_visiting,
    colour_visiting_about,
    colour_traversed,
    colour_traversed_about,
    colour_route,
    colour_route_about,
    colour_heat_low,
    colour_heat_low_about,
    colour_heat_high,
    colour_heat_high_about,
    colour_mud,
    colour_mud_about,
    colour_water,
    colour_water_about,
    colour_snake_head,
    colour_snake_head_about,
    colour_snake_body,
    colour_snake_body_about,
    colour_snake_tail,
    colour_snake_tail_about,
    colour_food,
    colour_food_about,
    colour_mouse_coat,
    colour_mouse_coat_about,
    colour_mouse_accent,
    colour_mouse_accent_about,
    colour_mouse_tail,
    colour_mouse_tail_about,
}

// ── Maze codes ───────────────────────────────────────────────────────────────────────────────────

fixed! {
    code_show_hint,
    code_type_hint,
    maze_code,
    code_none,
    code_wait,
    code_update,
    code_update_hint,
    copy,
    copy_link,
    copy_link_hint,
    copy_link_needs_code,
    copy_link_too_long,
    close,
    code_empty,
}
/// A word in a code's shape place that names no shape.
pub(super) fn code_not_shape(word: &str) -> String {
    fill_in("code_not_shape", &[("word", &word)])
}
fixed! {
    code_needs_size,
}
/// A word in a code's size place that is no size.
pub(super) fn code_not_size(word: &str, most: usize) -> String {
    fill_in("code_not_size", &[("word", &word), ("most", &most)])
}
fixed! {
    code_needs_method,
}
/// A word in a code's method place that names no generator.
pub(super) fn code_not_method(word: &str) -> String {
    fill_in("code_not_method", &[("word", &word)])
}
/// A word after the method that is no setting.
pub(super) fn code_not_setting_form(word: &str) -> String {
    fill_in("code_not_setting_form", &[("word", &word)])
}
/// A wrap a code asks for that is not one.
pub(super) fn code_bad_wrap(value: &str) -> String {
    fill_in("code_bad_wrap", &[("value", &value)])
}
/// A floor count out of range.
pub(super) fn code_bad_floors(value: &str, most: usize) -> String {
    fill_in("code_bad_floors", &[("value", &value), ("most", &most)])
}
/// An outline a code names that is not one.
pub(super) fn code_bad_outline(value: &str) -> String {
    fill_in("code_bad_outline", &[("value", &value)])
}
fixed! {
    code_outline_flat,
}
/// An outline the grid cannot take.
pub(super) fn code_cannot_cut(refusal: &dyn Display) -> String {
    fill_in("code_cannot_cut", &[("refusal", &refusal)])
}
/// A wrap the grid cannot take.
pub(super) fn code_cannot_wrap(refusal: &dyn Display) -> String {
    fill_in("code_cannot_wrap", &[("refusal", &refusal)])
}
/// Floors the grid cannot take.
pub(super) fn code_cannot_stack(refusal: &dyn Display) -> String {
    fill_in("code_cannot_stack", &[("refusal", &refusal)])
}
/// A setting's value that is not one it takes.
pub(super) fn code_bad_value(value: &str, key: &str) -> String {
    fill_in("code_bad_value", &[("value", &value), ("key", &key)])
}
fixed! {
    code_weave_flat,
}
/// A setting no code has.
pub(super) fn code_unknown_setting(key: &str) -> String {
    fill_in("code_unknown_setting", &[("key", &key)])
}

// ── Build and Solve forms ────────────────────────────────────────────────────────────────────────

/// A preset's mask picture that would not read.
pub(super) fn could_not_read_preset_mask(error: &dyn Display) -> String {
    fill_in("could_not_read_preset_mask", &[("error", &error)])
}
/// Why the maze cannot be symmetric.
pub(super) fn symmetry_refused(refusal: &dyn Display) -> String {
    fill_in("symmetry_refused", &[("refusal", &refusal)])
}
/// A method that cannot work on half of the grid.
pub(super) fn symmetry_half_refused(reason: &str) -> String {
    fill_in("symmetry_half_refused", &[("reason", &reason)])
}
fixed! {
    symmetry,
    symmetry_hint,
    symmetry_none,
    symmetry_mirrored,
    symmetry_half_turn,
    symmetry_not_plain,
    symmetry_no_mirror,
    symmetry_no_centre,
    symmetry_too_small,
    symmetry_even_sides,
    symmetry_end_on_line,
    layout_seed,
    size,
    size_hint,
    fill,
    fill_canvas,
    fill_full,
    fill_hint,
    fill_keeps_outline,
    fill_needs_build,
    fill_opened,
    fill_tip,
    fill_tip_touch,
    floors_hint,
    floors_shapes,
    floors_label,
    stairs_hint,
    stairs,
    wrap_none,
    wrap_cylinder,
    wrap_torus,
    wrap_hint,
    wrap_shapes,
    wrap,
    seed,
    keep_seed,
    difficulty_any,
}
/// What picking a difficulty does.
pub(super) fn difficulty_hint(tries: usize) -> String {
    fill_in("difficulty_hint", &[("tries", &tries)])
}
fixed! {
    difficulty_keeps_seed,
    difficulty,
    alternate_routes,
    alternate_routes_hint,
    jumble,
    weighting,
    extra_loops,
    extra_loops_hint,
    braid,
    braid_hint,
    sparse,
    sparse_hint,
    weave,
    weave_hint,
    weave_shapes,
    outline_picture,
    outline_heart,
    outline_star,
    outline_circle,
    outline_text,
    outline_hint,
    outline,
    outline_letters_hint,
    terrain,
    terrain_hint,
    preset_mask,
    remove,
    choose,
    choose_mask_hint,
    filter_png,
}
/// The outline picture picked.
pub(super) fn outline_named(name: &str) -> String {
    fill_in("outline_named", &[("name", &name)])
}
fixed! {
    weight,
    weight_unguided,
    solver,
    paths,
    show_every_path,
    path_limit,
    show_landmarks,
    show_landmarks_hint,
    heuristic,
}
/// Heading over heuristics that may overestimate here.
pub(super) fn may_overestimate_on(ground: &str) -> String {
    fill_in("may_overestimate_on", &[("ground", &ground)])
}
/// A note under a heuristic that may overestimate here.
pub(super) fn heuristic_overestimates(name: &str, ground: &str) -> String {
    fill_in("heuristic_overestimates", &[("name", &name), ("ground", &ground)])
}
/// A grid wrapped left to right.
pub(super) fn ground_cylinder(shape: &dyn Display) -> String {
    fill_in("ground_cylinder", &[("shape", &shape)])
}
/// A grid wrapped both ways.
pub(super) fn ground_torus(shape: &dyn Display) -> String {
    fill_in("ground_torus", &[("shape", &shape)])
}
/// A grid with tunnels or stairs.
pub(super) fn ground_shortcuts(joined: &str) -> String {
    fill_in("ground_shortcuts", &[("joined", &joined)])
}

// ── Side panel ───────────────────────────────────────────────────────────────────────────────────

fixed! {
    watched_result_hint,
    done,
    settings,
    locked_recording,
    settings_hint,
    focus,
    focus_hint,
    focus_leave,
    focus_leave_hint,
    sheet_shorter,
    sheet_taller,
    tab_build,
    tab_solve,
    tab_view,
    tab_snake,
    tab_mouse,
    run_in_progress,
}

// ── Snake ────────────────────────────────────────────────────────────────────────────────────────

fixed! {
    snake_how,
    snake_length,
    snake_length_hint,
    snake_next_path,
    snake_all_paths,
    snake_all_paths_hint,
    snake_food,
    snake_eaten,
    snake_steps,
    snake_long,
    snake_clear,
    snake_clear_hint,
    snake_start,
    snake_start_hint,
    snake_stop,
    snake_stop_hint,
    hint_snake,
    hint_snake_narrow,
    snake_random,
    snake_random_hint,
    snake_auto,
    snake_auto_hint,
    snake_every,
    snake_every_hint,
    snake_keep,
    snake_keep_hint,
}
/// The name of a tab's settings, where several pages of settings are side by side.
pub(super) fn tab_settings(tab: &str) -> String {
    fill_in("tab_settings", &[("tab", &tab)])
}
/// Where a small window has **Fill the canvas**.
pub(super) fn fill_tip_menu(menu: &str) -> String {
    fill_in("fill_tip_menu", &[("menu", &menu)])
}
/// Food refused past the most the maze holds.
pub(super) fn snake_full(most: usize) -> String {
    fill_in("snake_full", &[("most", &most)])
}
/// Food no route reaches.
pub(super) fn snake_stranded(count: usize) -> String {
    fill_in("snake_stranded", &[("count", &count)])
}

// ── Mouse ────────────────────────────────────────────────────────────────────────────────────────

fixed! {
    mouse_how,
    mouse_needs_rooms,
    mouse_new_maze,
    mouse_new_maze_hint,
    mouse_open_map,
    mouse_ready,
    mouse_stopped,
    mouse_exploring,
    mouse_returning,
    mouse_fast,
    mouse_done,
    mouse_no_way,
    mouse_circling,
    mouse_explore,
    mouse_auto,
    mouse_auto_hint,
    mouse_turns,
    mouse_only_known,
    mouse_only_known_hint,
    mouse_best,
    mouse_best_hint,
    mouse_as_maze,
    mouse_as_text,
    walls_as_text,
    mouse_start_hint,
    mouse_stop_hint,
    hint_mouse,
    rule_all_reached,
    rule_start_walled,
    rule_one_way_in,
    rule_hollow_goal,
    rule_wall_at_corners,
    rule_not_by_wall,
    mouse_maps,
    mouse_folder_hint,
    mouse_filter,
    mouse_no_maps,
}
pub(super) fn mouse_rooms(rows: usize, cols: usize) -> String {
    fill_in("mouse_rooms", &[("rows", &rows), ("cols", &cols)])
}
/// How many rooms the mouse has been in.
pub(super) fn mouse_seen(seen: usize, all: usize) -> String {
    fill_in("mouse_seen", &[("seen", &seen), ("all", &all)])
}
/// The mouse gave up after this many moves.
pub(super) fn mouse_tired(moves: usize) -> String {
    fill_in("mouse_tired", &[("moves", &moves)])
}
/// How many of the contest's rules the maze keeps.
pub(super) fn mouse_rules(kept: usize, all: usize) -> String {
    fill_in("mouse_rules", &[("kept", &kept), ("all", &all)])
}
/// A generator that cannot work here, and why.
pub(super) fn generator_refused(generator: &dyn Display, reason: &dyn Display) -> String {
    fill_in("generator_refused", &[("generator", &generator), ("reason", &reason)])
}
/// A generator that needs a goal before there is a grid to pick one on.
pub(super) fn generator_needs_goal_grid(generator: &dyn Display) -> String {
    fill_in("generator_needs_goal_grid", &[("generator", &generator)])
}
/// A generator that needs a goal picked.
pub(super) fn generator_needs_goal(generator: &dyn Display) -> String {
    fill_in("generator_needs_goal", &[("generator", &generator)])
}
fixed! {
    goal_apart,
    ends_both_auto,
    ends_start_auto,
    ends_goal_auto,
}
/// No seed gave the difficulty asked for; the maze made is the nearest.
pub(super) fn difficulty_missed(level: &str, tries: usize, got: &str, score: impl Display) -> String {
    fill_in("difficulty_missed", &[("level", &level), ("tries", &tries), ("got", &got), ("score", &score)])
}
fixed! {
    maze,
    group_method,
    routes_and_loops,
    ground,
    generate,
    watch,
    watch_build_hint,
    stop_comparing_hint,
    compare_another,
    solve_needs_maze,
    solve_needs_ends,
    solve_how,
    summary_path,
    summary_visited,
    summary_ms,
    more_statistics,
    overlay_after_race,
    overlay,
    overlay_off,
}
/// What the overlay does.
pub(super) fn overlay_hint(first: &dyn Display) -> String {
    fill_in("overlay_hint", &[("first", &first)])
}
/// Cells only one solver of an overlay reached.
pub(super) fn only(solver: &dyn Display) -> String {
    fill_in("only", &[("solver", &solver)])
}
fixed! {
    both,
    statistics_need_ends,
    stat_place,
    stat_path,
    stat_shortest,
    stat_longer,
    stat_visited,
    stat_share_visited,
    stat_path_per_visited,
    stat_turns,
    stat_branches_passed,
    stat_cost,
    stat_cheapest,
    stat_time,
    stat_heuristic_time,
    about_maze,
    about_open,
    about_dead_ends,
    about_junctions,
    about_loops,
    about_corridor,
    about_route_share,
    about_turns,
    about_branches,
    solve,
    solve_hint,
    needs_ends,
    watch_solve_hint,
    no_route,
    defaults,
    defaults_hint,
    locked,
}

// ── Menus, tools and windows ─────────────────────────────────────────────────────────────────────

fixed! {
    tool_start,
    tool_goal,
    tool_open,
    tool_wall,
    tool_mud,
    tool_water,
    tool_erase,
    keys_ends,
    keys_tools,
    keys_shift_click,
    keys_drag,
    keys_space,
    keys_step,
    keys_reset,
    keys_fill,
    keys_fit,
    keys_panel,
    keys_focus,
    keys_view,
    keys_text,
    keys_save,
    keys_undo,
    menu_file,
    menu_edit,
    shortcuts,
    fit,
    no_maze,
    fit_hint,
    menu_view,
    view_hint,
    menu,
    more,
    view_settings,
    fit_or_fill,
    fit_screen_hint,
    untitled,
    unsaved_mark,
    open_file,
    library_menu,
    save,
    save_as_menu,
    export,
    export_svg,
    export_png,
    export_gif_race,
    export_gif_solve,
    export_gif_generation,
    export_sheet,
    record_watched,
    presets_menu,
    undo,
    redo,
    maze_code_menu,
    clear_ends,
    other_tools,
    hint_empty_narrow,
    hint_empty,
    hint_comparing,
    hint_comparing_narrow,
    hint_racing,
    hint_racing_narrow,
    hint_pick_start_narrow,
    hint_start_narrow,
    hint_goal_narrow,
    hint_open_narrow,
    hint_wall_narrow,
    hint_mud_narrow,
    hint_water_narrow,
    hint_erase_narrow,
    hint_pick_start,
    hint_start,
    hint_goal,
    hint_open,
    hint_wall,
    hint_mud,
    hint_water,
    hint_erase,
    window_library,
    window_save,
    window_print,
    window_presets,
    window_statistics,
    window_colours,
    folder,
    no_maze_files,
    preset_name,
    save_preset,
    preset_about,
    export_preset,
    import_preset,
    samples,
    generation_needs_recipe,
}
/// A drawing tool with its key.
pub(super) fn tool_hint(name: &str, key: &dyn std::fmt::Debug) -> String {
    fill_in("tool_hint", &[("name", &name), ("key", &format!("{key:?}"))])
}

// ── Languages ────────────────────────────────────────────────────────────────────────────────────

fixed! {
    /// The menu of languages, each shown by the name it calls itself.
    language_menu,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The `{name}`s in a piece of text.
    fn holes(text: &str) -> BTreeSet<&str> {
        text.split('{')
            .skip(1)
            .filter_map(|piece| piece.split_once('}').map(|(name, _)| name))
            .collect()
    }

    /// Every key this file looks up, read from its own source.
    fn keys_used() -> BTreeSet<&'static str> {
        let source = include_str!("text.rs");
        let mut keys = BTreeSet::new();
        let mut in_fixed = false;
        for line in source.lines() {
            let line = line.trim();
            if line == "fixed! {" {
                in_fixed = true;
            } else if in_fixed && line == "}" {
                in_fixed = false;
            } else if in_fixed && !line.starts_with('#') && !line.starts_with("//") {
                keys.insert(line.trim_end_matches(','));
            }
        }
        for (at, _) in source.match_indices("fill_in(") {
            let rest = source[at + "fill_in(".len()..].trim_start();
            let key = rest.strip_prefix('"').and_then(|rest| rest.split_once('"')).map(|(key, _)| key);
            if let Some(key) = key.filter(|key| key.chars().all(|c| c.is_ascii_lowercase() || c == '_')) {
                keys.insert(key);
            }
        }
        keys
    }

    #[test]
    fn english_has_every_key_looked_up_and_no_other() {
        let english: BTreeSet<&str> = TABLES[0].text.keys().copied().collect();
        assert_eq!(TABLES[0].id, ENGLISH);
        let used = keys_used();
        assert!(used.len() > 400, "{}", used.len());
        assert_eq!(used.difference(&english).collect::<Vec<_>>(), Vec::<&&str>::new(), "looked up, not in English");
        assert_eq!(english.difference(&used).collect::<Vec<_>>(), Vec::<&&str>::new(), "in English, never looked up");
    }

    #[test]
    fn every_language_has_englishs_keys_and_holes() {
        let english = &TABLES[0].text;
        assert!(TABLES.len() > 1, "only English is bundled");
        for language in &TABLES[1..] {
            for (key, text) in english {
                let theirs = language.text.get(key).unwrap_or_else(|| panic!("{} lacks {key}", language.id));
                assert_eq!(holes(text), holes(theirs), "{} {key}", language.id);
            }
            let extra: Vec<_> = language.text.keys().filter(|key| !english.contains_key(*key)).collect();
            assert!(extra.is_empty(), "{} has keys English lacks: {extra:?}", language.id);
            assert!(languages().contains(&(language.id, language.name)));
        }
    }

    #[test]
    fn every_language_names_every_bundled_theme_and_group_and_no_other() {
        let names: BTreeSet<&str> = crate::gui::themes::all().iter().map(|(_, scheme)| scheme.name_key()).collect();
        let groups: BTreeSet<&str> = crate::cli::Category::ALL.iter().map(|category| category.key()).collect();
        for language in TABLES.iter() {
            assert_eq!(language.theme_names.keys().copied().collect::<BTreeSet<_>>(), names, "{}", language.id);
            assert_eq!(language.theme_categories.keys().copied().collect::<BTreeSet<_>>(), groups, "{}", language.id);
        }
    }

    #[test]
    fn numbers_take_the_language_digits_and_names_do_not() {
        let bangla = TABLES.iter().find(|language| language.id == "Bangla").unwrap();
        assert_eq!(with_digits("1,204 / 3:05.2", &bangla.digits), "১,২০৪ / ৩:০৫.২");
        assert_eq!(with_digits("42", &TABLES[0].digits), "42");
        assert!(is_number("12.50") && is_number("3 / 7") && is_number("-4%"));
        assert!(!is_number("maze-41x61.toml") && !is_number("Hard 7") && !is_number(""));
    }

    #[test]
    fn number_fields_read_back_what_they_show() {
        assert_eq!(parse_number(&format_number(1204.0, 0..=0)), Some(1204.0));
        assert_eq!(parse_number(" 2.5 "), Some(2.5));
        assert_eq!(parse_number("x"), None);
    }

    #[test]
    fn theme_text_falls_back_to_english_then_the_key() {
        assert!(set_language(ENGLISH));
        assert_eq!(theme_name("twilight_aurora"), "Twilight Aurora");
        assert_eq!(theme_name("my_own"), "my_own");
        assert_eq!(theme_category(crate::cli::Category::Eink), "E Ink");
    }

    #[test]
    fn filling_in_puts_each_value_in_its_place() {
        assert_eq!(path_of(12), "Path of 12 cells.");
        assert_eq!(status_ms(1.234_5), "1.23 ms");
        assert_eq!(canvas_end_on_floor("start", 2, 3, 4), ", start on floor 2 at row 3, column 4");
    }

    #[test]
    fn every_language_can_be_drawn_with_the_bundled_fonts() {
        let ctx = eframe::egui::Context::default();
        let mut fonts = eframe::egui::FontDefinitions::default();
        add_fonts(&mut fonts);
        ctx.set_fonts(fonts);
        let mut output = ctx.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
        let font = eframe::egui::FontId::proportional(14.0);
        // A character no font has is drawn as the replacement glyph; a drawable one is not.
        let drawn = |c: char| {
            ctx.fonts_mut(|fonts| {
                let galley = fonts.layout_no_wrap(c.to_string(), font.clone(), eframe::egui::Color32::WHITE);
                galley.rows[0].glyphs[0].uv_rect
            })
        };
        let replacement = drawn('\u{0378}');
        for language in TABLES.iter() {
            let chars: BTreeSet<char> = language
                .text
                .values()
                .chain(language.theme_names.values())
                .chain(language.theme_categories.values())
                .chain([&language.name])
                .flat_map(|text| text.chars())
                .collect();
            let missing: String = chars
                .into_iter()
                .filter(|c| !c.is_whitespace() && !c.is_control() && drawn(*c) == replacement)
                .collect();
            assert!(missing.is_empty(), "{} cannot draw {missing:?}", language.id);
        }
    }
}
