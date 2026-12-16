# Changelog

## Unreleased

### Added

- **Languages**: the window's text can be shown in Bangla (বাংলা) as well as English, from Edit → Language; the choice
  is remembered. Each language is a TOML file in `assets/languages/`, built into the program; a new file there shows in
  the menu after a rebuild. Generator, solver and shape names and maze codes stay in English.
- **`theme-preview`** command: draws a theme preview as SVG, for one scheme file or every built-in theme, into
  `docs/images/themes/`, a folder given with `-o`, or the current folder with `--here`.

### Changed

- `assets/` holds only what is built into the program; the large mazes and the images moved to `contrib/maze/` and
  `contrib/image/`.
- The sample mazes moved from `assets/maze/included/` to `assets/maze/`, and the theme files from `assets/scheme/` to
  `assets/theme/`.
- The nine single-hue schemes (`grayscale` and the `-biased` ones) are built-in themes now, listed with the dark
  themes; 30 in all.
- Every piece of text the window shows is kept in one place, ready for translation.

### Removed

- The `theme_previews` example; `theme-preview` replaces it.

## 0.14.6

### Added

- **Play** on the Solve tab: walk the maze from the start to the goal with the arrow keys or `W` `A` `S` `D`, or click
  or tap a neighbouring cell, on every shape. **Hint** (`H`) lights the next cell of a shortest route and counts as 5
  moves; **Fog** (`F`) hides what you have not seen. The panel shows time, moves, shortest route and a score; a maze
  with a maze code keeps its best result between runs.
- **Difficulty**: a walk from start to goal is rated 0 to 100 and Easy, Medium, Hard or Expert, from branching off the
  shortest route, dead-end depth, cells off the route, size and turns. The status row and `report` show it. The Build
  form's **Difficulty** and `generate --difficulty` try up to 32 seeds for a maze of that level; the seed found goes
  into the maze code. Presets keep the choice.
- `scripts/check.sh` runs the CI checks locally: format, clippy for the native and browser builds, tests and a
  benchmark run, and names every step that failed. It warns when the local clippy is older than the latest stable.
  `--fast` skips the tests and benchmarks.
- Tests that open mangled maze files, random maze codes and presets with extreme values on every shape: each is
  refused with a message or opens, draws and solves.
- A seed guard: every generator on every shape, and each finishing step, is checked to make the same maze for a
  seed as before; a release that changes one says so here under **Seeds**.
- **Wrap**: square, hexagon and triangle grids can join their left and right edges (a cylinder) or all four (a torus),
  from the Build form's **Wrap**, `build --wrap` and `generate --wrap`. Passages cross the seam, each marked on both edges by a short bar in a
  colour of its own, in the window and in SVG, PNG and GIF exports (**View ▸ Seam marks** or
  `export --no-seam-marks` hides them); thin walls stay open there, and play and turn counts
  take the short way round. The maze file keeps `wrap=` beside the shape, and maze codes
  and presets keep it. Generators with a limit (the room generators, such as binary tree and sidewinder, and the
  labyrinths) are greyed out on a wrapped one, and only heuristics that count steps (`dijkstra`, `auto`, `geometric`,
  `landmarks`) are safe there; `auto` and `geometric` fall back to `dijkstra`.
- **Weave**: on flat square grids passages cross over and under each other. Build's **Weave** slider,
  `build --weave` and `generate --weave` lay tunnels under about that share of the places where one fits, after any
  generator; a maze without loops keeps none. Solvers, play and effects step through tunnels; thin walls close the
  bridge's sides, block walls get rails across it, in the window and in SVG, PNG and GIF exports. The maze file keeps
  the bridges as `weave=` beside the shape (old files open unchanged); maze codes and presets keep the slider. Only
  heuristics that count steps are safe on a woven maze, as on a wrapped one.
- **Printable sheets**: a `.pdf` output of `export` or `generate` lays mazes out on A4 or Letter (`--paper`), one or
  more to a page (`--per-page 2x3`), with solution pages after them (`--solution`). `generate --count N` makes N
  mazes, one seed each; each carries its maze code as text and as a QR code that opens it in the window.
- **Accessibility**: Tab moves through the window in reading order (the bottom bar now after the side panel and
  the canvas), with a focus ring that keeps 3:1 in every theme; the canvas and status row are labelled for screen
  readers through AccessKit (now built in), with run results and errors announced.

