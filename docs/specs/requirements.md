# Requirements specification

[Specs index](README.md) · [User journeys and stories](user-stories.md)

This document states what amazeing must do (functional requirements) and how well it must do it (non-functional
requirements). It describes version 0.15.3 and the unreleased work listed in the [changelog](../../CHANGELOG.md). The
[app guide](../reference/gui.md), [command line guide](../reference/cli.md) and [algorithms](../reference/algorithms.md) give the full details;
this document names the rules they must keep.

Each requirement has an ID, a priority and a way to check it.

- **Must**: the product is broken without it.
- **Should**: expected, but the product still works without it.
- **May**: a nice extra.

Check: **T** automated test, **M** manual check in the app, **D** checked against the docs.

## 1. Scope

amazeing makes, edits, solves and draws mazes. It is a desktop app (macOS, Windows, Linux), a browser app, a command
line tool and a Rust library.

**Users**

- **Learner**: wants to see how maze and search algorithms behave.
- **Teacher or presenter**: shows algorithms to others, often on a projector or in exported pictures and GIFs.
- **Puzzle maker**: makes mazes to print or share.
- **Developer or researcher**: compares algorithms, scripts the command line or uses the library.

**Out of scope**

- Chasers in Play (removed in 0.12.2).
- Accounts, cloud storage, or any network use.

## 2. Terms

| Term | Meaning |
|---|---|
| Cell | One tile of the grid. It is open (a passage) or blocked (a wall). |
| Shape | The tiling of the grid. Supported shapes are `triangle`, `square`, `rhombus`, `hexagon`, `octagon-square`, `brick`, `cairo`, `herringbone`, `elongated-triangular`, `trihexagonal`, `snub-square`, `rhombitrihexagonal`, `snub-hexagonal`, `truncated-trihexagonal`, `floret-pentagonal`, `deltoidal`, `tetrakis-square`, `circular`, `prismatic-pentagonal`, `kisrhombille`, `pythagorean`, `basketweave`, `voronoi`, `penrose` and `ammann-beenker`. |
| Generator | An algorithm that opens cells to make a maze. |
| Solver | An algorithm that finds a route from the start to the goal. |
| Heuristic | An estimate of the distance left, used by some solvers and generators. |
| Terrain | Mud (cost 5) and water (cost 10) on open cells. Plain cells cost 1. |
| Run | A generation or solve shown step by step. |
| Race | Several solvers run side by side on the same maze. |
| Preset | Saved settings, with the mask image, that can be shared as one file. |

## 3. Functional requirements

