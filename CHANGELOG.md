# Changelog

## 0.13.0

### Changed

- A more compact window, with more room for the maze. On a wide window widgets sit closer together, while a narrow
  (touch) window keeps its sizes. The tools are a thin row along the top of the canvas instead of a column beside
  the side panel, and the side panel starts at 220 points instead of 240.
- The view panel fits without scrolling. Themes are strips of six colours (open, wall, start, goal, route and
  visited), two to a row, in a box that shows three rows and scrolls. The line below names the theme under the pointer
  or focus. The Theme section folds closed, showing the chosen theme's strip and name, and the app remembers whether
  it is open. Effect names sit beside their switches, and toggles are two to a row. Long switch names no longer
  widen the panel.
- The bottom bar takes two rows instead of three. The playback row reads **◀ Back**, **Step ▶** and **Reset**, with
  each key in a tooltip. It shows how long a watched run has taken and ends with the hint.
- The status row gives the shape and size, the seed behind a generated maze, its dead ends and loops, the step of a
  watched run or the solve's route, visited cells, cost and time (or a race's finishing order). At the right end it
  gives the cell under the pointer, what it is (open, wall, mud or water and its cost), whether it is an end, how far
  along the route it is, and the zoom. When the row is short, the least useful pieces give way first; hovering any
  piece explains it.
- Race lanes are laid out to show each maze largest: stacked on a tall canvas, such as a phone held upright, or for a
  wide maze, and side by side otherwise.
- The effects along the run are easier to see.

## 0.12.2

### Added

- Eight dark themes: `mocha-pastel`, `rose-dusk`, `wave-ink`, `city-night`, `evergreen-night` and `fjord`, and
  `parchment-night` and `sage-night`, dark versions of `parchment` and `sage-day`.
- `docs/themes.md`, a guide to the themes, the scheme file format and the contrast rules.
- **Fill** beside **Size** on Build: about as many cells, in rows and columns that fill the canvas.
- A view panel on the right with the theme, effects, walls and heatmap, in place of the **View** menu. **View** in the
  menu bar or `V` opens and closes it, and the app remembers which. Themes show as preview cards and the heatmap as a
  three-way switch. On a narrow window the settings are a third tab of the bottom sheet.
- Effects along the run, under **Effects ▸ Along the run**: **Trail**, **Pop**, **Reveal**, **Flow**, **Frontier**
  and **Backtrack**, saved in presets under those names. Flow keeps travelling along the route after a watched or
  instant solve; Frontier shows only while solving.
- **Calm** under **Effects**: keeps the light and the effects that only change colours, and leaves out the lens,
  ripples, Pop and Flow. Presets keep it as `calm`.
- GIFs exported from the app draw the effects that show: Light, Ripple (as colour), Trail, Reveal and Flow, timed by
  frames so the same maze always gives the same GIF; thin walls take the light. `export --effects` and `--strength`
  draw them into a GIF from the command line.
- Each lane of a race of compared solvers has its own light, with the chosen effects except Frontier.
- Ripples start at each newly carved or visited cell, and with Ripple on a watched solve ends with a burst from the
  goal back along the route and a watched generation with a sweep across the maze.

### Removed

- The themes `forest-night`, `neon-grid`, `lava`, `deep-reef`, `aurora-pop`, `mono-amber`, and every light theme:
  `parchment`, `mist-blue`, `sage-day`, `safe-day` and `ink`. All 13 built-in themes are dark; a light scheme can still
  be loaded with `--colors`. A saved theme that was removed falls back to `twilight-aurora`.
- The Play tab and the `play` command: walking a maze, keys, the chaser, the opponent, fog, the daily and random
  mazes, and best times.
- Share codes, with **Share code** and **Code…**.
- The **New blank grid** button on Build; changing the shape or size still shows a blank grid to draw on.
- The **Pan** tool; with **Start** or **Goal**, a drag already pans.
- The `gravity-well` effect, which shrank the cells being watched; a preset that has it loads with no lens.

### Changed

- `twilight-aurora`, `ocean-night`, `ember-night`, `safe-night` and `high-contrast` have slightly lifted, tinted
  backgrounds and walls, with their accents kept.
- Buttons are softer and rounder, raised on shadows instead of outlined. The chosen tool and each tab's main button
  are filled with the theme's accent, halfway between its start and goal colours, and each tool shows a dot in the
  colour it picks or paints. Build and Solve are a segmented control, and the menu bar's menus open just below it.
- Effects take their size from the canvas instead of the cell count, so they look the same on every shape, size and
  zoom, with a **Strength** slider in the view panel; only cells in their reach are redrawn.