- **Floors**: flat square and hexagon mazes stack up to 8 floors joined by stairs (`--floors`, `--stairs`, Build
  ▸ Maze, maze code and presets); stair ends are marked in matching colours, View ▸ **Floors** shows one floor with
  the one below ghosted (`Page Up`/`Page Down`), and `Enter` takes a stair in play. Files keep `floors=` and
  `stairs=`.
- **Shape and text outlines**: Build ▸ Ground ▸ **Outline** cuts a grid to a heart, star, circle or typed letters
  (joined along their foot), with no picture needed; also `--outline` and `--text`, the maze code (`outline=`,
  `text=`) and presets.
- `amazeing list shapes|generators|solvers|themes` prints what each is, and `--json` for scripts; `report --json`
  prints every figure as one object; `-q`/`--quiet` leaves out notes and the seed line. Exit codes are listed in
  the command line guide.

### Changed

- **Large mazes**: the canvas draws only the cells in sight, and keeps thin walls between frames, so panning a
  1000×1000 maze zoomed in takes 0.6 ms a frame instead of 5.7 (2 ms instead of 46 with thin walls). GIF frames
  hold only what changed: a solve GIF of an 81×81 maze went from 87 MB in 56 s to 13 MB in 29 s. A video skips
  converting a picture that did not change. New benchmarks time 500×500 and 1000×1000 mazes against budgets.

### Breaking

- `Grid` and `NodeFactory` gained a public `wrap` field, so code that builds them field by field must name it; use
  `NodeFactory::new` or `Maze::factory`, which make nodes that step across a maze's joined edges.
- `Heuristic::safe_with` takes a third argument, whether the maze has tunnels; `Heuristic::safe_for` reads it from
  the maze.

### Fixed

- Maze files from 0.7 and before, which name the outline on a line before the shape, open again.

## 0.14.5

### Added

