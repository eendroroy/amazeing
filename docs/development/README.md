# Developer guide

[Documentation](../README.md) · [Browser build](web.md) · [Contributing](../../CONTRIBUTING.md)

How the code is laid out, how to build and check it, and how to add algorithms, themes and sample mazes.

## Setup

- Rust 1.95 or newer (`rust-version` in `Cargo.toml`), edition 2024.
- For the browser build: `rustup target add wasm32-unknown-unknown`.
- For coverage: `rustup component add llvm-tools-preview`.
- For [fuzzing](#fuzzing): nightly Rust.

Building or installing the app needs nothing else. The tools the tasks use (`cargo-deny`, `cargo-fuzz`,
`cargo-llvm-cov`, `trunk`) are listed with their versions in `tools/xtask/Cargo.toml`. A task (`cargo check-ci`,
`cargo cov`, `cargo fuzz-run`, `cargo trunk`) installs the one it needs with `cargo install` the first time, if it is
missing; one you already have is used, whatever its version.

```sh
cargo run                      # the app
cargo run -- --help            # the command line
cargo trunk serve              # the browser build, locally
```

`cargo trunk serve` watches `web/index.html`, its target; restart it after changes in `src/` if the page does not rebuild.

## Layout

One crate builds the desktop app, the command line and the browser app. `pub mod maze` is the published library;
everything else is internal.

| Path | What it holds |
|---|---|
| `src/maze/` | The library: `Maze`, nodes and neighbours, every generator and solver, layouts (circular, Voronoi, Penrose, tilings), loops and braiding (`cycles.rs`), terrain, and the project's own `Random` |
| `src/maze/generator/`, `src/maze/solver/` | Algorithms by family; each public `foo` comes from the `forms!` macro and returns an `Algorithm` (`.run()`, `.traced()`, `.each(emit)`) |
| `src/engine/` | Run logic shared by every front end: the algorithm catalog, dispatch, stepped runs, playback, stats, heatmaps; the walkers of the Snake and Mouse tabs (`snake.rs`, `mouse.rs`) and contest mazes (`contest.rs`) |
| `src/geometry/` | Where each cell is drawn, as plain points, for every shape; thin walls |
| `src/gui/` | The `eframe` app: panels, menus, canvas, races, themes, presets, settings; effects in `lighting.rs` (the controls and how a frame is lit) and `effects.rs` (sizes and formulas, shared with GIFs) |
| `src/app/`, `src/cli/` | The command line: arguments, colour files, completions, and the `generate`, `report` and `export` commands |
| `src/svg.rs`, `src/raster.rs`, `src/animation/` | SVG, PNG and GIF output without a window; GIFs draw effects frame by frame |
| `src/sheet/` | Printable sheets for the command line and the window: laying out (`mod.rs`), making a set of mazes (`set.rs`), writing step by step (`job.rs`) and the PDF itself (`pdf.rs`) |
| `src/file.rs` | Reading and writing `.maze` files |
| `src/micromouse.rs` | Reading and writing micromouse maps, and their text cut up by cell for Mouse |
| `src/samples.rs`, `build.rs` | The sample mazes built into the program |
| `src/fuzzing.rs`, `tools/fuzz/` | What the [fuzz targets](#fuzzing) run, and the targets with their seeds |
| `src/web.rs` | What the browser build uses in place of files and the command line |
| `assets/` | Only what is built into the program: themes (`theme/`), sample mazes (`maze/`, see [docs/examples/mazes.md](../examples/mazes.md)) languages (`language/`) and their fonts (`font/`); also the theme colour rules (`rule/`) the tests and `cargo colours` read |
| `contrib/` | Everything else, laid out as `assets/` is: large mazes (`maze/`), images and the icon (`image/`), and committed shell completions (`completions/`). `contrib/mms/`, ignored by git, is where Mouse looks first for micromouse maps |
| `tests/` | CLI and integration tests |
| `benches/` | Criterion benchmarks and their settings |
| `tools/xtask/` | `xtask` package, helper programs: `check-ci` (the CI checks, run locally: `cargo check-ci`), `check-docs` (the docs against the app, and their links: `cargo check-docs`), `theme-colours` (theme colour generator: `cargo colours`) and `tool` (runs an outside tool, installing it if missing) |
| `web/` | The Trunk page; `trunk build --release --cargo-profile web-release` writes `web/dist` |

In `src/gui/`, `mod.rs` holds the `App` state and its start-up; its other parts are `impl App` blocks by concern:
`frame.rs` (one frame of the window), `fill.rs` (filling the canvas), `layout.rs` (sizes and layouts by window size), `storage.rs` (open, save, export,
presets, themes, new grids), `printing.rs` (the printable sheet window), `requests.rs` (asking before losing work), `keys.rs` (shortcuts), `playback.rs`,
`race_view.rs`, `bars.rs` (the top bar and how it folds), `bottom.rs` (the bottom bar and what gives way), `status.rs` (the status and its list), `menus.rs` (what the menus hold), `panels.rs` (the forms of the tabs), `fields.rs` (a setting's row, and groups that fold),
`pages.rs` (which settings show, and where), `back.rs` (the browser's Back closes them), `full_screen.rs` (Focus in a browser's full screen), `play.rs`, `app_icon/` (the icon that follows theme and maze), `launch.rs` (what to open first), `maze_code.rs` (codes and their box) and
`share_link.rs` (links that carry a code, solver and theme). `snake.rs` and `mouse.rs` are tabs whose walker moves by
itself; `walker.rs` answers for whichever is shown, so that playback, keys, light and the recorder ask once. Tests are in `tests.rs`. Larger parts are folders split the same way:

- `canvas/`: `mod.rs` (state, walls), `layout.rs` (cells to screen, floors, zoom, hit-testing), `marks.rs` (marks and
  repainting), `scene.rs` (a frame as a value: how each cell looks and the meshes made from it; testable without a
  canvas), `cache.rs` (the meshes and overlays kept between frames, and the only ways to drop them), `draw.rs`
  (`paint`: a scene's layers, in order), `run.rs` (what the effects remember of a run: clocks, pulses, cell fades,
  flow; no egui drawing), `run_state.rs` (the canvas's side of it), `show.rs` (a frame: input, pan, zoom, swipes, strokes),
  `snake.rs`, `mouse.rs`, `rim.rs` (the line that keeps the snake, mouse and food clear of any ground, and how much detail their
  size has room for), `sides.rs` (the walls and openings a mouse has just learned), `letters.rs` (the text of a map in place of walls), `portrait.rs` (the snake, mouse and food as SVG, for
  the theme pictures), `pins.rs`, `paint.rs` (colours and mesh pieces), `bench.rs` (frames without a window, for the
  benchmarks), `sight.rs` (frames as pixels, for `src/gui/sight.rs`) and `tests.rs`.
- `session/`: `mod.rs` (state and queries), `build.rs`, `solve.rs`, `run.rs` (a watched run over time), `edit.rs`
  (drawing by hand, undo) and `tests.rs`.
- `recorder/`: `mod.rs` (settings and the recording's phases), `capture.rs` (area, picture, border, buttons),
  `sink_native.rs` and `sink_web.rs` (encoding) and `tests.rs`.

A method shared across a folder's files is `pub(super)`; one used elsewhere in `gui` is `pub(in crate::gui)`. Give an item the narrowest visibility that builds, native and wasm: `pub(super)` before `pub(crate)`. The canvas's maze and a session's picks (`path`, `selection`, `draft`, `unsaved`, `auto_goal`) are read through fns and change only through their owner's fns.
Shared pieces have one home; reuse them rather than write another:

- Colour maths (WCAG luminance and contrast, OKLab, distance) is in `src/cli/colors.rs`; `look::packed` and
  `canvas::color` turn an egui colour into `0xRRGGBB` and back.
- Widgets are in `look.rs`: `drop_down` (a drop-down of values), `segmented`, `icon_button`. Shape, generator and solver
  pickers, grouped as the catalog groups them, are in `pickers.rs`. A setting's row, with its name at
  the left and its control in the page's column, is a `Field` in `fields.rs`; a group that folds is `fields::group`.
- Generators and solvers, their groups, limits and what they use, are rows in `src/engine/catalog.rs`. Tests read the
  rows instead of naming kinds: `loops` (a generator's mazes may hold loops), `walk` (a solver searches, wanders,
  follows a wall or fills) and `shortest` (its route is always a shortest one).
`src/animation/` is split too: `mod.rs` (GIF effects and the GIF kinds), `lane.rs` (one maze's run as frames),
`encode.rs` (writing frames) and `tests.rs`.

Every piece of text the window shows is looked up through `src/gui/text.rs`: a function per key, named for what it does
(the cell tool **Open** and opening a file are apart), that returns the text in the language chosen. The text is in
`assets/language/`, one TOML file per language; `build.rs` builds in every `.toml` there (English first) and every
`.ttf`/`.otf` font in `assets/font/`, which is added after the usual fonts. English needs no font file: it is drawn with egui's
built-in fonts (Ubuntu Light, and Hack for monospace), which every other script falls back from. Adding a language is
adding a file (and a font if its script needs one) and rebuilding: **Language**, under **More** in the top bar, lists it. A language's `[language]`
section may set `digits`, its ten digits zero to nine, which numbers filled into its text, the status bar and sliders and number fields (`.digits()` from `text::Digits`) use. A key a
language lacks shows in English; the tests in `text.rs` check that every language has English's keys and `{name}`s and
that the bundled fonts draw every character. To add window text, add a key to `English.toml` and every other language,
and a function to `text.rs`. Names that are kept or typed (theme and effect names, maze-code keys, file names, widget
ids, key glyphs) stay where they are, and so do the engine's names and descriptions shared with the command line.

`App.session` is `None` until a grid or maze is shown, so app code takes it with `let Some(session) = … else`. Tests
use `app.session()` and `app.session_mut()` (test-only, in `gui/mod.rs`), which fail with a message when no grid is
shown, rather than `session.as_ref().unwrap()`.

## Checks

CI (`.github/workflows/ci.yml`) runs only when started by hand from GitHub, so run the same checks locally before
committing. `cargo check-ci` (`tools/xtask/src/bin/check-ci.rs`, in the small `xtask` package) runs them all, goes on past a failure and names every failed step at the end; it
warns when the local clippy is older than the latest stable or the `wasm32-unknown-unknown` target is missing.
`cargo check-ci --fast` skips the tests, the docs check and the benchmark run. Coverage stays a separate step. The script runs:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -- -D warnings
cargo test
cargo check-docs               # the docs against the app, and their links
cargo bench --bench benchmarks -- --test
cargo deny check               # cargo-deny is installed first if missing
cargo cov                      # lines must stay at 90% or more
```

- Shorter: `cargo lint` and `cargo lint-web` are the two clippy runs, `cargo bench-check` the benchmark run.
- CI installs the latest stable Rust. An older local toolchain can pass while CI fails on a new clippy lint;
  `cargo check-ci` compares `cargo clippy --version` with the current stable (via `rustup check`).
- Lints beyond clippy's defaults are in `Cargo.toml` (`[workspace.lints.clippy]`), for the app and `tools/xtask/`. A
  function has at most 80 lines of code (`clippy.toml`): split it by step rather than allow it. An exception is an
  `#[expect(..., reason = "...")]` on the item.
- `cargo deny check` reads `deny.toml`: security advisories, licences that fit AGPL-3.0, crates.io as the only
  source; duplicate crate versions only warn. An advisory with no fix goes in `[advisories] ignore` with a reason.
- Tests build with `opt-level = 2` (`[profile.test]`), since the suite runs every algorithm on every shape. Debug
  assertions and overflow checks stay on. Do not set `panic = "abort"`: playback relies on `catch_unwind`.
- Run one test with `cargo test --lib NAME`.
- `src/gui/frames/` runs whole frames of the app without a window, so panels, menus and the canvas are tested
  like everything else. `mod.rs` holds the harness (`Window_`, `app`, `solved`); tests sit by topic in `access`,
  `bars`, `bottom`, `drawing`, `ends`, `fields`, `fill`, `floors`, `focus`, `forms`, `motion`, `mouse_text`, `panel`, `phone`, `room`, `runs`
  and `sheet`. A test can change the language: each
  test's thread has its own.
- `frames/room.rs` holds the least share of each window the maze may have. Raise a share with a change that gives the
  maze more.
- `src/gui/sight.rs` measures how well the snake, the mouse and the food stand out. It draws fixed moments of play
  without a window, compares the outline of each part with the ground beside it, and saves pictures of six themes.
  `cargo test --lib sight_report -- --ignored --nocapture` covers every theme and writes `target/sight/`; pick others
  with `SIGHT_DIR`, `SIGHT_THEMES`, `SIGHT_CELLS` (cell widths in pixels), `SIGHT_DENSITY` (pixels in a point) and `SIGHT_SCHEMES` (a folder of theme files to
  use in place of the built-in ones). `palette_report` compares the colours alone.

- `src/gui/scenes.rs` plays fixed moments of Build, Solve, Snake and Mouse without a window, to compare effects before and
  after a change. `cargo test --lib scene_report -- --ignored` saves strips of frames in `target/scenes/`; its first
  lines list the variables that pick looks, themes and cell widths. `effect_cost_report`, with `--nocapture`, prints
  the median and 95th percentile time of a frame with each effect, and what it looked at (`src/gui/work.rs` counts).
  An effect that changes other cells than before must tell `Scene::changed` in `canvas/scene.rs`;
  `only_the_cells_that_change_are_drawn_and_none_is_left_out` fails otherwise.

### Coverage

Coverage uses [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov) (see [Setup](#setup)). `cargo cov` prints
a summary per file, `cargo cov-html` writes a browsable report to `target/llvm-cov/html/`, and `cargo cov-lcov` writes
`lcov.info` for other tools; they are aliases in `.cargo/config.toml`. The whole suite runs instrumented, so expect it
to take several minutes. CI fails under 90% of lines.

### Benchmarks

`cargo bench --bench benchmarks` runs the Criterion suite; `cargo bench --bench benchmarks -- --test` only checks that
each benchmark runs, without timing it. Sample counts, warm-up and measurement times for each benchmark are in
`benches/bench-config.toml`, read when the benchmark target is rebuilt. Sample counts must be between 10 and 1000,
and durations must be positive. For a performance change, record a run before and after.

The large-maze benchmarks (500×500 and 1000×1000) time generation, a breadth-first solve, and a canvas frame after a
pan, with the maze fitted or eight times closer, filled or with thin walls. At 500×500 they also time a frame with
every effect on, the overlays of a torus and of tunnels, and a thousand cells recoloured. The canvas is driven without
a window through `amazeing::bench`, a hidden hook that is not a stable interface. Each has a `budget_ms`: up to three
runs are timed before its samples, also in test mode, and the run fails when even the fastest takes longer. Budgets
sit about three times above a run on an M-series Mac; raise one only with a reason.

### Fuzzing

`tools/fuzz/` holds [`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz) targets for what users bring in: `maze_file`,
`maze_code`, `theme` and `map_picture`. Each calls the function of its name in `src/fuzzing.rs`, built only for fuzzing
and tests. They need nightly Rust:

```sh
mkdir -p tools/fuzz/corpus/maze_file
cargo +nightly fuzz-run maze_file tools/fuzz/corpus/maze_file tools/fuzz/seeds/maze_file -- -max_total_time=60
```

The Fuzz workflow (`.github/workflows/fuzz.yml`) runs all four, ten minutes each unless told otherwise, only when started
by hand; the inputs that failed are kept with the run. Fix what an input breaks, then add the input to
`tools/fuzz/seeds/<target>/`: `cargo test` replays the seeds on stable, whole, cut short and with bytes changed. `tools/fuzz/` is a
workspace of its own, so other commands leave it alone.

### Shell completions

The scripts in `contrib/completions/` are committed. After changing command-line options, regenerate them with
`UPDATE_COMPLETIONS=1 cargo test --lib shell_completions_are_up_to_date`; `cargo test` fails while they are out of
date. How users install them is in the [command line guide](../reference/cli.md#shell-completions).

### Old files

`tests/fixtures/compat/` holds maze files, maze codes (`codes.txt`) and presets as released versions wrote them,
from 0.7.6 on, with `octagon` among them. `src/gui/compat.rs` opens each, makes its maze or picture, and compares an
FNV hash with `golden.txt`. When a format changes, add a fixture of the new one; never edit an old one. A change
meant to alter what an old fixture makes is rewritten with `UPDATE_GOLDEN=1 cargo test --lib compat` and noted in
the changelog.

### Seed stability

`src/engine/tests/seeds.rs` hashes the maze file of every generator on every shape for two seeds, and of each
finishing step (jumble, loops, braid, sparse, terrain, weave, floors, wrap), into `tests/fixtures/seeds/golden.txt`.
A change that alters one fails `cargo test`. If it is meant, add a `- **Seeds**` entry under Unreleased in the
changelog naming the generators and shapes that change; only then does `UPDATE_GOLDEN=1 cargo test --lib seeds_keep`
rewrite the file. Symmetric mazes are pinned by hashes in `src/engine/tests/symmetry.rs` and `symmetry_shapes.rs` instead.

## Rules that are easy to break

- **No panic on input.** Maze files, maze codes, presets and outline pictures come from users. Code reading them
  returns an error for the message row; `unwrap`/`expect` stay for invariants the program itself keeps.
  `src/gui/fuzz.rs` opens mangled files, codes and presets of every shape, seeded so a failure repeats; add a case
  there when a new input or setting is read. [Fuzz targets](#fuzzing) try many more inputs on nightly.
- **Errors are values.** What can fail returns an enum saying what went wrong: maze files (`FileError`), maze codes
  (`CodeError`), grids, masks and outlines (`GridError`), games (`PlayError`), races (`RaceError`), pictures and GIFs
  (`PictureError`, `GifError`), videos (`VideoError`, `RecordError`), presets (`PresetError`), saves (`SaveError`)
  and the browser (`WebError`). `src/gui/errors.rs` turns each into words through `text.rs`, so they show in the
  language chosen. Tests match the variant, not the words. A new kind of failure is a new variant, a new key in
  every `assets/language/*.toml`, and an arm in `errors.rs`. Command-line mistakes (`LaunchError`, `SchemeError`,
  export formats) name flags and stay in English, as clap's own do, so their enums word themselves; clap value
  parsers keep `String`, which is clap's contract.
- **Values in, values out.** An algorithm is `foo(inputs) -> Algorithm`; nothing runs until `.run()`, `.traced()`
  or `.each(emit)`, and a run is a pure fn of its options and seed. A game takes a `Move` (`Play::target` works out
  the cell without moving; `Play::play` applies it). The snake steps to a new value (`Snake::stepped`), so Back
  is the value kept before. The mouse changes in place, since what it knows is as large as the maze, and each step
  returns what it changed (`Mouse::step`, `Mouse::back`). Layouts that are slow to make (Voronoi, Penrose, Ammann-Beenker) are pure `new`s kept
  through `memo!` in `src/maze/layout_cache.rs`.
- **Messages in, rules in `update`.** Each GUI tab and the view panel has a `XxxMsg` enum of what the user does
  (`SnakeMsg`, `MouseMsg`, `PlayMsg`, `SolveMsg`, `BuildMsg`, `ViewMsg`). Views draw from data (`&State`, or a copy they edit)
  and return the messages; keys map to the same messages. A pure `update` on the tab's data applies the rules and
  returns a `Then` (what is left: a new grid, a solve, a repaint); `App::xxx_update` carries that out. Test the
  rules on the data alone, without egui.
- **Iterators where they read better.** Walk a polygon's sides with `util::edges`, not `corners[(i + 1) % n]`. Keep
  an index loop where the loop changes what it indexes, or the index is the point (pixels, grid cells).
- **Plain options.** `GenerateOptions::PLAIN` and `SolveOptions::PLAIN` (also their `Default`) are the plain
  settings; a literal names only what differs, `..Default::default()` (or `..PLAIN` in a `const`).
- **Seeds.** A maze is whatever the generator draws from its seed. A change to a generator that reorders its random
  draws changes the maze behind every seed already used. Compare generated mazes for fixed seeds before and after any generator change.
  `Random` (`src/maze/random.rs`) is kept in the project rather than taken from `rand` for the same reason.
- **Public API.** A change to `pub mod maze` that breaks callers needs a minor-version bump and a **Breaking** entry
  in the CHANGELOG.
- **Enum order.** New variants of `GeneratorKind` and `SolverKind` go where they belong without moving the others.
  The catalog rows follow the enum order, checked at compile time.
- **Docs are checked.** `cargo check-docs` compares the algorithm tables, shape families and README counts with the
  catalog, and the theme pictures with what the app draws. `cargo test` checks shell completions against the command line and sample mazes against their folder.

## Updating documentation

[Updating the documentation](updating-docs.md) says which pages a change touches, where to check facts, how to write
them and what to run. In short: update every page the change touches, then run `cargo check-docs`.

## Adding a generator or solver

1. Write the algorithm in its family under `src/maze/generator/` or `src/maze/solver/`, as an `async fn foo_impl`
   that reports its steps to an `Emitter`, and get its one public `foo` from `forms!`. `foo(..)` only takes the
   inputs; `.run()` gives the result, `.traced()` the result and every step, `.each(emit)` hands steps on.
2. Add a variant to `GeneratorKind` or `SolverKind` (`src/engine/procedure.rs`). Its clap attributes give the CLI
   name and alias.
3. Add a row in the same place in `src/engine/catalog.rs`: picker group, the short description shown on hover, its
   limits and flags (needs a goal, heuristic, weighting, mix), and the run function.
4. Add it to `docs/reference/algorithms.md` with the row's description and limits. Update the count in the root README.
5. Regenerate the completions:
   `UPDATE_COMPLETIONS=1 cargo test --lib shell_completions_are_up_to_date`.
6. Add a CHANGELOG entry under the next version.

The engine tests (`src/engine/tests/runs.rs`) run every algorithm on every shape it accepts, stepped and in one go,
and check that both give the same result, so a new row is covered at once.

## Adding a theme

1. Give it a section, named by its id (`twilight-aurora`), in `assets/rule/theme-input.toml` with its category, family
   and hues; the top of the file explains each key. Only a light theme (background luminance at least 0.4) may be
   `light`; a test checks it.
2. `cargo colours NAME` shows the colours it leads to, the wishes they miss, or the rules that leave it none. Change the
   input until they suit, then add `--write` to save `assets/theme/NAME.toml`. Never edit that file by hand: the next
   `--write` replaces it.
3. Add the id to `BUNDLED` in `src/gui/themes.rs`, beside the others of its category, and the name key (the id in snake
   case, `twilight_aurora`) with its text to `[theme_names]` in every `assets/language/*.toml`.
4. Run `cargo test --lib themes`. It checks every built-in theme against the
   [contrast rules](../reference/themes.md#contrast-rules), and that each has an input.
5. Draw its preview with `cargo themes`, which redraws every built-in theme in `docs/assets/themes/<name_key>.svg`, and
   add the picture and a row for the theme to [Themes](../reference/themes.md#built-in-themes).
6. Draw its [app icons](#the-app-icon): `UPDATE_ICONS=1 cargo test --lib icon_pictures_are_up_to_date`.

## The app icon

While the app runs, `src/gui/app_icon/` draws its icon, so a theme needs no picture of its own:

- `shapes.rs`: one icon per cell shape, as points without colours: outline, route cells in order, walls. A shape
  without one shows the hexagon.
- `colours.rs`: outline and walls from the theme's background and wall colours, the route from heatmap low through
  search to path. A colour too near the walls is left out. Seven built-in themes have a route picked by eye (`picked`).
- `place.rs`: sets it on macOS, Windows, X11 and the web. Wayland has no way to.

`contrib/image/icons/<theme>/<shape>.svg` hold the same icons as pictures. After adding a theme or changing its colours,
draw them again with `UPDATE_ICONS=1 cargo test --lib icon_pictures_are_up_to_date`; `cargo test` fails while they are
out of date. The bundled icon is `contrib/image/icon.svg`. `web/icon-*.png` are the same icon for
[the installed browser app](web.md#the-page), drawn again with `UPDATE_ICONS=1 cargo test --lib web_icons_are_up_to_date`.

## Adding a sample maze

Put the file in `assets/maze/`. `build.rs` builds every `.maze` file there into the program, ordered demo,
small, medium, large, then by name; there is no list to edit. Large mazes that should not be built in go in
`contrib/maze/`, which is left out of the crate.

- Name it `tier-shape-kind-ROWSxCOLS.maze`, with the file's real grid size; tiers go by open cells. A test checks
  the name against the file.
- Names with `braided`, `loops`, `terrain`, `ring`, `spiral` or `corridors` must have several routes between the
  first and last open cells; any other must have one. A test checks this too.
- Add a row to `docs/examples/mazes.md` with its start, goal and how it was made.

## Maze files

A `.maze` file is the shape's name on the first line, then one line of cell values per row: `1` open, `0` blocked,
`-1` outside the maze, `2` mud, `3` water. The [command line guide](../reference/cli.md#maze-files) has the details.

## Releasing

1. Set `version` in `Cargo.toml` and rename the CHANGELOG's top heading to that version.
2. Run every check above.
3. Tag the release commit with the bare version (`git tag 0.16.0`) and push the tag.
4. Start the Release workflow (`.github/workflows/release.yml`) by hand on GitHub. Leave **tag** blank to use the
   version in `Cargo.toml`. It stops if the tag is missing, `Cargo.toml` at the tag names another version, or the
   CHANGELOG has no `## <version>` section. It builds a Linux `.tar.gz`, a macOS `.dmg` (with `make-dmg.sh`) and a
   Windows `.zip`, and attaches them to a **draft** release whose notes are that CHANGELOG section. If the release
   already exists, its files are replaced. Tick **publish_dry_run** to also run `cargo publish --dry-run`. Check the
   draft, then publish it on GitHub.
5. macOS by hand: `./make-dmg.sh` builds `target/dmg/Amazeing-VERSION.dmg`, signed ad hoc and not notarized. It draws
   the icon from `contrib/image/icon.svg` with `rsvg-convert` (`brew install librsvg`); set `ICON` to a 1024×1024 PNG
   to use another.
6. Browser: start the Pages workflow (`.github/workflows/pages.yml`) by hand on GitHub; it publishes the app under
   `/app/`.