- Three effect controls replace the six effect checkboxes: **Light** (Off, Torch, Glow), **Lens** (Off, Magnify) and
  **Ripple** (Off, Colour, Shape). Presets save them as `torch`, `glow`, `magnify`, `ripple-colour` and
  `ripple-shape`; the old names `fish-eye`, `chromatic-wave` and `shockwave-pulse` still load as `magnify`,
  `ripple-colour` and `ripple-shape`. An old preset with both torch and glow, or both ripples, keeps the one listed
  last.
- Effects follow the run's time: pausing freezes them, and stepping moves them one step.
- The effects that end with a run fade in and out over 0.2 seconds as it starts and ends.
- Thin walls take the light and the colour ripples, as the cells do.
- The torch fades distant cells toward the theme's background instead of darkening them, so dark themes keep their
  contrast, and the glow tints toward the theme's accent instead of the visiting colour.
- Cells have slightly rounded corners, in the window and in exported SVG and PNG pictures, except with thin walls.
- Panels, fields, buttons and menus take their colours from the theme's background instead of egui's grey, with
  slightly larger text, more room between widgets, faint outlines and menus on soft shadows.
- Changing the shape or size on Build while unsaved drawing is on screen asks before replacing it with a blank grid,
  rather than leaving the drawing.
- In a browser, the theme is kept in local storage as soon as it is picked.

## 0.12.1

### Added

- Two heuristics, safe on every shape: `geometric`, the straight line between cell centres over the longest step
  between neighbours, and `auto`, the strongest safe estimate for the shape: exact on open grids of every repeating shape, and a
  ring-and-turning bound on circular grids. Solvers can use both; generators cannot,
  so share codes keep making the same mazes, and codes that ask for them are refused.
- A `landmarks` heuristic that sees walls and terrain: it measures the cheapest costs from up to 8 far-apart cells
  the first time a maze is solved with it, keeps them until the maze changes, and is safe in every maze. A* visits
  50–75% fewer cells with it than with `auto` on most sample mazes, and once the tables are made it is faster too. Solvers can use it; generators and share codes cannot.
- Each solver on the Solve tab that uses a heuristic has its own heuristic picker, so a solver can be compared with
  itself under different heuristics. Results, Statistics and race lanes name the heuristic, as in
  `a-star (landmarks)`.
- `solve --heuristic` picks a heuristic for each solver, by place in `--solver`, so a solver can be listed twice
  with different heuristics; `report --heuristic` picks one for its solver (default `auto`). `report` names the
  heuristic and, for `landmarks`, how long making it took, with a note on standard error when it may overestimate on
  the shape.
- Statistics shows how long `landmarks` took to make ready.
- `landmarks` are made about three times faster: each cell's open neighbours are found once, the searches use a
  breadth-first queue without terrain and a bucket queue with it, and the first landmark is the first open cell
  instead of the far end of an extra search.
- `geometric`, and `auto` on `voronoi` and `penrose`, keep each grid's cell centres for reuse.
- The heuristic pickers list the heuristics safe on the maze's shape first, and the rest under "May overestimate on".
- `solver::a_star_estimated`, A* with an estimate made for the maze, such as `auto` or `landmarks`.
- Benchmarks of A* with `dijkstra`, `auto` and `landmarks`, and of making `landmarks` ready.
- The Build and Solve forms say when the chosen heuristic may overestimate on the maze's shape.

### Changed

- The Solve form, `report` and `export` use `auto` instead of `dijkstra`. Routes keep their cost and fewer cells are
  visited. Generators still default to `dijkstra`.
- `a-star` and `weighted-a-star` break ties towards the cell furthest along, visiting far fewer cells on open ground.
  Routes keep their cost.

### Fixed

- The docs' list of shapes each heuristic is safe on, now checked by a test: `chebyshev` is safe on 15 shapes and
  `hex` on 8; `hex` is not safe on `triangle`.

## 0.12.0

### Added

- Thirteen sample mazes: triangle, circular, Voronoi, Penrose, Cairo, snub-square and floret-pentagonal mazes, braided
  square, triangle, circular and Voronoi mazes, a braided square one with mud and water (where Dijkstra and BFS take
  different routes), and a large hexagon maze. Eleven of the built-in mazes have more than one route between their
  ends, at least one of each size.
- Seven generators: `houston`, `gradient` (with a Lean setting), `edge-kruskal`, `fractal`, `bsp`, `ant` and
  `drunkards-walk`. All but `ant` and `drunkards-walk` need a square or octagon grid.
- Six solvers: `dijkstra`, `lee`, `iterative-deepening`, `jump-search`, `swarm` and `ant-colony`.
- **View ▸ Thin walls** in the app, and `--thin-walls` for `export`, draw passages as cells grown until they meet and
  walls as lines between them, on every shape. Wall cells are left out, and the lines take the theme's wall
  colour. **View ▸ Wall thickness**, and `--wall-width` for `export`, set how thick the walls are, from 0.5 to 10
  pixels. The app's SVG and GIF exports and saved presets keep both settings.