- Three labyrinth generators, in a new **Labyrinths** group: one path with no junctions from the edge to the centre.
  `classical` (`cl`) draws the Cretan labyrinth with 3, 7, 11 or more circuits, on square and circular grids;
  `chartres` (`ch`) draws 11 circuits in four quarters in the manner of Chartres (not the cathedral's own path), on
  circular grids of 26 rings or more; `roman` (`ro`) walks the four quarters of a square one after another, each
  filled by a pattern the seed picks. A source off the path is joined to it by a short spur.

### Removed

- The `octagon` shape: its diagonal sides never touched another cell, so it made the same mazes as `square`. Files,
  maze codes and presets that name it open as `square`.

### Changed

- Shape families are **Regular**, **Bricks and weaves**, **Tilings**, **Pentagons and duals** and **Round and
  irregular**, the same in the app and the README.
- `octagon-square` and `cairo` are drawn from their polygon tilings. Every maze file opens as before, and `cairo`
  draws as before; `octagon-square` has slightly smaller squares and a narrower margin, and the same seed builds a
  different maze on it.
- **Ripple** pulses slower: a ring starts at most once a second (was every third of a second) and spreads more
  slowly over 3 seconds.
- Stronger effects: **Trail** lasts two seconds and stays bright longer before it fades; **Pop** takes 0.6 seconds
  and overshoots a little before settling; **Frontier** draws a breathing door, lighter or darker than the visited
  cells, inside each frontier cell (colour only in GIFs), over the trail; **Beacon** is brighter, dims less between
  breaths, and adds a fainter second ring.
- The Build tab lists only the effects a build shows: **Reveal**, **Frontier** and **Beacon** are hidden there, keep
  their state, and are never drawn while building.
- The outline mask is picked with a file dialog (**Choose…**) instead of a typed path, and **Remove** clears it.
- The Build and Solve tabs fold nothing: **More options** is gone. Build shows headed groups (**Maze**, **Method**,
  **Routes and loops**, **Ground**), with the generator's own settings (Heuristic, Jumble, Weighting, its mix)
  indented under it; Solve shows **Paths**. A changed group shows a **Defaults** link that sets it back.
- A watched build locks its settings, playing or paused, until it ends or **Reset**: the Build form, **Generate**,
  presets, opening a maze or a code, and the drawing tools are disabled, and say why.
- The app names shapes, generators, solvers and heuristics in words: **Octagon Square**, **A Star**, **BFS**, **IDA
  Star**, **Greedy Best First**, **A Star (Manhattan)**. The command line, maze codes, presets and file names keep the ids.
- 100% zoom draws a cell about 15 points across on every shape, so a 45 × 56 hexagon maze fits a typical window at
  about 100% rather than 46%. What is drawn is unchanged; only the zoom shown is.
- **Alternate routes** works together with **Extra loops** and **Braid**: the routes are set first, then loops and
  braiding go only where they add no route between the ends. With either set, 0 alternate routes still means no
  limit. The message row says when the routes left fewer loops or braided dead ends than asked for.
- Counting the routes between the ends skips loops that hang off them, so it no longer gives up on looped mazes.

### Fixed

- A long outline picture name no longer widens the side panel: it is cut short, with the full path on hover.
- **Trihexagonal** mazes no longer stop after a few cells with **bfs**, **prim**, **kruskal**, **growing-forest**,
  **a-star** and **beam-search**. A hexagon with all six triangles open sealed its tree; now a couple of dead ends
  give way so it grows on, and a watched build shows them closing. Mazes on other shapes are unchanged for a seed.

## 0.14.4

### Added

- **Beacon**: a soft halo around the start and goal, breathing slowly, still in Calm; in the app and in GIFs.
- **Flow** floods a just-built maze: one wave crosses it outward from the start while the cells settle.
- The web app starts the effect mode at **Calm**, with every effect still off, when the browser asks for reduced
  motion.
- Nine single-hue example schemes in `assets/scheme/` for `--colors`: `grayscale` and `red-biased`, `green-biased`,
  `blue-biased`, `yellow-biased`, `orange-biased`, `cyan-biased`, `purple-biased` and `pink-biased`. Each uses shades
  of one hue and passes the built-in themes' contrast rules; [Themes](docs/themes.md) shows them.

### Removed

- The **Glow** and **Magnify** effects, which hardly showed beside **Torch**, **Trail** and **Pop**, and the
  `gravity-well` name. The two ripples are one **Ripple**: rings of light and shade that also push cells where
  motion is allowed. `export --effects` rejects the old names (`glow`, `magnify`, `ripple-colour`, `ripple-shape`,
  `gravity-well` and their short forms), and a preset naming one fails to load with an error naming the effect.
  Use **Trail** for Glow, **Pop** for Magnify and **Ripple** for either ripple.

### Changed

- Pausing a watched build, solve or race holds the run and its trail, while what moves goes on: ripples finish,
  popped cells finish growing, fades complete, Flow travels and Beacon breathes. For 12 seconds the paused newest
  cell keeps pulsing (a ripple every third of a second, a pop every second, the torch breathing), then it settles
  and a paused app with nothing moving draws no new frames.
- **Ripple** is slower and softer: each ring spreads at half the speed over 1.2 seconds, with a fainter tint and a
  smaller push.
- **Flow** runs from the start to the goal at the run's speed, six cells long with a band-long gap between passes,
  for as long as the route shows, instead of looping at a fixed speed and stopping three seconds after the run. A
  pass takes at least a third of a second. GIFs draw it at their steps per frame.
- **Frontier** lights the open doors a solve left behind, cells it is done with that still border unreached open
  ground, instead of the edge it is visiting.
- GIFs draw **Frontier** and **Backtrack**, and tint their effects with the window's accent.
- **Ripple** tints toward the bright accent, so its rings show on dark walls, and starts at most three rings a
  second (WCAG 2.3.1).
- The effects sit in one grid of nine toggles, two to a row, under one **All** box; disabled ones say why.
- More contrast without glare. The window's panels, buttons, borders and text are found from contrast targets in
  OKLab lightness instead of fixed blends, so buttons and outlines stand out in the darkest themes too; the accent is
  made light enough to stand 3:1 on the panel. The maze rules are raised (passages / walls 5.5:1, route 2.5:1, start
  and goal 2:1, each with an OKLab-distance alternative) and capped (passages / walls at most 15:1, large areas no
  lighter than L 0.90 in dark themes, limits on chroma), and the themes are retuned to pass them, keeping their hues.

## 0.14.3

### Added

- A UI specification in `docs/specs/ui.md`: layouts for desktop, tablet and phone, design tokens, components,
  states and interaction rules.

### Changed

- A phone layout: one **Menu**, Start, Goal and one drawing tool with the others behind an arrow, playback as drawn icons, and
  settings that open over the maze and fold when a run starts, so the maze takes most of the screen. A phone on its
  side gets a drawer at the left. The start grid's cells are large enough to tap.
- Two fingers pan and pinch the maze without drawing; a stroke that turns into a pinch is taken back.
- Effects have four modes, None, Calm, All and Custom, which enable and disable the controls in place of the Calm
  box; an All box beside Along the run switches the enabled ones, and changing a control by hand switches to
  Custom. The Light, Lens and Ripple choices sit in lower strips.
- On a phone the video settings open from a chip beside the record button, and while recording Stop and Abort stay on screen.

## 0.14.2

### Added

- Eight themes, making 21: high contrast `contrast-ember`, `contrast-aurora` and `contrast-neon`; e-ink
  `ink-night`, `slate-ink` and `kaleido-night`; and the first light themes, `paper-day` and `linen-day`.

### Changed

- A watched build ends as a watched solve does: its trail, pop, ripples, Reveal and Backtrack fade out instead of stopping
  at once.
- A watched build no longer ends with a bright band sweeping across the maze; its cells turn from the build's
  colours to the finished maze's over a second instead of switching at once.
- The effects of a watched build or solve always fade out over one second when it ends, even after a short run.
- Mud and water stay visible under a run: visited cells, the frontier, the route and the heatmap mix in part of the
  ground's colour, in the app, in videos and in exported pictures and GIFs.
- The theme guide shows a preview of each theme with every colour it sets, drawn by `cargo themes`.

## 0.14.1

### Changed

- Coming to **Solve** no longer solves the maze: the route and results wait for the new **Solve** button, or
  **Watch**. Once shown, the route follows the ends and settings as before.
- The **Build** and **Solve** tabs moved to the tool row, which now starts at the window's left edge, with the tools
  at its right end. The main buttons moved to the left end of the bottom bar, which also spans the window.
- **Maze code** moved to the menu bar, left of **View**.

### Fixed

- **Fill** now fills the canvas on every shape but the circle. Triangle, octagon-square, herringbone, Penrose and
  several Archimedean tilings used to come out far too narrow or too wide.
- A maze code's start or goal near the edge of a triangle, herringbone or similar grid, which lay out more rows or
  columns than asked for, is no longer refused.

## 0.14.0

### Added

- **Record** saves watched runs as MP4 videos ready for YouTube. Turn it on, press **Watch**, and the run is recorded
  from a short pause before it to a short pause after it; then a save dialog offers a name made from the run. While
  the recorder is on, its settings show above the main button: 720p to 4K, low, standard or high quality, 30 or 60
  frames a second, 16:9, 9:16 or the area's own shape, the maze or the whole canvas, the margin and both pauses. A
  border marks what is recorded; pan, zoom and the view panel wait until the recording ends. In a browser the video
  downloads.
- **Maze code** at the right of the tool row (or **Edit ▸ Maze code…**) shows one line of text that makes the shown
  maze again: shape, size, method, seed, ends and changed options, split by `;`. Edit it and press **Update** to make
  another.
- **File ▸ Export ▸ GIF of the generation** saves an animated GIF of how the maze was made.
- A **Colours…** button under the themes shows every colour of the current theme and what it is used for.

### Removed

- The colour scheme generator page. To make a theme, copy one from `assets/scheme/` and change its colours.

### Changed

- Tool buttons are grouped like the **Build** / **Solve** tabs; only the chosen one lights up.
- The top bar's **File**, **Edit**, **View**, **Fit** and **?** look like buttons. **View** stays pressed while the
  view panel is open, and the panel now starts closed.
- The theme list shows four rows, with each theme's name above it.
- On **Build**, the heuristic choice now sits right under **Method**, as on **Solve**.
- **Back** and **Step** use plain `<` and `>`, which every font can show.
- After a watched run, effects fade out gently instead of stopping at once or running forever.
- The grid shown at start fills the canvas, as **Fill** would.
- Runs play at 100 steps a second at first, down from 200.

## 0.13.0

### Changed

- More room for the maze: widgets sit closer on a wide window, the tools are a thin row above the maze, and the side
  panel is narrower. Touch screens keep their larger sizes.
- The view panel fits without scrolling. Themes show as small colour strips, and the Theme section can fold away.
- The bottom bar is two rows: playback buttons with the run time, then a status row.
- The status row shows facts about the maze, the run, and the cell under the pointer. Hover any piece to learn more.
- Race lanes are arranged so each maze is as large as possible.
- The effects along the run are easier to see.

## 0.12.2

### Added

- Eight new dark themes, and `docs/themes.md`, a guide to themes and making your own.
- **Fill** on Build picks rows and columns that fill the window.
- A view panel on the right for theme, effects, walls and heatmap, opened with **View** or `V`.
- New effects along the run: **Trail**, **Pop**, **Reveal**, **Flow**, **Frontier** and **Backtrack**.
- **Calm** keeps only the gentle colour effects and drops the moving ones.
- Exported GIFs show the effects too, also from the command line.
- Each lane in a race has its own light.
- Ripples start from each new cell, and a finished run ends with a sweep or burst.

### Removed

- Light themes and six dark ones; all 13 built-in themes are now dark. Light colours can still be loaded from a file.
- The Play tab and `play` command, share codes, the **New blank grid** button, the **Pan** tool, and the
  `gravity-well` effect.

### Changed

- Five themes got slightly lighter, tinted backgrounds.
- Softer, rounder buttons. The chosen tool is filled with the theme's accent and shows a dot in its colour.
- Effects look the same at any size or zoom, with a **Strength** slider.
- Three simple choices replace six effect checkboxes: **Light**, **Lens** and **Ripple**. Old presets still load.
- Effects pause and step with the run, and fade in and out with it.
- Thin walls and cell corners pick up the effects and look softer.
- The whole window takes its colours from the theme.
- Changing size or shape asks before throwing away a drawing.

## 0.12.1

### Added

- Smarter heuristics for A*: `geometric`, `auto` and `landmarks`. They never overestimate, so routes stay shortest,
  and `landmarks` can check far fewer cells.
- Each solver can have its own heuristic, so one solver can be compared with itself.
- The forms warn when a heuristic may give a longer route on the chosen shape.

### Changed

- Solving uses `auto` by default instead of `dijkstra`: same routes, fewer cells checked.
- A* checks far fewer cells on open ground.

### Fixed

- The docs now list correctly which shapes each heuristic suits.

## 0.12.0

### Added

- Thirteen sample mazes, and 26 built-in mazes in the Library in all sizes and many shapes.
- Seven new ways to make mazes and six new ways to solve them.
- **Thin walls**: walls drawn as lines between passages, with adjustable thickness.
- New light themes and a `high-contrast` theme.
- Export a race of solvers as one GIF.
- **Overlay** shows which cells two solvers visited, and which both did.

### Changed

- Opening a maze switches to Solve.
- **Generate** no longer needs ends picked first, except for `a-star`.
- The menu bar shows the file name and whether it is saved.
- Watching a run is several times faster on large mazes.
- Hover a generator or solver to see what it does.
- Phones get a layout made for small screens.
- Start and goal are drawn as clear markers, easy to find even on huge mazes.
- Results show `…` until a watched run ends.
- All themes redrawn in softer, easier-to-read colours.
- **For developers:** `maze::Trace` changed shape (breaking).

### Removed

- Two near-duplicate themes, unused colour files, and eleven repeated sample mazes.

## 0.11.1

### Changed

- Commands open the app ready to go: `build`, `solve` and `play` take the shape, size, ends and solvers.
- `solve` opens the window; `report` solves without one.
- Fewer command-line options.

### Removed

- The `gui` and `compare` commands, and many advanced options.

## 0.11.0

### Changed

- A redesigned window: three tabs (Build, Solve, Play) instead of seven, File, Edit and View menus, and tools beside
  the maze.
- Compare up to nine solvers, side by side, with a results table.
- Generate again and again on the same grid; start and goal stay when switching tabs.
- **Alternate routes** sets how many extra routes a maze has.
- Shapes, generators and solvers are grouped, shapes with pictures.

### Added

- Redo, and an Erase tool for mud and water.

## 0.10.3

### Added

- Four new tile shapes, plus irregular `voronoi` and never-repeating `penrose` shapes.

## 0.10.2

### Added

- A `circular` shape: rings of cells around a centre.

## 0.10.1

### Added

- Step back through a paused run.
- New colour themes, including one friendly to colour blindness.
- Mud and water in generated mazes.
- Many new generators, solvers and tile shapes.
- Play modes: daily maze, shared codes, fog, best times, keys, a chaser and racing a solver.
- A `compare` command that averages results over many mazes.
- More maze measures: loops, corridor length, turns and branches.

### Changed

- Runs are worked out as they are shown, so they start at once.

## 0.10.0

### Added

- A desktop app to make, solve, edit and save mazes, and a browser version.
- Repeatable mazes from a seed, and commands that work without a window.
- Many new generators and solvers.
- Braiding (removing dead ends), statistics, single steps and heatmaps.
- Race and play modes.
- Export to SVG, PNG and GIF, and maze outlines from images.
- Mud and water.
- Remembered window size, folder and theme, and shareable presets.

### Removed

- The old window commands, their settings files and the old renderer, plus five old procedures.