### 3.1 Maze model and files

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-MOD-1 | A maze is a grid of cells. Walls are blocked cells, not edges between cells. | Must | T |
| FR-MOD-2 | The app supports every shape listed in the [command line guide](../reference/cli.md#maze-files): `triangle`, `square`, `rhombus`, `hexagon`, `octagon-square`, `brick`, `cairo`, `herringbone`, `elongated-triangular`, `trihexagonal`, `snub-square`, `rhombitrihexagonal`, `snub-hexagonal`, `truncated-trihexagonal`, `floret-pentagonal`, `deltoidal`, `tetrakis-square`, `circular`, `prismatic-pentagonal`, `kisrhombille`, `pythagorean`, `basketweave`, `voronoi`, `penrose` and `ammann-beenker`. | Must | T |
| FR-MOD-3 | Each cell's neighbours depend on the grid's shape. | Must | T |
| FR-MOD-4 | A maze is saved as a plain text file. Its first line names the shape; `name=value` settings may follow. | Must | T |
| FR-MOD-5 | Files without terrain load and save exactly as before terrain existed. | Must | T |
| FR-MOD-6 | Terrain is stored as `2` (mud) and `3` (water). Blocking a cell removes its terrain. | Must | T |
| FR-MOD-7 | Built-in sample mazes are part of the program and listed in **File ▸ Library…**, however the app is started. | Should | M |
| FR-MOD-8 | Files, maze codes and presets that name `octagon`, a shape through 0.14, open as `square`. | Should | T |
| FR-MOD-9 | Square, hexagon and triangle grids may wrap: `wrap=horizontal` joins the left and right edges (a cylinder), `wrap=both` all four (a torus). Neighbours cross the joined edges; a flat grid keeps its neighbours in the same order, so seeds keep their mazes. A file whose `wrap=` is unknown or does not fit its shape and size opens flat. | Should | T |
| FR-MOD-10 | Flat square and hexagon grids may weave: a bridge cell carries one straight passage over, and a tunnel under it joins the cells on two other, opposite sides as one step. On hexagons a wall parts each end of the tunnel from the cells beside the bridge. Every step a solver, player or effect takes goes through tunnels, never from a bridge into its tunnel. A bridge stands while its cell is open. The maze file keeps bridges as `weave=row,col` plus the tunnel's way (`a` or `d` on squares; `a`, `r` or `l` on hexagons), split by `/`; old files open unchanged, and bridges that do not fit are left out. | Should | T |
| FR-MOD-11 | Flat square and hexagon grids may have 2 to 8 floors: equal mazes stacked top to bottom in one grid, split by a row outside the maze. A stair joins a cell to the cell at the same place on the next floor as one step, while both are open; every step a solver, player or effect takes goes up and down stairs. The maze file keeps `floors=N` and `stairs=row,col` split by `/`; old files open unchanged, and floors or stairs that do not fit count as one floor or are left out. | Could | T |
| FR-MOD-12 | `penrose` and `ammann-beenker` use deterministic finite patches of non-repeating tilings. Their cells are neighbors across shared tile edges, and their shape ids are preserved in maze files and codes. | Must | T, M |

### 3.2 Building mazes

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-GEN-1 | The user picks a shape and a size of 1 to 500 rows and columns in the app (1 to 1000 on the command line). A blank grid shows at once. The grid shown at start fills the canvas, and again whenever the canvas changes size, until the user picks, draws, zooms or changes a setting of the grid; no other maze is resized. **Fill the canvas**, beside **Size**, in the arrow after **Fit** or with `F` on Build, lays any shape but the circle out to the canvas's proportions, keeping about as many cells: a blank grid stays blank, a maze made on Build becomes a new one at once, and hand drawing is lost only after asking. | Must | T |
| FR-GEN-2 | The user picks a generator from a grouped list. Generators that cannot work on the grid are greyed out, with the reason. | Must | M |
| FR-GEN-3 | The same shape, size, mask, starts, settings and seed always give the same maze, from one version to the next unless the changelog names the change under **Seeds**; golden hashes of each generator on each shape guard it. | Must | T |
| FR-GEN-4 | **Seed** shows the number behind the last maze. **Keep** reuses it. | Must | T |
| FR-GEN-5 | Without a start, the maze grows from the cell nearest the middle. Without a goal, the goal is the cell farthest from the start. | Must | T |
| FR-GEN-6 | Generators that head for a goal (`a-star`) ask for one first. | Must | T |
| FR-GEN-7 | Several starts may be picked; the maze grows from all of them. | Should | T |
| FR-GEN-8 | **Alternate routes** (0 to 10) limits the routes between the ends besides the first. 0 leaves exactly one, or sets no limit with extra loops or braid. A limit holds with extra loops and braid, which then add loops only off the routes and say when that leaves fewer than asked. | Should | T |
| FR-GEN-9 | Build shows shape, size, method with its settings, and difficulty on top. Wrap, floors and symmetry, the seed, routes and loops, and the ground are in groups that fold, each with what has changed in its heading; a changed group starts open and offers **Defaults** to reset it. | Should | M |
| FR-GEN-10 | A generator that takes a heuristic shows the heuristic picker directly under **Method**. Only heuristics that keep seeds repeatable are offered. | Should | M |
| FR-GEN-11 | **Generate** shows the result at once; **Watch** shows it being built. | Must | M |
| FR-GEN-12 | An outline image (PNG) can shape the maze: dark pixels are inside. | May | T |
| FR-GEN-13 | A maze made from a plain grid has a **maze code**: shape, size and method, then the seed, the starts, a picked goal and the options that differ from their defaults, split by `;`. Making a maze from its code gives the same maze. A typed code that cannot be read says why and changes nothing. | Should | T |
| FR-GEN-14 | While a build is watched, playing or paused, its settings lock: the Build form, **Generate**, presets, opening a maze or code, and the drawing tools are disabled, with the reason, until the build ends or **Reset**. A build drawn with **Generate** never locks them. | Should | T |
| FR-GEN-15 | The app shows shapes, generators, solvers and heuristics by title (`Octagon Square`, `A Star`, `BFS`, `IDA Star`); the CLI, maze codes, presets and file names keep the ids. | Should | T |
| FR-GEN-16 | A **Labyrinths** group offers historic labyrinths, each one path with no junctions from the edge to the centre: `classical` (square and circular grids), `chartres` (circular grids, 26 rings or more) and `roman` (square grids). Each says which shape and least size it needs when greyed out. A start off the path is joined to it by a short spur. | Should | T |
| FR-GEN-17 | **Difficulty** (Any, Easy, Medium, Hard, Expert) tries up to 32 seeds for a maze of that level from the start to the goal or farthest cell, keeps the closest with a notice when none reaches it, and puts the seed found in **Seed** and the maze code. It is off while **Keep** is ticked, and kept in presets. | Should | T |
| FR-GEN-18 | **Wrap** (None, Cylinder, Torus) on Build, enabled for square, hexagon and triangle grids, makes the new grid wrapped, refuses sizes that cannot wrap (fewer than 4 columns; on a torus fewer than 4 rows or not a whole row pattern) with a message, and goes into the maze code (`wrap=`) and presets. Generators that need a flat grid are greyed out with the reason. Each passage across a joined edge is marked on both edges in a colour of its own, on screen and in exports. | Should | T |
| FR-GEN-19 | **Weave** (0–100%) in Routes and loops, enabled for flat square and hexagon grids, lays tunnels under about that share of the places where one fits, after any generator and before loops, braid and sparse. A maze without loops keeps none, nothing is cut apart, sources and the goal stay, and 0 leaves seeds' mazes unchanged. It goes into the maze code (`weave=`) and presets. | Should | T |
| FR-GEN-20 | **Floors** (1–8) and **Stairs per floor** (1–20) in Wrap, floors, symmetry stack new grids; each floor is carved from a source of its own, then stairs are laid after weave and before routes, loops, braid, sparse and terrain, which keep them. One stair per floor keeps a maze without loops without them; one floor draws nothing extra, so seeds keep their mazes. Generators that need a plain grid or a goal are refused. Both go into the maze code (`floors=`, `stairs=`) and presets. | Could | T |
| FR-GEN-21 | Build's **Outline** also offers built-in shapes (heart, star, circle) and typed text (up to 24 letters, bundled font, joined along their foot so they stay one maze), drawn at the grid's proportions and cut through the same path as an image, on flat grids of one floor. Presets keep it; the maze code keeps it as `outline=` or `text=`; `generate` and `build` take `--outline` and `--text`. Country outlines are left to PNG images. | Could | T |
| FR-GEN-22 | **Copy link** in the maze code box copies a link to the browser version with the shown maze's code after `#code=` (escaped where needed): this page in the browser, the published app on the desktop. The link also carries the chosen solver (`&solve=`) and the built-in theme (`&theme=`). Opening such a link makes that maze, picks the solver and shows the theme without saving it as the user's; missing or unknown names are ignored; a code that does not read opens in the code box with the reason. The button is off while the code is being edited, when the maze has no code, and for links over 2000 characters, each with its reason on hover. | Should | T |
| FR-GEN-23 | **Symmetry** (None, Mirrored, Half turn) in Wrap, floors, symmetry, enabled for whole, flat grids of one floor without weave, makes one half with any generator that fits it, runs routes, loops, braid, sparse and terrain on it, copies it across a middle line of wall and opens one doorway. Every shape but Voronoi can do at least one; the other is greyed with the reason. Cells at the edge without a match are left out, also of the blank grid shown. The halves match cell by cell; a maze without loops keeps none; picked ends stay open; without picks the start and goal are on different halves. A half turn of a square grid with an even number of rows and columns, a grid too small for two matching halves, a half too small for the generator, and an end on the middle line away from the doorway are refused with the reason. **Watch** shows both halves growing. None draws nothing extra, so seeds keep their mazes. It goes into the maze code (`symmetry=`) and presets. | Could | T |
| FR-GEN-24 | `origin-shift` starts from a `binary-tree` maze and moves its root ten times for each room, each move opening one passage and closing another. **Watch** shows both in one step. | Could | T |

### 3.3 Drawing and editing

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-EDT-1 | On Build, the tools **Open**, **Wall**, **Mud**, **Water** and **Erase** paint cells by click or drag. | Must | T |
| FR-EDT-2 | **Start** and **Goal** pick the ends on Build and Solve; Snake and Mouse start where the maze says (FR-SNK-1, FR-MMS-4). `Shift`+click with **Start** sets the goal. | Must | T |
| FR-EDT-3 | Each tool has a key: `S`, `G`, `O`, `W`, `M`, `A`, `E`. | Should | T |
| FR-EDT-4 | **Undo** and **Redo** go through strokes one at a time. | Must | T |
| FR-EDT-5 | A start or goal that is walled over is removed. | Must | T |
| FR-EDT-6 | Changing the shape or size while unsaved drawing is shown asks before replacing it. | Must | T |
| FR-EDT-7 | The tools show as two groups: ends (**Start**, **Goal**), then drawing tools, which fold behind one button where the row lacks room. Only the chosen tool is lit, and each shows a dot in the colour it paints. | Should | M |

### 3.4 Solving

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-SOL-1 | The user picks a solver from a grouped list of every solver in [Algorithms](../reference/algorithms.md#solvers). | Must | T |
| FR-SOL-2 | Entering **Solve** shows no route. **Solve** shows it at once; from then on it follows the ends and later changes to the settings until the tab is left. | Must | T |
| FR-SOL-3 | Solvers that use a heuristic show a heuristic picker. It lists the heuristics safe on the shape first and warns when the chosen one may overestimate. On a woven grid, or one with stairs, only `dijkstra`, `auto`, `geometric` and `landmarks` count as safe; `auto` and `geometric` count steps there. On a wrapped square grid `manhattan` and `euclidean` go the shorter way round and are safe too, and `auto` is `manhattan`. | Must | T |
| FR-SOL-4 | The default heuristic is `auto`, the strongest safe estimate for the shape. | Should | T |
| FR-SOL-5 | Solvers that weigh terrain (`a-star`, `dijkstra`, `weighted-a-star`, `bidirectional-a-star`, `ida-star`, `fringe-search`, `jump-search`) find the cheapest route over mud and water. | Must | T |
| FR-SOL-6 | Ends can be dragged with `F` (start) and `Shift`+`F` (goal). | May | T |
| FR-SOL-7 | The results show route length, cells visited and solve time. **More statistics** adds cost, shares, turns, branches and maze measures. | Must | T |
| FR-SOL-8 | **Show every path** draws all routes that do not repeat a cell, up to **Path limit**, and says when it stopped early. | May | T |
| FR-SOL-9 | **Heatmap** colours cells by the order they were reached or by their distance from the start. | Should | T |
| FR-SOL-10 | `ida-star` gives up after 100,000 steps instead of running on. | Should | T |
| FR-SOL-11 | Once a made maze has both ends, the status row shows the walk's difficulty, 0 to 100 and Easy, Medium, Hard or Expert, from branching off a shortest route, dead-end depth, the share of cells off the route, size and turns. A corridor or labyrinth walked end to end is Easy. | Should | T |
| FR-SOL-12 | With **Show landmarks getting ready** ticked (off by default, saved in presets), a watched solve or race lane using `landmarks` first shows its landmarks getting ready: each landmark picked in turn, then the maze measured outwards from it in at most 30 bands, while the status row shows **landmark** *k/n*. These steps are no steps of the search: the step count, a race's fairness and the command line's counts leave them out. | Should | T |
| FR-SOL-13 | The **Solve** tab is enabled for a made maze; on a blank grid or while a build is watched it is greyed out and says why, and a maze lost while it is open goes back to **Build**. | Should | T |

### 3.5 Comparing solvers

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-CMP-1 | Up to nine solvers can be compared on the same maze. | Must | T |
| FR-CMP-2 | Compared solvers show in lanes laid out to make each maze as large as possible. | Should | T |
| FR-CMP-3 | **Watch** races them, each taking the same number of steps. The table shows the finishing place. | Must | T |
| FR-CMP-4 | Each solver has its own heuristic, so one solver can race itself. Lanes are named with the heuristic, as in `a-star (landmarks)`. | Should | T |
| FR-CMP-5 | **Overlay** lays one solver's visited cells over another's on one maze, with a legend and counts. | May | T |

### 3.6 Playback and effects

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-PLY-1 | **Pause/Resume** (`Space`), **Back** (`,`), **Step** (`.`), **Reset** (`R`) and a speed slider control a run; Back and Step work only while it is paused, in every mode. | Must | T |
| FR-PLY-2 | Pausing holds the run and its trail. Active cell transitions finish. Step and Back animate the affected cells. Effects that move (ripples, Pop, fades, Flow, Beacon, Frontier's breathing) finish or go on while paused; for 12 seconds the paused newest cell keeps starting ripples, popping and breathing the torch; then a paused app with nothing moving draws no new frames. | Must | T |
| FR-PLY-3 | Effects around the newest cell: **Torch** and **Ripple**, a soft ring that spreads slowly over 3 seconds, at most one a second, shades and tints faintly, and nudges cells where motion is allowed and cells are large enough. On a wrapped grid both, and the burst at the goal, go on over the joined edges; in GIFs too, which draw no burst. | Should | T |
| FR-PLY-4 | Effects along the run: **Cell transitions** (smoothly blend each changed cell from its current colour to its new colour during watched builds, solves and races), **Trail** (2 s, easing out), **Pop** (0.6 s, overshooting at most 6 %), **Reveal**, **Flow**, **Frontier** (a breathing inset door lighter or darker than the visited cells), **Backtrack**, and **Beacon**, a two-ring halo around the start, strongest beside it, and the goal, strongest on the outer ring. Trail and Pop get shorter and gentler on fast runs. In a watched build Cell transitions bring the colour in from the side a cell is carved from, except in Calm. Reveal and Torch together keep walls and passages apart, and the newest cell stands out from both, in every theme. A build draws neither Reveal, Frontier nor Beacon, and the Build tab does not list them. | Should | T |
| FR-PLY-5 | The **Calm** mode keeps only effects that change colours and turns off those that move; Beacon and Frontier hold still in it. No effect brightens a cell more than three times a second. | Should | T |
| FR-PLY-6 | **Strength** (0.5 to 2.0) scales the effects. Cell transitions take `clamp(150 × (100 / steps_per_second)^(1/4), 50, 400) × Strength` ms. Changing speed or Strength preserves the progress of each active fade. Effects look the same at any shape, size and zoom. | Should | T |
| FR-PLY-7 | After a watched build or solve, its effects fade out over one second, however short the run. After a watched build the cells also turn from the build's colours to the finished maze's over that second, effects that follow the build's cells (**Reveal**, **Backtrack**) fade with the rest instead of switching off, no band crosses the maze, and with **Flow** one wave floods the new maze outward from the start over that second. **Flow** runs along the route from start to goal at the run's speed for as long as the route shows; with **Ripple** it waits for the burst from the goal. | Should | T |
| FR-PLY-8 | Effects, including Cell transitions, are off at each launch. Presets without `cell-transitions` leave it off; in the web app, a browser that asks for reduced motion starts the mode at **Calm**, still with every effect off. | Should | T |
| FR-PLY-9 | Effect modes enable controls: **None** (none), **Calm** (the light and colour-only effects including Cell transitions, switched on), **All** (all, switched on) and **Custom** (all, as set); a disabled control is off, changing a control by hand switches to **Custom**, and an **All** box switches every enabled effect. | Should | T |

### 3.7 Display and themes

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-VIS-1 | One settings panel shows the open tab's settings, the view's (theme, effects, walls, heatmap and app icon) or the video's. `B` or its button closes it to give the maze the room, and opens it; **View** or `V` swaps the view's settings in. With room for both, the view's have a panel of their own. It starts open and the app remembers how it was left. | Must | T |
| FR-VIS-2 | The theme grid shows each theme as a named card with a small maze in its colours, in category groups (Night, Single Hue, High Contrast, E Ink, Light, and Custom for a loaded file), one group open at a time. | Should | M |
| FR-VIS-3 | **Colours…** lists every colour of the chosen theme with a swatch, a name and what it paints. | Should | T |
| FR-VIS-4 | The whole window takes its colours from the theme. | Should | M |
| FR-VIS-5 | `--colors` loads a custom scheme file, offered as the theme `custom`. | Should | T |
| FR-VIS-6 | **Perimeter** draws the border; **Thin walls** draws walls as lines, 0.5 to 10 pixels thick, and stay open where a passage crosses a wrapped grid's joined edge. | Should | T |
| FR-VIS-16 | **Walls only** is a view choice for the same cell maze. Open cell interiors show a very dim tint of their current terrain, heatmap or run colour over the background; blocked and void cells use the background. A closed-neighbour or outer boundary uses the owning passage cell's full colour, while connected open neighbours share no wall. A cell with no closed boundary has no wall stroke. Switching views does not change the maze or editing history. | Should | T |
| FR-VIS-17 | A blank grid awaiting generation shows faint outlines of its blocked units in **Walls only**; the outlines disappear after generation or drawing by hand. **Walls only** and **Thin walls** are mutually exclusive; their shared thickness control applies to both. Presets remember the choice, and SVG, PNG and solve/generation GIF exports follow it. | Should | T |
| FR-VIS-13 | **Seam marks**, on by default and enabled only for a wrapped grid, shows or hides a short coloured bar across the edge on both sides of each passage that crosses a joined edge, one colour per passage, so its two ends match. Presets keep it; exported SVG, PNG and solve GIFs follow it. | Should | T |
| FR-VIS-14 | A bridge's sides that face its tunnel are closed: by wall lines with thin walls, by two rails across the bridge tile with block walls; the walls beside a hexagon bridge are drawn the same way; on screen and in SVG, PNG and GIF exports. A watched build shows bridges once the maze is done. | Should | T |
| FR-VIS-15 | Both ends of each stair carry a triangle in a colour of its own, pointing toward the floor it leads to, in the window and SVG, PNG and GIF exports. View ▸ **Floors** shows all floors or one, fitted to the canvas, with the open cells of the floor below it faint over it; `Page Up`/`Page Down` step through them, and play follows the player. | Could | T |
| FR-VIS-7 | **Fit** or `0` fits the maze to the window. Drag pans; scroll or pinch zooms. | Must | M |
| FR-VIS-8 | One top bar holds **File**, **Edit**, the maze's name, the tabs, the tools, **Maze code**, **View**, **Fit** and **More** in one row, on the same background as the maze. What a window has no room for folds away, least used first, and stays within reach under **More**, **Menu** or an arrow. **View** stays pressed while the panel is open. | Should | T |
| FR-VIS-9 | One bottom bar holds the main buttons, playback, the status and the recorder in one row, or in an upright window in rows with the tabs. The status shows maze facts, run facts and the cell under the pointer; the least useful pieces give way when space is short, with a count of those left out. A click, tap or `Enter` on it lists every piece, to read and to copy, except while recording. | Should | T |
| FR-VIS-10 | Mud and water stay visible under a run's marks (visited cells, frontier, route, heatmap), which mix in part of the ground's colour, in the app and in exported pictures, GIFs and videos. | Should | T |
| FR-VIS-11 | 21 built-in themes in five groups: 6 Night, 8 Single Hue, 3 High Contrast, 2 E Ink and 2 Light; no two look almost alike in a solved maze, a search, the heatmap or the snake game; the window follows a light theme with light panels. | Should | T |
| FR-VIS-12 | Single-hue built-in themes: `grayscale` and red, green, blue, yellow, cyan, purple and pink `-biased`. Each uses shades of one hue only and passes the same contrast rules as the built-in themes. | May | M |
| FR-VIS-18 | While the app is open its icon takes the theme's colours and the shape of the maze's cells, 0.3 s after they last changed, on macOS, Windows, X11 and in a browser tab; shapes too fine for an icon show hexagons. **View ▸ App icon** can fix it to the usual icon, and the choice is kept. | May | T |
| FR-VIS-19 | In an upright window the tabs, the main buttons and **Settings** are at the bottom, and playback takes the main buttons' place during a run without moving the maze. The settings come up over the maze to two heights; at the lower one the whole maze stays in sight above them, undimmed and working. | Must | T |
| FR-VIS-20 | **Focus** hides everything but the maze and one bar with the main buttons, playback, the status and the recorder. A key, a button and `Esc` bring back the same panels, zoom and pan. It is off at each launch and locked while recording. | Should | T |

### 3.8 Files, export and presets

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-FIL-1 | **Open…**, **Library…** and dropping a file open a maze, on the **Solve** tab; on **Mouse** they stay there when the mouse can run the maze. | Must | M |
| FR-FIL-2 | **Save** and **Save as…** write the maze. Overwriting another existing file needs a second press. | Must | T |
| FR-FIL-3 | Opening another maze or closing the window asks before discarding unsaved changes. | Must | T |
| FR-FIL-4 | Export SVG (with route and heatmap), GIF of the solve, GIF of a race, GIF of the generation, and PNG of the view. | Must | T |
| FR-FIL-5 | GIFs draw the colour effects, Frontier and Backtrack included, leave out Pop and Cell transitions, and are the same every time for the same maze and settings. | Should | T |
| FR-FIL-6 | Presets save and load all settings, including the mask image; they export and import as one file. | Should | T |
| FR-FIL-7 | Window size, library folder, theme and panel state are kept in `settings.toml` (local storage in a browser). A theme that came with a link is not kept (FR-GEN-22). | Should | T |
| FR-FIL-8 | With **Record** on, **Watch** records the run as an MP4 for YouTube: from a lead-in pause before it to an end pause after it, then offers to save it under a name made from the run. **Stop** saves early, **Abort** discards; pan, zoom, Fit, the settings panel and the video settings are locked while recording. | Should | M |
| FR-FIL-9 | The video settings show while the recorder is on: size (720p to 4K, or the canvas), quality, frame rate, frame shape, area (maze or canvas), margin and both pauses. With the recorder on, **Fit** keeps the margin around the maze; with it off, the maze fills the canvas. | Should | T |
| FR-FIL-10 | Maze files, maze codes and presets written by every released version open, and make the same maze or picture as before; fixtures of each format and a golden hash guard it, and a change to them is named in the changelog. Files from 0.7 and before, which name the outline on a line before the shape, open too. Presets naming removed effects are refused by name. | Should | T |
| FR-FIL-11 | Micromouse text maps open as square mazes with the start and goal picked; **Save as…** and `export` write a flat square maze laid out in rooms as one, adding missing outer walls. Reading a written map gives the same map; a ragged, cut or unclosed map is refused with its line. | Could | T |
| FR-FIL-12 | **Printable sheet…** writes a PDF, the same as `generate` does for the same settings (FR-CLI-11): the maze shown, drawn ones included, or a set of up to 500 new mazes from the Build settings, one seed each, fewer when they are large. A maze without a maze code prints without one. Writing leaves the window usable, in the browser too. | Should | T |

### 3.9 Command line

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-CLI-1 | `amazeing [MAZE]` opens the app, optionally on a maze. | Must | T |
| FR-CLI-2 | `build` and `solve` open the app with their form filled in. | Must | T |
| FR-CLI-3 | `generate` writes a maze file and prints its seed. | Must | T |
| FR-CLI-4 | `report` solves a maze and prints its statistics. | Must | T |
| FR-CLI-5 | `export` draws SVG, PNG or GIF, or writes a micromouse map (FR-FIL-11), chosen by the output's extension, with optional thin walls, walls only or effects; `--wall-width` applies to either wall view. A wrapped maze's seam marks are drawn unless `--no-seam-marks`. | Must | T |
| FR-CLI-6 | Every command exits non-zero with a message for an invalid argument, an unreadable file, a closed cell, no route, or an output that is the maze itself. | Must | T |
| FR-CLI-7 | Shell completions can be generated. | May | D |
| FR-CLI-8 | `report` prints the difficulty; `generate --difficulty LEVEL` seeks a maze of that level and prints its seed and difficulty. | Should | T |
| FR-CLI-9 | `build --wrap` and `generate --wrap` (`none`, `horizontal`, `both`) make a wrapped grid; `generate` refuses a shape or size that cannot wrap, and a generator that needs a flat grid, with the reason. | Should | T |
| FR-CLI-10 | `build --weave` and `generate --weave` (0–100) lay tunnels; `generate` refuses a weave on a grid that is not a flat square or hexagon one, with the reason. | Should | T |
| FR-CLI-11 | A `.pdf` output of `export` or `generate` is a printable sheet: `--paper` (A4, Letter), `--per-page COLSxROWS` (1–6 each) and `--solution` (route pages after the mazes); `generate --count N` makes N mazes, one seed each, each with its maze code as text and QR that opens the same maze in the window. Sheet options and `--count` above 1 are refused for other outputs, and `--solution` without ends. | Should | T |
| FR-CLI-12 | `build --floors/--stairs` and `generate --floors/--stairs` stack floors; `generate` refuses floors on a grid that cannot have them, or with a generator that cannot carve them, with the reason. | Could | T |
| FR-CLI-13 | `list shapes|generators|solvers|themes` prints each with its group and description (from the catalog), `--json` as an array; `report --json` prints every figure as one object; `-q`/`--quiet` leaves out notes and the seed lines; refusals exit with 2 and success with 0, as `docs/reference/cli.md` lists. | Could | T |
| FR-CLI-14 | `build --symmetry` and `generate --symmetry` (`none`, `mirrored`, `half-turn`) make symmetric mazes; `generate` refuses a grid, size or generator that cannot be symmetric, with the reason. | Could | T |

### 3.10 Browser version

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-WEB-1 | The app builds for the browser and runs without a server beyond static files. | Must | M |
| FR-WEB-2 | Saving and exporting download the file. | Must | M |
| FR-WEB-3 | **Library…** lists the built-in samples; **File ▸ Open…** and dropping a file open it, first asking when unsaved work would be lost. | Should | M |
| FR-WEB-4 | Presets and mask paths are not offered. | Should | M |
| FR-WEB-5 | While settings lie over the maze, the browser's Back closes them and stays on the page. | Should | T |
| FR-WEB-6 | **Focus** has the browser's full screen where the browser allows it, and ends with it. | Could | M |
| FR-WEB-7 | Nothing to read or press lies under a notch or a home bar. | Must | T |
| FR-WEB-8 | A phone or desktop can install the page and run it without the browser's bars. | Could | M |
| FR-WEB-9 | While the app loads, the page shows its icon and how far it has come; when it cannot start, it says why. | Should | M |

### 3.11 Play

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-PLY-12 | On Solve, **Play**, in the row with Solve and Watch, starts a walk from the start to the goal of a made maze; it is off, saying why, for a blank grid, a running build or solve, or missing ends. | Should | T |
| FR-PLY-13 | Arrows and `W` `A` `S` `D` step to the open neighbour nearest their direction, two held keys between them; a click or tap on a neighbour steps there, on every shape. On a phone a one-finger swipe steps toward its direction once per cell it crosses (at least 24 points) and does not pan; two fingers still pan and zoom. Walls and the edge do not move the player; on a wrapped grid a step over a joined edge goes to the far side, in the direction pressed. | Should | T |
| FR-PLY-14 | **Hint** shows the next cell of a shortest route from the player's cell and counts 5 moves; **Fog** hides all but the visited cells, their neighbours and the goal. | Should | T |
| FR-PLY-15 | The panel shows time, moves, shortest route, hints and score (shortest over moves plus hint cost). Reaching the goal stops the clock. | Should | T |
| FR-PLY-16 | The best result of a maze with a maze code (higher score, then less time) is kept between runs. | Could | T |
| FR-PLY-17 | Play never changes the maze, its ends or its saved state; it ends when the maze, goal or tab changes. | Must | T |
| FR-PLY-10 | **Keep changing** (`C`), off at first, opens one passage and closes another 1–30 times a second (default 5) while playing, always leaving one way between any two rooms. The player's cell, the start and the goal stay open; a hint shown and the steps left follow. The changes are made to a copy: the maze itself, its file, code, exports and statistics stay as they are, and it is shown again on **Again** and when play ends. A maze that has changed has no score and keeps no best. | Could | T |
| FR-PLY-11 | **Keep changing** needs a flat square maze of one floor laid out in rooms, unmasked and not woven, without loops and in one piece; on any other it is off and says why. | Could | T |

### 3.12 Snake

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-SNK-1 | A **Snake** tab, after Build and Solve, is enabled for a made maze; on a blank grid or while drawing it says why. It puts a snake of 3 cells on the start (or the first open cell) and hides the start and goal pins. | Should | T |
| FR-SNK-2 | A click or tap on an open cell, **Random food** or `F` drops food, at most 10 at a time; a cell that is a wall, taken by the snake or already food is refused with a message. Random food lands only where the snake can reach. **Keep dropping food** drops one every 0.5–30 seconds (default 2) up to a chosen count (default 5) while the snake runs. | Should | T |
| FR-SNK-3 | The snake waits until **Start**. Then it walks at the speed slider's steps a second (default 5) to the nearest food by the chosen solver, with its heuristic when it takes one, eats it and grows by one cell up to **Longest** (3–200). Food it cannot reach is shown faded and counted as out of reach. | Should | T |
| FR-SNK-4 | **Stop** ends the food: no clicks, Random food or Keep dropping until Start again. The snake walks on until it has eaten all food it can reach, then stays. | Should | T |
| FR-SNK-5 | **Show the next path** and **Show all paths** draw the way to the next food and on through the rest, nearest first, in the path colour, each later leg a little fainter. | Should | T |
| FR-SNK-6 | Pause (`Space`) works on a started snake, **Back** (`,`) and **Step** (`.`) only while it is paused; **Reset** (`R`) puts a new snake down that waits for Start. **Clear food** (`Esc`) takes all food away. Leaving the tab pauses the snake. | Should | T |
| FR-SNK-7 | Each theme has a snake head, body, tail and food colour; the head is its own colour, and behind it the body fades smoothly from the body colour to the tail colour. The snake is drawn as one rounded body that glides between cells while it runs (inside one outline, about 0.92 of a cell wide behind the head and narrowing to about half a cell at the tail, with a wider head whose eyes face its way), moving a whole cell at once for Step, Back and jumps across a wrapped edge or shortcut; food is drawn as round, shiny pieces a little wider than a cell (about 1.12 with their outline), faded when out of reach. Where cells are too small for a head, a ring with a point marks it. Open ground is a little dimmer on this tab. | Should | T |
| FR-SNK-8 | **Torch** and **Trail** follow the head, and **Ripple** starts from the food the snake is going for, on a step it takes; Cell transitions, Pop and Flow are not offered and the heatmap is hidden. Trail uses the snake's colours and never recolours the head. | Could | T |
| FR-SNK-9 | Generating, opening or making a new maze resets the snake, its food, history and timers completely; the tab's settings stay. | Must | T |
| FR-SNK-10 | With **Record** on, Start begins the recording and the lead-in holds the snake. After Stop, once the last reachable food is eaten, the end pause passes and the video is offered as `snake <solver> <shape> <rows>x<cols>`. | Should | T |
| FR-SNK-11 | **Keep changing** (`C`), off at first, changes the maze on Snake as FR-PLY-10 and FR-PLY-11 say, at the same rate setting, all the time: before Start, while the snake waits for food and after Stop; only a pause or another tab holds it. The cells under the snake and its food stay open. The snake plans its way again when a cell of it closes. Step makes the changes a step's time owes; Back undoes those since the step. Reset, a new maze and leaving the tab give the user's maze back; coming back to a changed maze starts a new snake. The setting stays. | Could | T |

### 3.13 Mouse

| ID | Requirement | Priority | Check |
|---|---|---|---|
| FR-MMS-1 | A **Mouse** tab, after Snake, puts a mouse on the start of a flat square maze laid out in rooms; for any other the canvas is blank, and it says why and offers a map or a contest maze; the grid or maze of the other tabs is kept and shows again there. It opens on any maze, except while a build is watched. | Should | T |
| FR-MMS-2 | The mouse knows the maze's size and the goal, and sees the walls left, right and ahead of it only; it never goes through a side it has not seen. A step is a move to the next room or a quarter turn. | Must | T |
| FR-MMS-3 | On **Start** it explores to the goal, goes back to the start, and runs the shortest route through the sides it has seen, with the fewest turns of those as short. With **Auto** it explores on after the goal until no unseen wall could make the route shorter, so that is the shortest route of the maze. Where no goal can be reached it says so and stays. | Must | T |
| FR-MMS-4 | The start and goals are those the map marks, or the bottom left room and the middle ones. Their rooms are coloured as start and goal; the pins of Solve are hidden. | Must | T |
| FR-MMS-5 | **Only what the mouse knows** draws unseen sides of rooms in a colour of their own; **Best route so far** draws the shortest route known; rooms visited are marked. Moves and turns of each part and rooms visited are counted. | Should | T |
| FR-MMS-6 | Pause, Back, Step, Reset and the speed slider (default 20 steps a second) work as on Snake (FR-SNK-6); **Stop** ends the run. A new maze resets the mouse; the tab's settings stay. | Should | T |
| FR-MMS-7 | **New** makes a contest maze of 16 × 16 or 32 × 32 rooms, the same for a seed, that keeps every contest rule: all rooms reached, three walls at the start, one way into the goal, a goal of two by two rooms open inside, a wall at every other post, and no way to the goal by following a wall. | Should | T |
| FR-MMS-8 | **Contest rules** says which of those the maze shown keeps. | Could | T |
| FR-MMS-9 | On the desktop, **Maps** lists the micromouse maps of a folder and of the folders in it, narrowed by name; the folder is picked in a dialog and remembered. Nothing is fetched from the network. | Should | T |
| FR-MMS-10 | With **Record** on, Start begins the recording and it ends after the run, however that ends; the video is offered as `mouse <way> <rows>x<cols>`, in rooms, the way being `auto` or a solver's name. | Should | T |
| FR-MMS-11 | **Explore with** picks how it explores: **Auto** (default, first in the list: `flood-fill` that explores on, FR-MMS-3), `flood-fill`, `tremaux`, `wall-follower`, `left-wall-follower` or `random-mouse`, the same walk each time in the same maze. Another one puts a new mouse on the start; a new maze keeps the way picked, and the app starts on **Auto**. A wall follower that comes to a room the way it came before stops and says it goes in circles; `random-mouse` gives up after 100 moves for each room. Once the run is done, the moves of the maze's shortest route show beside its own. | Should | T |
| FR-MMS-12 | Effects follow the mouse: **Torch**, **Ripple** from the rooms it comes to, and **Trail**, in the colour of its tail, over every room and opening it went through, whatever the speed; a step back takes its trail away. **Reveal** marks each wall and opening the mouse has just learned, never one it has not seen; it is a setting of its own, which presets leave alone. What a search needs (Cell transitions, Pop, Flow, Frontier, Backtrack, Beacon, the heatmap) is not offered. | Could | T |
| FR-MMS-13 | **Text** shows the map's text on the same grid instead of the maze: the file's own characters while the maze has the walls it was opened with, else those it would be saved as. With **Only what the mouse knows**, unseen walls are left out. Switching changes neither the run nor the zoom; the choice is remembered (default **Maze**) and locked while recording. | Could | T |
| FR-MMS-14 | Each theme has a colour for the mouse's coat, its ears and nose, and its tail; a scheme without them takes the snake's. The mouse is drawn from above inside one outline, a little larger than a cell, its nose the way it looks. Where cells are too small for that, it is a ring with a point the way it looks. | Should | T |

## 4. Non-functional requirements

| ID | Requirement | Priority | Check |
|---|---|---|---|
| NFR-1 | **Repeatable**: a seed with the same settings always gives the same maze; the same inputs always give the same GIF. | Must | T |
| NFR-2 | **Responsive**: watching a run stays smooth on large mazes. Each step costs only what changed, and the picture is kept between frames. | Must | M |
| NFR-3 | **Bounded**: PNG and GIF pictures are limited to 40 million pixels. When more than 20,000 cells are in reach of an effect, cells stay still and only colours change. | Must | T |
| NFR-4 | **Readable**: every shipped theme passes the [contrast rules](../reference/themes.md#contrast-rules), such as passages against walls at least 5.5:1 and at most 15:1, and the window's own colours keep their contrast targets. Tests check them. Start and goal, search, path, food and snake head also stay apart for colour-blind eyes, which `cargo colours` reports. The snake, the mouse and the food that can be reached are drawn inside an outline that stands at least 3:1 from whatever they cross, with or without effects. | Must | T |
| NFR-5 | **Inclusive**: at least one theme (`safe-night`) keeps the route and ends apart for red-green colour blindness. | Should | D |
| NFR-6 | **Fonts**: labels use only characters the bundled fonts can draw on every platform (for example `<` and `>`, not arrow symbols). | Must | M |
| NFR-7 | **Touch**: on a window narrower than 700 points, or under 480 tall, the maze takes most of the screen, menus fold into one, settings open over the maze, and two fingers pan and pinch. On a touch screen of any size controls are larger. A tap on a control that is off shows why in the status for a few seconds, as hovering does with a mouse. | Should | T |
| NFR-8 | **Safe**: no action discards unsaved work without asking. | Must | T |
| NFR-9 | **Offline**: the app needs no network. | Must | D |
| NFR-10 | **Portable**: it runs on macOS, Windows, Linux and current browsers; the Release workflow builds a download for each of the three. | Must | M |
| NFR-11 | **Quality**: code passes `cargo fmt --check`, `cargo clippy -- -D warnings` for the native and browser builds, the test suite, the docs check (`cargo check-docs`), a benchmark run and `cargo deny check` (no known advisories, only licences that fit AGPL-3.0, crates.io only); `cargo check-ci` runs these as CI does and exits non-zero if any fails. | Must | T |
| NFR-12 | **Documented**: user-facing changes are reflected in the guides and the changelog. | Should | D |
| NFR-13 | **Robust**: a damaged or hand-edited maze file, maze code or preset is refused with a message, or opens, draws and solves; none ends the program. Seeded tests open thousands of mangled inputs on every shape. | Must | T |
| NFR-14 | **Large mazes**: at 1000×1000 cells, a canvas frame after a pan, generation and a solve stay within the budgets in `benches/bench-config.toml`; the canvas draws only the cells in sight, and GIF frames hold only what changed. | Should | T |
| NFR-15 | **Accessible**: Tab reaches every control in reading order with a focus ring of at least 3:1 in every theme; the canvas and the status row are labelled for screen readers through AccessKit, and run results and errors are announced. | Should | T |
| NFR-16 | **Localized**: the window shows in English, Bangla, Chittagonian or Sylheti, one file each in `assets/language/`; a key a language lacks shows in English. Numbers in text, the status row, statistics, the Play, Snake and Mouse panels, sliders and number fields use the language's own digits, and number fields read them back; the seed and maze codes keep ASCII digits. | Should | T |
| NFR-17 | **Light in the browser**: the published browser build is made with the `web-release` profile and `wasm-opt`, which keep it near 3.3 MB gzipped with frames on a 500×500 maze no slower than the `release` build; [Browser version](../development/web.md#size-and-speed) records the numbers. | Should | M |

## 5. Traceability

Each user story in [user-stories.md](user-stories.md) lists the requirements it depends on.