- Light themes: `parchment`, `mist-blue` and `sage-day` are now light, and `safe-day` and `ink` are new; `ink` is
  meant for printing exports. A new dark theme, `high-contrast`, has near-white passages on near-black walls. With a
  light theme the app's panels and menus are light too, and the best path, keys and rival are shaded darker instead of
  lighter so they still stand out.
- The scheme generator makes light palettes as well as dark ones, in soft colours, sets mud, water and the heatmap's
  ends, and previews terrain and thin walls.
- **File ▸ Export ▸ GIF of the race** writes a race of compared solvers as one GIF, the lanes side by side in the
  order of the Solve list, each taking the same number of steps per frame and holding its route once it finishes.
- **Overlay** on Solve lays the cells another compared solver visited over the chosen solver's, on one maze: cells
  only the first reached take the trail colour, cells only the other reached the route colour, and cells both
  reached the trail's peak colour, with a count of each. **Watch** turns it off.

### Changed

- Opening a maze, from a file, the Library, a sample or by dropping it on the window, switches to the **Solve** tab.
- **More statistics** opens wide enough to show a column for every compared solver, and scrolls only when they do not
  fit on the screen.
- **Generate** in the app no longer waits for picked ends. Without a start it grows from the cell nearest the middle,
  and without a goal the goal is the cell farthest from the start. Only `a-star` needs a goal picked first.
- The menu bar names the maze's file, or `Untitled` until it is saved, and is the one place that says it is unsaved.
  The status row no longer repeats it, and the playback row wraps on a narrow window instead of running off it.
- When the maze has no room for all the **Extra loops** asked for, the app says so in its message row; it used to go
  only to the terminal.
- **File ▸ Library…** on the desktop lists built-in sample mazes under the folder's files, so they are there when the
  app is started from anywhere, such as from Finder.
- Watching a run is several times faster on large mazes. A step now costs only what changed on the route, and the
  maze's picture is kept between frames: panning, zooming and marking cells recolour or move it instead of drawing
  every cell again. Solving on terrain is about a quarter faster.
- The generator and solver lists show what each one does when hovered.
- On a screen narrower than 700 points, such as a phone, the maze takes the full width. The tools sit in a row above
  it, the Build, Solve and Play settings in a sheet below it with their main buttons at the bottom, and **Settings**
  folds the settings away for more room. The hint is one line about taps, and the **Goal** tool sets the goal
  where there is no Shift-click.
- The start, the goal and, in Play, the walker, keys, chaser and rival are drawn as markers over their cells. The start
  is a disc and the goal a target. When a cell is too small to hold its marker, as on a large maze fitted to the
  window, the cell is lit up instead, inside a border that keeps shifting colour, so the ends can be found without
  covering any other cell. Right after a maze is made or an end is picked, a ring closes in on each new end and
  fades.
- While a run is watched, the results table and **More statistics** show `…` for what the run will find, until it
  ends. In a race each solver's numbers show when it arrives.
- Every theme was redrawn in softer colours, easier on the eyes, and retuned to one set of contrast rules, which the
  tests check in both the app and the scheme generator. Passages stand out from walls at least 4.5:1 (the default was 3.1:1), and each theme now has its own
  trail, path and end colours. Every bundled theme sets mud, water and the heatmap's ends.
- `safe-contrast` is now `safe-night`.
- Every maze in `assets/maze/included` is built into the program and listed under **File ▸ Library**: 26 instead
  of 5, in demo, small, medium and large sizes and most cell shapes. They are named for their size, shape, kind and
  grid, such as `medium-hexagon-braided-49x79.maze`, and `assets/maze/README.md` lists each with a start and goal.
  The five mazes over 15,000 open cells stay in `assets/maze`, are not built in, and are left out of the crate.
- **Breaking, for the library:** `maze::Trace` is now a struct of `root`, `head`, `removed` and `shown`. A step holds
  only how a walker's route changed since its last step, not the whole route. Ranks count back from the head for 32
  cells, and older cells share the lowest rank. The `_stream` generators keep a separate route for each source.

### Removed

- The themes `violet-night` and `rose-day`, which were near copies of `twilight-aurora` and `parchment`. Remembered
  settings naming one of them, or `safe-contrast`, open with the default theme, and a look preset naming one keeps
  the current theme.
- The unused scheme files `0.toml` to `3.toml`, `blue`, `green`, `red`, `pale_1`, `reddish_yellow` and
  `white_yellow`.
- Eleven sample mazes that repeated others, including a copy and four near copies of one 41×41 maze.

## 0.11.1

### Changed

- The command line opens the app on a view with data in place: `build`, `solve` and `play` take the shape, size, ends,
  solvers and rules. A maze file is a plain argument, as in `amazeing FILE.maze`.
- `solve` now opens the window; the version without one is `report`. `--end` is `--goal`, and the maze comes before the
  options instead of after `-m`.
- `generate`, `report` and `export` keep only their main options.

### Removed

- The `gui` and `compare` commands, the command aliases, `--show-perimeter`, and the advanced options of `generate`,
  `report` and `export` (masks, sources, heuristics, braid, sparse, mix, GIF of a generation, zoom, frames, heatmap).

## 0.11.0

### Changed

- Adding or removing a compared solver updates the view at once.
- Up to nine solvers can be compared, instead of four.
- A redesigned window. Three tabs (Build, Solve, Play) replace seven; File, Edit and View menus hold file and display
  actions; tools beside the maze say what a click does.
- Generate works again and again without making a new grid, and a new shape or size shows at once.
- The start and goal stay when changing tab.
- Pick a start and a goal before generating.
- **Alternate routes** in Build limits how many routes join start and goal besides the first, from 0 to 10.
- The results on Solve are a short summary; **More statistics** opens every measure in a window.
- Generators use the cells at the edge of the grid and beside a mask. The same seed or code now gives a different maze.
- Racing solvers is now **Compare another** on Solve, with a table of results.
- Shapes, generators and solvers are listed in groups, shapes with pictures.

### Added

- Redo, and an Erase tool for mud and water.

## 0.10.3

### Added

- Shapes `prismatic-pentagonal`, `kisrhombille`, `pythagorean` and `basketweave`.
- A `voronoi` shape of irregular cells, with a layout seed named as in `voronoi-42`.
- A `penrose` shape of thick and thin rhombi that never repeats.

## 0.10.2

### Added

- A `circular` shape: rings of cells around a centre.

## 0.10.1

### Changed

- Animated runs are worked out as they are shown instead of on a background thread or, in the browser, all in advance.

### Added

- Going back through the steps of a paused run.
- Colour schemes `neon-grid`, `lava`, `deep-reef`, `aurora-pop`, `mono-amber` and `safe-contrast`, the last made to
  keep the path and ends apart with red-green colour blindness.
- A **Terrain** setting on the Create tab that gives a share of the generated maze mud and water.
- Generators for square and octagon grids: `binary-tree`, `eller`, `aldous-broder` and `wilson`.
- Generators `growing-forest` (any shape), and `cellular`, `mazectric`, `spiral` and `unicursal` (square and octagon
  grids).
- Solvers `random-mouse`, `pledge`, `chain`, `cul-de-sac-filling`, `blind-alley-filling`, `flood-all-shortest` and
  `fringe-search`.
- Shapes `elongated-triangular`, `trihexagonal`, `snub-square`, `rhombitrihexagonal`, `snub-hexagonal`,
  `truncated-trihexagonal`, `floret-pentagonal`, `deltoidal` and `tetrakis-square`.
- A mix setting for `growing-tree` and `growing-forest`, and a sparse option that shortens dead ends.
- Play modes: a daily maze, codes that share a maze to play, fog, best times, cost-based scoring on mud and water, and
  drawing a grid by hand.
- Keys that unlock the goal, a chaser, and racing a solver on foot.
- A `Topology` interface over the grids, and `name=value` settings after the shape in maze files.
- A `compare` command that averages maze measures, or solver results, over many seeds, as a table or CSV.
- Loops, average corridor length, and the shortest route's share, turns and branches, beside the dead end and junction
  counts.

## 0.10.0

### Removed

- The `create`, `view` and `solve` window commands of 0.9, with their options, prompts and configuration files. The
  app replaces them; `solve` is now a command that needs no window and has different options.
- The macroquad renderer.
- The `iddfs`, `bidirectional-greedy-best-first`, `simulated-annealing-search`, `aldous-broder` and
  `bidirectional-a-start` procedures. The new `bidirectional-a-star` solves only.

### Added

- A desktop app to create, solve, edit and save mazes.
- Seeded generation, and `generate` and `solve` commands that need no window.
- Generators: `kruskal`, `growing-tree`, `hunt-and-kill`, `random-walk`, `loop-erased-walk`, `recursive-division` and
  `sidewinder`.
- Solvers: `dead-end-filling`, `wall-follower`, `left-wall-follower`, `weighted-a-star`, `bidirectional-a-star`,
  `tremaux`, `flood-fill` and `ida-star`.
- An option to braid a maze, removing dead ends.
- Solve statistics, single stepping and heatmaps.
- Race mode and play mode.
- SVG, PNG and GIF export.
- Maze outlines from PNG images.
- Mud and water terrain.
- A browser build.
- Native file dialogs, and remembered window size, folder and theme.
- Presets that carry their mask image and can be exported and imported.
