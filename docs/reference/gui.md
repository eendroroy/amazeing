# Using the app

[Documentation](../README.md) · [Feature walkthroughs](../guide.md) · [Command line guide](cli.md)

The app creates, solves and edits mazes in one window.

```sh
amazeing                                                                               # open the app
amazeing assets/maze/demo-square-ring-5x5.maze                                # open it on a maze
amazeing solve assets/maze/demo-square-ring-5x5.maze --start 0,0 --goal 4,4   # open Solve on a route
```

## The window

- **Top bar**: one row, from left to right:
  - The **File** and **Edit** menus and the maze's file name (`Untitled` until it is saved, with a dot while it has
    changes). Point at the name to see it whole.
  - The **Build**, **Solve**, **Snake** and **Mouse** tabs. **Solve** and **Snake** are greyed out until there is a made
    maze.
  - What a click or drag on the maze does, in two groups: **Start** and **Goal**, then the drawing tools on Build. The
    chosen tool is lit. On Snake **Clear food** and **Random food** stand here instead, and on Mouse nothing does.
  - **Maze code**, **View** (pressed while its settings show), **Fit**, whose arrow also has **Fill the canvas**,
    **Focus** (two arrows), which [hides the rest of the window](#focus), and **More** (three dots), which holds the
    [shortcuts](#shortcuts) and the [language](#language).

  In a narrower window the bar folds what is used least: one drawing tool shows, with an arrow listing the others;
  **Maze code** moves to **More**; **File** and **Edit** become one **Menu**; **Menu**, **View** and **Fit** turn into
  icons. In the smallest, **Start** and **Goal** are behind the arrow too, **Fit**, **Focus** and **View** are under
  **More**, and one button lists the tabs.
- **Settings panel** (left): the chosen tab's settings. The panel's own button, at the left end of the top bar, or `B`
  closes it to give the maze its room, and opens it again. **View** or `V` shows the view's settings there instead:
  theme, effects, walls and heatmap; the same again, or a tab, brings the tab's back. While the recorder is on, the
  [video's settings](#record-videos) have their turn too. Dragging the panel's edge resizes or closes it, and the app
  remembers how you left it.
- **Canvas** (centre): the maze.
- **View panel** (right): in a window at least 1600 points wide the view's settings have this panel to themselves, so
  both can be open. It starts closed.
- **Bottom bar**, one row along the window, from left to right:
  - The tab's main buttons: **Generate** and **Watch**, **Solve**, **Watch** and **Play**, or **Start** and **Stop**.
  - Playback: pause, back, step, reset and the speed. Each button's name and key are in its tooltip.
  - The [status](#status).
  - The red dot, which [records videos](#record-videos).

  In a narrower window the speed slider shortens, then the main buttons and playback take turns: playback shows
  during a run.

In an upright window (narrower than 840 points), such as a phone or a tablet held upright, the maze takes the screen and
the buttons are at the bottom, within reach of your thumb. The top bar has one **Menu**, the tools, **Fit** and **Focus**. The menu
holds the maze's name, File, Edit, View settings, the shortcuts and the language. The bottom bar has these rows:

- The [status](#status).
- The tabs. From 600 points wide they share the last row, where everything fits.
- **Settings**, a symbol where its name does not fit, then the tab's main buttons with reset, and the red dot. During a
  run, playback and the speed take the place of the main buttons. A tablet shows both side by side.

**Settings** opens the tab's settings over the lower part of the maze. The maze moves up and stays whole above them, so
you see a change of theme or colours as you make it, and can go on picking and drawing. A maze you moved or zoomed stays
where it is. The settings have a page for the view and, while the recorder is on, one for the video. Tap the grip at
their top, or pull it up, to make them taller. **✕**, `Esc`, the browser's Back, pulling them down or starting a run closes
them; at their tallest, so does a tap on the maze above.

Two fingers pan and pinch the maze; one finger picks or draws. A tap on a greyed-out control shows why it is off in the
status, as pointing at it does with a mouse.

On a phone on its side (a window under 480 points tall and at least 560 wide) both bars are the same as on a desktop. The
settings start closed, and slide over the maze from the left without shrinking it. A click on the maze beside them,
`Esc` or starting a run closes them.

In a browser, nothing to read or press lies under a phone's notch or home bar. Add the page to the home screen to have the
app without the browser's bars; see [the browser version](../development/web.md#install-it).

With the recorder on, a chip beside the record button names the video's size and frame, such as `1080p · 9:16`. It
opens the video settings, with **Done** to leave them. In an upright window they are the settings' **Video** page instead,
which opens with the recorder. While recording the bar holds Stop, Abort and the time, and nothing changes size, so the
video's frame stays as it was.

On a touch screen, buttons, boxes and sliders are larger, and the start grid has cells large enough to tap. A phone's or
tablet's browser starts this way; elsewhere it begins once you touch the screen, and lasts until you close the app. A
narrow window used with a mouse keeps the smaller sizes.

Drag to pan and scroll or pinch to zoom. **Fit** or `0` fits the maze to the window again. 100% draws a cell about
15 points across, whatever the shape, so the zoom in the status compares across shapes.

### Focus

**Focus**, the two arrows in the top bar, or `Shift`+`B` leaves only the maze and the bottom bar, which keeps the main
buttons, playback, the status and the red dot. In an upright window the tabs and **Settings** go too. In a small window
**Focus** is under **More** or **Menu**.

- `Shift`+`B`, the button at the right end of the bar or `Esc` brings everything back as it was, with the same zoom and
  the same place in view. `Esc` first closes the list of statistics, stops a game or clears a snake's food.
- `B` and `V` leave it with the settings open.
- In a browser it takes the whole screen where the browser allows that. Leaving the full screen leaves **Focus**.
- To record a large picture, enter **Focus** and turn the red dot on there. To change the video's settings, leave it.

The app never starts in **Focus**.

### Fill the canvas

**Fit** moves the view; **Fill the canvas** changes the maze. It keeps about as many cells but lays them out in the
canvas's proportions, so nothing is left empty at the sides. On Build press `F`, pick it from the arrow after **Fit** (on a
small phone from **Menu** or **More**), or press **Fill** beside **Size**; the first two also work with the settings closed.

- A blank grid stays blank. A maze made on Build becomes a new one from the same settings at once: ends you picked stay
  where their cells are still there, and with **Keep** ticked so does the seed.
- If you have drawn on the maze and not saved it, the app asks first, and then lays out a blank grid.
- It is off for a maze you opened, for a `circular` grid, which keeps its outline, while a build is watched or recorded, and on the
  other tabs. Point at it, or press `F`, to see why.

### Status

The status, in the bottom bar, says what the maze is and what the last run found:

| About | Pieces |
|---|---|
| The maze | Shape and size, the seed behind a generated maze, the [difficulty](algorithms.md#difficulty) of the walk between the picked ends, dead ends, loops |
| The run | The step of a watched run and how long it has been watched; a solve's route, visited cells, cost and time; after a race, the finishing order |
| The pointer | The cell under it (as `row,column`, counted from 0), what it is (open, wall, mud or water and its cost), whether it is the start or goal, how far along the route it is; the zoom |

- When it is short of room, the least useful pieces give way first, and a count such as `+4` says how many are left out.
- **Click it, tap it or press `Enter` on it to list every piece** with its name. The list follows a run, and you can
  select its values to copy them. `Esc`, a second click or a click elsewhere closes it. It stays shut while a video is
  recorded.
- A new message shows for 8 seconds, and a new hint, what the current tool will do, for 4, before the pieces come back.
  Pointing at the maze brings the pieces back at once; a message then waits, and shows for the rest of its time once the
  pointer is off the maze. The whole hint is in the list and in the status's tooltip.
- An error stays until it no longer holds. Point at any piece to see what it means.

## Tools

| Tool | Click or drag | Key | Tabs |
|---|---|---|---|
| **Start** | Sets the start; on a blank grid it adds or removes one | `S` | All |
| **Goal** | Sets the goal | `G` | All |
| **Open** | Opens cells; with `Shift`, blocks them | `O` | Build |
| **Wall** | Blocks cells | `W` | Build |
| **Mud**, **Water** | Paints open cells that [cost more to cross](terrain.md) | `M`, `A` | Build |
| **Erase** | Removes mud and water | `E` | Build |

`Shift`+click with **Start** sets the goal. With **Start** or **Goal**, a drag pans; with a drawing tool, pan with the right or middle button. The start and goal
stay when you change tab.
A click in a gap between cells picks the nearest cell.

## Open a maze

Choose **File ▸ Open…** for the system dialog, or **File ▸ Library…** for the `.maze` files of one folder: the folder
of the maze you started with, otherwise `contrib/maze` (the large mazes that are not built in) if it exists, otherwise
the current directory. To list another, type its path in **Folder** and press `Enter`. Below the folder's files,
**Samples** lists the mazes built into the app (those in `assets/maze`, listed in
[docs/examples/mazes.md](../examples/mazes.md)), so they are there however it was started; saving one asks where. You can also drop
a maze file on the window. However it is opened, a maze opens on the **Solve** tab.

[Micromouse maps](cli.md#micromouse-maps) (`.txt`) open the same way, from **Open…** or by dropping one, with the start
and goal already picked: where the map marks them, otherwise bottom left and in the middle. **Library…** lists only
`.maze` files.

## Build a maze

The app names shapes, generators, solvers and heuristics in words, as in **Octagon Square**, **A Star**, **BFS** and
**Greedy Best First**. This guide and the [command line](cli.md) use their ids (`octagon-square`, `a-star`, `bfs`), which maze codes,
presets and recording file names keep too.

1. On **Build**, choose a **Shape** and a **Size** (rows × columns, 1 to 500). A blank grid shows at once. Triangle and
   octagon-square grids use about twice the rows, and herringbone twice the columns, to cover the same area.
   **Fill**, beside **Size**, [fills the canvas](#fill-the-canvas). The grid shown at start is already filled this way, and again when the canvas changes size, until you touch it. A
   `circular` grid is rings around a centre cell, about as many cells across as the smaller of the
   rows and columns; the status bar shows its rings and the cells in the outermost one. `voronoi` also has a **Layout
   seed**, which moves its cells. `penrose` and `ammann-beenker` grids are non-repeating patches of tiles; they
   get more columns to cover the same area, with void slots between cells.
   Under **Wrap, floors, symmetry**, **Wrap** joins the grid's edges for square, hexagon and triangle grids: **Cylinder** joins left and right,
   **Torus** all four, so passages leave one edge and come back at the other ([wrapped grids](algorithms.md#wrapped-grids)).
   Each passage across an edge has a short coloured bar on both sides; the two bars of one colour are its two ends.
   A size that cannot wrap is refused with a message, and generators that need a flat grid are greyed out.
   **Floors**, on flat square and hexagon grids, stacks that many mazes of the size above, one under the other,
   joined by **Stairs per floor** ([floors](algorithms.md#floors)). Methods that need a plain grid or a goal are greyed
   out for more than one floor.
   **Symmetry** makes one half of a maze and copies it onto the other: **Mirrored** left to right, or
   **Half turn**, the same when turned upside down ([symmetric mazes](algorithms.md#symmetric-mazes)). Cells
   at the edge without a match are left out. It is greyed out for wrapped grids, floors, outlines and weave, and so is
   what the shape cannot do. On square grids a half turn needs an odd number of rows or columns. Without
   picks the start is in one half and the goal in the other, so the route crosses the middle.
2. Choose a **Method**. The list is grouped, and those that cannot work on the grid are greyed, with the reason:

   | Generator | Extra settings (under **Method**) |
   |---|---|
   | `dfs` (default), `bfs`, `prim`, `kruskal`, `hunt-and-kill`, `random-walk`, `loop-erased-walk`, `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `houston`, `edge-kruskal`, `fractal`, `bsp`, `ant`, `drunkards-walk`, `cellular`, `mazectric`, `spiral`, `unicursal`, `origin-shift` | none |
   | `growing-tree`, `growing-forest` | Newest (the mix) |
   | `gradient` | Lean (the mix) |
   | `beam-search` | Heuristic, Jumble |
   | `a-star` | Heuristic, Jumble, Weighting |

   `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `houston`, `gradient`, `edge-kruskal`, `fractal`, `bsp`, `spiral`, `unicursal` and `origin-shift` work only on
   square grids without a mask, from a single source, which decides which rows and columns hold the rooms.
   `cellular` and `mazectric` need a square grid.

3. Optionally open a group and set what is in it: **Wrap, floors, symmetry**, **Seed**, **Routes and loops** or
   **Ground**. Its heading says what differs from the usual, such as `Routes and loops · Braid 20%`, and a group with
   something changed starts open. **Defaults**, at its end, sets the group back. **Extra loops** opens some alternative routes (the
   message row says so when the maze has room for fewer), and **Braid** removes about that share of the dead ends, which
   also adds loops. A few dead ends have no cell that can be opened and stay. **Sparse** takes back about that share of
   the open cells from the ends of dead ends, leaving more wall. **Weave**, on flat square and hexagon grids, lays tunnels under
   about that share of the places where one fits, so passages cross over and under each other
   ([weave crossings](algorithms.md#weave-crossings)). **Terrain** turns about that share of the open cells
   into [mud or water](terrain.md) once the maze is made, the same way each time for a seed. During an animation it
   appears at the end. **Outline** cuts new grids to a shape: **Heart**, **Star**, **Circle**, or **Text**, typed
   letters (up to 24, in the app's monospace font, joined by a bar along their foot so the maze stays in one piece),
   each fitted to the grid with a small margin; flat grids of one floor only. **Picture** uses an image instead:
   **Choose…** picks a PNG (not in the browser app): dark pixels are inside the
   maze, light or transparent ones outside. The picture is stretched over the grid, only the largest connected part is kept, and strokes thinner than
   about three cells may stay closed. It applies at the next **Generate**.

   **Seed** shows the number behind the last maze. Tick **Keep** (or type a seed) to build the same maze again from
   the same shape, size, settings and sources; otherwise each generation draws a new seed. **Difficulty** (Any,
   Easy, Medium, Hard, Expert; off while **Keep** is ticked) tries up to 32 seeds for a maze of that
   [difficulty](algorithms.md#difficulty) from the start to the goal (or the farthest cell), and says so when none
   reached it. The seed found goes into **Seed** and the maze code.
4. Pick a start with the **Start** tool and a goal with the **Goal** tool (or `Shift`+click), or leave them to the app.
   Without a start, the maze grows from the cell nearest the middle. Without a goal, the goal is the cell farthest from
   the start once the maze is made, and making the maze again chooses it again. Only `a-star`, which heads for its
   goal, needs one picked first. Click more cells with **Start** to grow from several, or one again to remove it. The
   route runs from the first start. A new shape or size clears the picks.
5. Set **Alternate routes** (0 to 10) for how many routes from start to goal there may be besides the first. 0 leaves
   exactly one. A higher number is a limit, not a promise: there are fewer where the maze has no room. With **Extra
   loops** or **Braid** set, 0 sets no limit; any other number keeps its limit, and the loops
   and braiding go only where they add no route between the ends: off the routes, in parts that touch them at a
   single cell. The message row says when that leaves fewer loops or braided dead ends than asked for.
6. Click **Generate** for the result at once, or **Watch** (`Space`) to see it being built. Generate again as often as
   you like; the app asks first only if unsaved drawing would be lost. While a build is watched, playing or paused,
   its settings lock: the form, **Generate**, presets, opening a maze or a code, and the drawing tools wait until it
   ends or you press **Reset**, so the panel always shows what is being built.

See [Algorithms](algorithms.md) for how the generators differ.

### Maze code

**Maze code** in the top bar (or **Edit ▸ Maze code…**) opens the code of a made maze: one line
that makes the same maze again, in parts split by `;`, such as `hexagon;49x50;dfs;seed=1392627385;start=24,25;braid=10`.
It starts with the shape, the size (rows x columns) and the method, then lists the seed and the picked ends, and only
those options that differ from their defaults and that the method uses:

| Setting | Value |
|---|---|
| `seed=` | The seed; left out, a new one is drawn |
| `start=` | Starts as `row,col`, several split by `/`; on shapes that lay out more rows or columns than asked for, such as triangle and herringbone, these count the cells as drawn |
| `goal=` | The goal as `row,col`; left out, the maze picks its own |
| `heuristic=`, `jumble=` | For methods that take a heuristic |
| `weighting=` | `forward` or `backward`, for methods that weigh cells |
| `mix=` | For growing-tree and growing-forest, 0 to 100 |
| `loops=`, `braid=`, `routes=`, `sparse=`, `terrain=` | Extra loops, braid, alternate routes, sparse, terrain |
| `wrap=` | `horizontal` or `both`, for a [wrapped grid](algorithms.md#wrapped-grids); read before `start=` and `goal=`, which count the cells of the wrapped grid |
| `weave=` | 0 to 100, for [weave crossings](algorithms.md#weave-crossings) on a flat square or hexagon grid |
| `floors=` | 1 to 8, for [floors](algorithms.md#floors) on a flat square or hexagon grid; read before the ends |
| `stairs=` | 1 to 20 stairs between each floor and the next |
| `outline=` | `heart`, `star` or `circle`: cut the grid to that shape; read before the ends, which must fall inside |
| `text=` | Letters to cut the grid to, as **Outline** ▸ **Text** does (no `;`) |
| `symmetry=` | `mirrored` or `half-turn`, for a [symmetric maze](algorithms.md#symmetric-mazes) on a flat grid without weave or outline |

**Copy** puts it on the clipboard to share. **Copy link** puts a link to the
[browser version](../development/web.md#links-to-a-maze) on the clipboard instead, with the code after `#code=`: opening it makes the
same maze there, with your chosen solver and theme. The desktop app links to the published browser version. A link is
of the maze shown, so it is off while you edit the code, and for a link too long to share (over 2000 characters); save
a file then. Edit the code and
**Update** appears; it or `Enter` makes the maze the code describes, and `Esc` or **Close** leaves the maze as it
is. A maze with an outline picture, drawn walls, or edits since it was made has no code, but a typed code still makes
a maze. On a phone the code is under **Menu** > **Edit**.

## Draw or edit a maze

Use the drawing tools on **Build**. **Edit ▸ Undo** and **Redo** (`Ctrl`/`Cmd`+`Z`, with `Shift` to redo) go through the
strokes one at a time. A start or goal that you wall over is removed.

To draw from nothing, choose a shape and size on Build, then use **Open** on the blank grid. While unsaved drawing is on screen, changing
the shape or size asks before replacing it.

Only `a-star`, `dijkstra`, `weighted-a-star`, `bidirectional-a-star`, `ida-star`, `fringe-search` and `jump-search` take the cost of mud and water
into account; see [weighted terrain](terrain.md).

## Solve a maze

1. On **Solve**, choose a **Solver** from the grouped list: `dfs` (default), `bfs`, `greedy-best-first`, `beam-search`, `a-star`,
   `dead-end-filling`, `wall-follower`, `bidirectional-bfs`, `weighted-a-star`, `bidirectional-a-star`,
   `tremaux`, `flood-fill`, `ida-star`, `left-wall-follower`, `random-mouse`, `pledge`, `chain`, `cul-de-sac-filling`, `blind-alley-filling`, `flood-all-shortest`, `fringe-search`, `dijkstra`, `lee`, `iterative-deepening`, `jump-search`, `swarm` or `ant-colony`. Those guided by distance
   (`greedy-best-first`, `beam-search`, `a-star`, `weighted-a-star`, `bidirectional-a-star`, `ida-star`, `fringe-search`, `jump-search`, `swarm`) also take a **Heuristic**, and
   `weighted-a-star` a **Weight**.
2. Set the start with **Start** and the goal with **Goal** (or `Shift`+click). Coming to **Solve** shows no route
   yet: it waits for you.
3. Click **Solve** for the route at once; from then on it follows the ends and later changes to the settings, until
   you leave the tab. Hold `F` (start) or `Shift`+`F` (goal) and move the pointer to drag an end around.
4. Or click **Watch** (`Space`) to see the search. **Edit ▸ Clear start and goal** removes both ends.

The panel sums up each solver's route length, the cells it visited (for `dead-end-filling`, the cells it filled in) and
the time of one solve. **More statistics** opens a window that adds the shortest length and how much longer the route
is, the share of the maze visited, the path per visited cell, turns and branches passed, on a maze with terrain the
cost and cheapest cost, and for solvers using `landmarks` how long making it ready took (once per maze; it is kept
for later solves, so a watched run does not wait for it). Under **About this maze** it gives the open cells, dead ends, junctions, loops and average
corridor length, then the shortest route's share of the open cells, its turns and the branches off it
([what these mean](algorithms.md#texture)).

**View ▸ Heatmap** colours cells by the order the solver reached them, or by their distance from the start. It is
included in an SVG export.

Under **Paths**, **Show every path** draws all routes that do not repeat a cell, with the shortest highlighted.
**Path limit** (default 100) caps how many are drawn; the app says when the search stopped early.

Solvers that use a heuristic show a **Heuristic** picker below them. It starts at `auto`, the strongest safe estimate for the maze's shape; `geometric` and `dijkstra` are
safe on every shape too. `landmarks` also sees the walls and terrain and usually visits far fewer cells; it measures
the maze the first time it is solved with it, which takes a few milliseconds, and keeps the result until the maze
changes. With **Show landmarks getting ready** ticked (off at first; it appears while a solver uses `landmarks`), a
watched solve with `landmarks` first shows how it got ready: each landmark is marked in turn in the
trail's peak colour and the maze fills outwards from it in heatmap colours, near cells first, while the status shows
**landmark** *3/8*. The search then starts on a cleared maze; these steps are not counted as its steps. The list shows the heuristics safe on the maze's shape
first and the rest under **May overestimate on …**, and the form says when the chosen one may overestimate. The Build form offers none of `auto`, `geometric` and `landmarks`, so a seed always makes the same
maze.

`bidirectional-bfs` searches from both ends and finds a shortest route, on average after visiting fewer cells than
`bfs`; for some ends it visits more. `weighted-a-star` counts the heuristic **Weight** times: higher weights usually visit fewer cells and may give a
costlier route. With a heuristic that is safe for the shape, the route costs at most **Weight** times the cheapest. A
weight of 1 is plain `a-star`, and with `dijkstra` the weight has no effect.

`bidirectional-a-star` runs `a-star` from both ends; it finds the cheapest route with the same heuristics that make
`a-star` safe on the shape. `tremaux` walks the maze one cell at a time, stepping back from dead ends. It finds a route
wherever one exists, not necessarily a short one, and its step count includes the steps back.

`flood-fill` moves like a micromouse: it sees only neighbouring cells, assumes the rest is open and replans when a wall
is in the way. Its steps are moves too, and its route need not be short. On the largest mazes it takes several seconds to solve. `ida-star` uses little memory but repeats a lot
of work; it gives up after 100,000 steps, which happens on large mazes and quickly where there are many loops.
`left-wall-follower` is `wall-follower` with the other hand on the wall.

See [Algorithms](algorithms.md#solvers) for what each solver guarantees.

### Compare solvers

Press **+ Compare another** to add up to eight more solvers, nine in all. After **Solve**, their routes show at once, in lanes laid out to show each maze largest (side by side on a wide canvas, stacked on a
tall one, such as a phone held upright), with a column for
each in the results table; removing them all returns to the single maze. **Watch** races them, each taking the same
number of steps, and the table then shows the finishing place. `Space` pauses and `R` stops the race. Each solver that uses a heuristic has its own picker, so one solver can race itself: add
`a-star` twice and give one `dijkstra` and the other `landmarks`. Such solvers are named with their heuristic, as in
**A Star (Landmarks)**. They share the weight. With **Show landmarks getting ready** ticked, a lane using `landmarks` first shows its landmarks getting ready, and
the other lanes wait for it, so the race stays even. Each lane has its own light around its solver's newest cell, with the
chosen effects except **Frontier** and **Flow**, which are greyed out while lanes show and keep their state.

**Overlay**, under the results table, lays one compared solver's visited cells over the chosen solver's on a single
maze, in place of the lanes: cells only the chosen solver reached take the theme's trail colour, cells only the other
reached its route colour, and cells both reached the trail's peak colour. A legend gives each colour with its count;
the first count plus the last equals the chosen solver's **Visited**. **Watch** turns it off, so a race ends on its
lanes' routes; pick it again afterwards.

## Play a maze

On **Solve**, with a made maze and a start and goal set, **Play** (beside **Solve** and **Watch**) lets you walk it yourself from the start to the
goal; the Solve form gives way to the game until you stop.

- Step with the arrow keys or `W` `A` `S` `D`. A key goes to the open neighbour nearest its direction; two held
  together go between them, for shapes with slanted sides. Click or tap a cell next to you to step there, which
  reaches every neighbour on every shape. On a phone, swipe the way to go: one step for each cell the swipe crosses,
  as an arrow key would. One finger then walks instead of moving the maze; two fingers still move and zoom it.
- **Hint** (`H`) lights the next cell of a shortest route from where you stand; each hint counts as 5 moves.
- **Fog** (`F`) hides all but where you have been, the cells next to it, and the goal.
- **Keep changing** (`C`) opens one passage and closes another, over and over, as often as **Changes a second** says (1
  to 30). There is always one way to the goal, and the cell you stand on never closes. It needs a flat square maze laid
  out in rooms, in one piece and without loops, such as one made with `wilson` or `origin-shift`; on any other it is
  greyed out and says why.
- **Again** (`N`) starts over from the start; **Stop** (`Esc`) ends the game.
- On a maze of [floors](algorithms.md#floors), `Enter` takes the stair you stand on; the arrows never do. While one
  floor is shown, the view follows you to the other floor.

The panel shows the time, your moves, the shortest route, hints and a **Score**: the shortest route over your moves
plus hints, 100% for a perfect walk. A maze with a [maze code](#maze-code) keeps its best result (higher score, then
less time) between runs, in the settings file or the browser's storage. Once a maze has changed, the panel shows the
steps left instead of the shortest route, and there is no score or best. Play ends if the maze, its goal or the tab
changes. It never changes the maze or the picked ends: what keeps changing is a copy, and yours is back when you start
again or stop. Saving, exporting and sharing use yours all along; a video shows the changes.

## Snake

On **Snake**, with a made maze, a snake 3 cells long waits on the start. Drop food by clicking or tapping open cells,
with **Random food** or `F` (it lands only where the snake can reach), up to 10 at a time. Press **Start** and the
snake heads for the closest food by the **Solver** you pick (and its **Heuristic**, when it takes one), eats it and
grows by a cell, up to **Longest**. Food it cannot reach is faded and counted as out of reach. The snake and its food
have an outline that shows on walls, passages and the path alike; zoomed far out, a ring with a point marks the head.

- **Show the next path** draws its way to the next food; **Show all paths** draws on through every food, nearest
  first, each later leg a little fainter.
- **Keep dropping food** drops one every few **Seconds**, **Up to** the count you set, while the snake runs.
- **Keep changing** (`C`) opens one passage and closes another, over and over, on the same mazes and as often as in
  [Play](#play-a-maze): before Start, while the snake waits for food and after Stop too. Only a pause holds it. The cells
  under the snake and its food stay open, no food is ever cut off, and the snake finds a new way when its own closes.
  Your own maze is back after Reset or on another tab, where a changed maze also ends the snake's run; files, maze codes,
  and SVG and GIF exports use yours all along. A PNG or a video shows the maze on screen.
- **Stop** stops the food: no clicks, Random food or Keep dropping until you press Start again. The snake eats what
  is left, then stays.
- The speed slider sets its steps a second (5 at first). Pause (`Space`) works once it has started; **Back** (`,`)
  and **Step** (`.`) work only while it is paused, and Back also undoes the changes of the maze since that step. **Reset** (`R`) puts down a new snake that waits for Start.
  **Clear food** (`Esc`) takes all food away. Leaving the tab pauses it.
- With [Record](#record-videos) on, Start begins the video; after Stop it ends once the last food is eaten and the end
  pause has passed.
- Making, generating or opening a maze starts a new snake from nothing; your settings stay.

The snake glides from cell to cell as one rounded body, widest at the head and thinner to the tail, with eyes facing
where it goes; Step and Back move it a whole cell at once, and it jumps rather than glides across a wrapped edge or a
shortcut. Food is drawn as round, shiny pieces. Every theme gives the snake three colours: the head
has its own, and behind it the body fades from the body colour to the tail colour at its tip. Food has a colour of
its own too, and open ground is a little dimmer here. **Torch** and **Trail** follow the head, and **Ripple** starts from the food it is going for; the other [effects](#display-and-presets) and the heatmap are not offered on this tab.

## Mouse

**Mouse** runs a maze as in a micromouse contest. The mouse starts knowing only how large the maze is and where the goal
lies. It sees the walls to its left, its right and ahead, and:

1. **Explores**: it heads for the goal, taking walls it has not seen as open, then looks wherever a shorter way could
   still be, until none can.
2. **Goes back** to the start.
3. Makes a **speed run** along the shortest route there is, with the fewest turns of those as short.

The panel shows how many rooms it has visited and the moves and quarter turns each part took. If the goal cannot be
reached, the mouse says so once it has seen every room it can get to, and stays there.

The mouse is seen from above, its nose the way it looks, with a line around it that shows on walls, passages and route
alike in every theme. Zoomed far out it becomes a ring around its place, with a point the way it looks.

**Explore with** starts on **Auto**, the way described above, and picks others. Those go back as soon as they reach the
goal, so their speed run is the best route they saw, which may not be the shortest; **Shortest** shows the difference
once the run is over. Picking another puts a new mouse on the start. The app opens on **Auto** each time.

- **flood-fill** heads for the goal as **Auto** does, but does not look on for a shorter way.
- **tremaux** takes ways it has not been, and turns back where there are none. It always finds the goal if there is a way.
- **wall-follower** and **left-wall-follower** keep a hand on a wall. Contest mazes are made to defeat them: they end up
  **going round in circles**, and the mouse stops there.
- **random-mouse** takes any way but back. It finds the goal in the end, or gives up after 100 moves for each room. In
  the same maze it always takes the same walk.

The mouse needs a flat square maze laid out in rooms, which any [micromouse map](cli.md#micromouse-maps) is:

- **New** makes a contest maze: one of 16 × 16 or 32 × 32 rooms, as picked beside it, that keeps the contest's rules.
- **Open map…** opens a map file. Under **Maps**, the **Folder** button picks a folder to list the maps in it and in
  the folders inside it; **Filter by name** narrows the list, and a click opens a map. The folder is remembered. In a
  browser, choose **File ▸ Open…** or drop a map on the page instead.
- Mazes made on **Build** work too when a map can hold them, such as Square ones by `eller`. The mouse then runs from
  the bottom left to the middle.

Until there is such a maze, the canvas is blank. The grid or maze of the other tabs is kept, and shows again there.

A map opened while on Mouse stays there; other mazes open on Solve.

- **Maze | Text** (`T`) switches between the maze and the text of its map. **Text** shows the letters of the `.txt` file
  as they are, posts, walls, `S` and `G`. A maze from no map, or changed on Build since it was opened, shows the text it
  would be saved as. Too small to read, its walls are drawn as lines. The run, the zoom and the colours of the rooms
  carry on, and the choice is remembered. It is locked while recording. **View ▸ Walls** waits until the maze is back.
- **Only what the mouse knows** shows walls it has not seen in a colour between wall and open. Turn it off to see the
  whole maze. In **Text**, those walls are left out.
- **Best route so far** draws the shortest way to the goal it knows.
- **Contest rules** counts the rules the maze keeps, and lists them when opened: every room can be reached, the start
  has three walls, one way leads into the goal, the goal is two by two rooms and open inside, every post outside it has
  a wall, and following a wall does not lead to the goal.
- **Start** sets the mouse going, and once it has ended starts it over; **Stop** ends the run where it is. The speed
  slider sets its steps a second (20 at first); a move to the next room and a quarter turn are a step each. Pause
  (`Space`), **Back** (`,`), **Step** (`.`) and **Reset** (`R`) work as on Snake. Leaving the tab pauses it.
- Four [effects](#display-and-presets) go with the mouse: **Torch**, **Ripple**, **Trail** and **Reveal**. **View** lists only these here.
  **Reveal** lights each wall as the mouse first sees it, with a stroke across the way, and each opening with a stroke at
  either side. The strokes fade within eight steps, or 0.4 to 1.2 seconds. Step or Back shows only what that step teaches.
  This Reveal is apart from the one on Solve: the app remembers it, presets leave it alone, **All** and **Calm** picked on
  this tab switch it on, and **None** hides it.
- With [Record](#record-videos) on, Start begins the video, which ends after the speed run, or where the mouse gives up.

## Animations

**Pause** / **Resume** (`Space`) holds a run. **Back** and **Step** work only while a run is paused, in every mode, and
are greyed out otherwise: **Step** (`.`) advances a held run by one step, **Back** (`,`) takes the
latest step off again (very long runs forget their oldest steps; a finished run cannot be gone back over), **Reset**
(`R`) stops it and removes its traces, and the slider sets the speed in steps per second. Resetting an unfinished
generation brings back the blank grid.

## Save and export

| What | How | Where it goes |
|---|---|---|
| Maze | **File ▸ Save** (`Ctrl`/`Cmd`+`S`), **Save as…** | The maze's file, or the path you give |
| SVG drawing, with the shown route | **File ▸ Export ▸ SVG drawing** | The maze's path with a `.svg` extension |
| Animated GIF of the picked solve | **File ▸ Export ▸ GIF of the solve** | The maze's path with a `.gif` extension |
| Animated GIF of how the maze was made | **File ▸ Export ▸ GIF of the generation** | The maze's path with a `.gif` extension |
| Animated GIF of a race of compared solvers | **File ▸ Export ▸ GIF of the race**, while the lanes are shown | The maze's path with a `.gif` extension; lanes side by side in the order of the Solve list, unlabelled |
| Mazes laid out for printing | **File → Export → Printable sheet…** | The maze's path with a `.pdf` extension |
| Picture of the canvas | **File ▸ Export ▸ PNG of the view** (`Ctrl`/`Cmd`+`I`) | `maze_<time>_<rows>_<cols>.png` in the current directory |

GIFs draw the effects that show and only change colours: **Torch**, **Ripple** (drawn as colour), **Trail**,
**Reveal**, **Flow**, **Frontier** (as colour, without its inset door), **Backtrack** and **Beacon**, sized from the
picture's shorter side. Their time follows the frames, not the clock, so the same maze and settings always give the
same GIF. With **Flow**, a few frames after the run let the band cross each route once; the last frame, held, shows the routes plainly. Thin walls take the light and the ripples, as on the
canvas. The `export` command draws the same effects with `--effects`. GIFs omit **Pop** and
**Cell transitions**; use the screen recorder to capture them.

**GIF of the generation** makes the maze again from the same blank grid, picks and seed, and ends on the finished
maze. It draws no effects or filled thin-wall view; **Walls only** follows the changing walls as the maze is made. It is offered for a maze
generated in this session and not changed by hand since.

### Printable sheets

**File → Export → Printable sheet…** writes a PDF as the [command line](cli.md#printable-sheets) does, with the same
look, captions and codes.

| Control | Meaning |
|---|---|
| **Mazes** | 1 prints the maze shown, opened or drawn ones included. More, up to 500, are made new from the Build settings, one seed each, and the maze shown stays. Large mazes allow fewer: 399 at the usual 41 × 61, 4 at 500 × 500 |
| **Paper** | A4 or Letter |
| **A page** | Mazes across × down each page, 1 to 6 each |
| **Solution pages** | After the mazes, the same pages again with each route from start to goal. The maze shown needs both ends and a route between them |

New mazes start from **Keep**'s seed or a fresh one, use the ends you picked on Build's grid, and follow **Difficulty**
while **Keep** is off; a message counts the mazes that only came close. A maze changed by hand, opened from a file or cut
to a picture has no maze code, so it prints without one and without a QR code. You can go on working while the PDF is
written. Captions are in English whatever language the app uses. If the PDF already exists, press **Save PDF** a second
time to replace it.

### Files

**Save** asks for a path the first time; a new grid is named `maze_<rows>_<cols>_<shape>.maze` in the library folder.
To overwrite a different existing file, press the button a second time.

A name ending in `.txt` saves a [micromouse map](cli.md#micromouse-maps) instead of a maze file. **Micromouse map
(.txt)** under the name switches between the two; it shows when a map can hold the maze: a flat square one laid out in
rooms, without terrain, such as **Eller** or **Wilson** make. The map gets the outer walls the maze lacks.

Opening another maze or closing the window asks before discarding unsaved changes.

## Record videos

The recorder saves watched runs as MP4 videos ready for YouTube. It records the canvas as you see it, effects and
races included.

1. Press the dot at the right end of the bottom bar (or **File ▸ Export ▸ Record watched runs**). It turns red, and a dim border marks what will be recorded. The recorder stays on
   until you press the dot again, and its
   settings open in the settings panel.
2. Press **Watch** on **Build** or **Solve**. Recording starts at once; the run waits through the **lead-in pause**
   ("Starting in 2"), then plays. The dot pulses and the border turns solid while recording.
   On **Snake**, **Start** starts it the same way; after **Stop**, the run ends once the snake has eaten the last food.
   On **Mouse**, **Start** starts it too, and the run ends after the speed run, or where the mouse gives up.
3. When the run ends, recording goes on through the **end pause**, then stops by itself.
4. A save dialog opens with a name made from the run, for example `solve-astar-manhattan-square-21x21.mp4`,
   `generate-dfs-square-31x31-seed-42.mp4` or `mouse-auto-16x16.mp4`. **Cancel** throws the video away. A browser
   downloads it instead.

While recording:

- **Stop** (`Ctrl`/`Cmd`+`R` in the desktop app) ends the recording now and saves it; **Abort** (`Esc`, after asking) throws it away. Both
  show only while recording and leave the run playing. **Reset**, opening another maze or closing the window acts as
  **Stop**.
- [Focus](#focus) cannot be entered or left. Enter it before **Watch** for a larger picture.
- **Pause** pauses the recording too, so the video has no frozen stretch.
- Pan, zoom and **Fit** are locked, the **View** panel stays shown or hidden as it was, and the maze's area keeps its
  size, so the picture holds still.

While the recorder is on, the chip beside the record button opens its settings, each name above its choices; in an
upright window they are the settings' **Video** page. They are kept between launches, and wait while a recording is made:

| Setting | Choices | Default |
|---|---|---|
| Resolution | 720p, 1080p, 1440p, 4K, or the canvas's own size | 1080p |
| Quality | Low (half YouTube's bit rate, smaller file), Standard (YouTube's), High (twice, larger file) | Standard |
| Frame rate | 30 or 60 frames a second | 60 |
| Frame | 16:9, 9:16 (Shorts), or Area (the recorded area's own shape) | Area |
| Area | **Maze** (with a margin) or **Canvas** | Maze |
| Margin | 0 to 20% of the maze's shorter side; at 0% the canvas keeps 2 points for the border | 2% |
| Lead-in pause | 0 to 10 seconds | 2 s |
| End pause | 0 to 10 seconds | 2 s |

While the recorder is on, **Fit** leaves the same margin around the maze on the canvas (with it off, the maze fits edge to edge), so the recorded maze and its margin sit inside the
canvas. The picture is fitted into the frame, centred on the theme's background, never stretched or cut. A race always records
the whole canvas. The window warns when the recorded area is much smaller than the video, which then looks soft:
enlarge the window or pick a lower resolution. YouTube gives uploads of 1440p and 4K a better quality, which keeps thin
walls sharp. 4K at 60 frames a second may repeat frames on a slower computer; 30 is safer.

The desktop app writes H.264 at a constant frame rate, with BT.709 colours, a key frame every half second, the index
at the front of the file and no sound, at YouTube's recommended bit rates. In a browser, the browser's own recorder
makes the video: MP4 where it can (Chrome, Safari, Edge), otherwise WebM (Firefox), which YouTube also takes.

## Display and presets

**View** holds these, in sections:

- **Theme:** a card per theme, two or more to a row: a small maze part way through a search in the theme's colours,
  with its name below. Click one to use it.
  **Colours…** below opens a window listing every colour of the chosen theme, what it paints and, on hover, its hex
  value. Closed, the section's title shows the chosen theme's colours in a strip, and its name. The themes sit in groups, **Night**, **Single Hue**, **High Contrast**, **E Ink** and
  **Light**, one open at a time, with names in the language chosen; a closed group holding the chosen theme shows its strip and name. `custom`, when you
  start with `--colors`, has its own group first. With a light theme the panels and menus turn
  light too. [Themes](themes.md) shows each one.
- **Floors**, on a maze of floors, shows **All floors** or one floor (`Page Down` and `Page Up` step through them,
  back to all past the first): it fills the canvas, the others are hidden, and the open cells of the floor below it
  in the stack show faintly over it. Only that floor's cells can be picked.
- **Walls ▸ Perimeter** draws the maze's border.
- **Walls ▸ Seam marks** shows or hides the coloured bars that pair up passages across a [wrapped grid](algorithms.md#wrapped-grids)'s edges; it is off for a flat grid, shown by default, kept in presets, and the SVG, PNG and GIF exports follow it.
- **Walls ▸ Thin walls** draws passages as cells grown until they meet and walls as lines between them, in the
  theme's wall colour; wall cells are left out. Clicks still pick cells, wall cells included. The SVG, GIF and PNG
  exports follow it. **Thickness** below it sets how thick the walls are, from 0.5 to 10 in the
  shape's own units, as the exports draw them (3 by default).
- **Walls ▸ Walls only** shows open cells as a very dim tint of their current terrain, heatmap or run colour over the background. Blocked and void cells keep the background colour. Boundaries against closed neighbours or the outside use the passage cell's full colour; connected open neighbours share no wall. Cells with no closed boundary have no wall stroke. A new blank grid shows faint unit outlines until it is generated or edited. Switching views leaves the maze unchanged. **Thin walls** and **Walls only** exclude each other; **Thickness**, presets, SVG, PNG and GIF exports follow the selected view.
- **Heatmap:** **Off**, **Order** or **Distance**, as described under Solve.
- **App icon:** **Follows the maze** (the default) gives the app's icon, in the Dock, the taskbar, the title bar or the
  browser tab, the theme's colours and the shape of the maze's cells while the app is open. Fourteen shapes too fine to
  read at that size show hexagons. **Fixed** keeps the usual icon. Once closed, the app has its usual icon again. On
  Linux with Wayland the icon cannot change, so the setting is not there.
- **Effects:** shown while an animation runs. On the Solve tab every control shows; four modes decide which are enabled, and
  a control a mode disables is turned off. **None** disables them all. **Calm** enables the torch and the effects
  along the run that only change colours, and switches them on (Torch, Trail, Cell transitions, Reveal, Frontier, Backtrack and a steady Beacon); **Ripple**, **Pop**
  and **Flow**, which move, are disabled. **All** enables every control and switches each on. **Custom** enables every control and keeps them as
  they were. Changing any effect control by hand in another mode switches to **Custom**, keeping the
  controls as they are. The ten effects sit in one grid, two to a row, after an **All** box that turns the enabled ones on or off at
  once, with a dash while only some are on. The Build tab lists only the seven a build shows, leaving out **Reveal**,
  **Frontier** and **Beacon**, which keep their state for the Solve tab and are never drawn while building; a disabled one says why when pointed at. A preset opens in Calm if it was
  saved in Calm, None with nothing on, All with everything on, and Custom otherwise. Around the newest cell:
  - **Torch:** fades the cells away from it toward the background. The light is even around the cell and falls off gently further out.
  - **Ripple:** each newly carved or visited cell starts a soft ring of light and shade that spreads slowly for 3
    seconds and nudges cells slightly aside; on Snake a ring starts from the food the snake is going for as it takes a
    step, and on Mouse from the rooms the mouse comes to. Small cells stay in place, and
    with more than 20,000 cells in reach the ring only shades. The ring tints toward the accent halfway to white, or the
    accent itself on a light theme, and at
    most one starts every second, a slow pulse well under three brightenings a second. When a watched solve reaches the goal, a burst
    runs from the goal back along the route.

  Along the whole run:
  - **Cell transitions** fades each cell into its new colour during **Watch** on Build and Solve, including races.
    Choose **View → Effects → Custom** to turn it on by itself. At normal **Strength**, fades take
    150 ms at 100 steps per second. They lengthen at slower speeds (up to 400 ms) and shorten at faster
    speeds (down to 50 ms). **Strength** scales that duration from half to double. Moving either slider
    keeps the current colour and adjusts the remaining fade time.
    **Trail**, **Reveal** and **Backtrack** blend with the cell colour. If the cell changes again,
    the next fade starts from the colour you see. Pausing lets fades finish.
    **Step** and **Back** fade in either direction. Switching the effect off shows the current colours immediately.
    On a watched build, the colour comes into a new cell from the side it is carved from, except in **Calm**, across a
    joined edge and where cells are too small to tell.
  - **Trail:** newly reached cells keep a bright glow that stays strong for a while and then fades within two seconds, sooner on a run of more than 40 steps a second. It
    is the accent halfway to white, or the accent itself on a light theme; on Snake the colour of the snake's body, and on Mouse that of the mouse's tail.
  - **Pop:** newly carved or visited cells grow from smaller to full size over 0.6 seconds, overshooting a little
    before they settle. Above 25 steps a second they grow less.
  - **Reveal:** cells the run has not reached yet sit dimmed toward the background, until the run ends. Together with the
    torch they dim only so far that walls and passages can still be told apart. On Mouse it shows
    [what the mouse has just learned](#mouse) instead.
  - **Flow:** a bright band, with a bright front and a longer, quieter tail, travels along the found route from start to goal at the run's speed
    (steps per second, so moving the speed slider changes its pace smoothly), and starts again at the start after a
    band-long gap. The band is three to ten cells long, shorter on a short route. With **Ripple** on, it sets off once the
    burst from the goal has passed. It runs for as long as the route shows, and a pass always takes at least a third of a second, so
    no cell lights more than three times a second. After a watched build, one wave floods the new maze outward from the
    start, by distance through its passages, while the cells settle.
  - **Frontier:** the open doors a solve left behind: cells it has gone past, those on the way to its newest cell included, that still
    have open ground beside them it has not reached. Each shows a door, a smaller copy of the cell drawn lighter (on
    a dark cell) or darker (on a light one), framed by a ring of the cell's own colour, so it stands out from the
    visited cells around it on any theme. Where cells are large enough, a notch in the ring points at each way still open. Doors breathe slowly (twice every four seconds), hold still in Calm, and
    show over the trail. A breadth-first search leaves few; a depth-first one lights every side branch it passed. A
    generation has no frontier to show, so it is left out while generating.
  - **Backtrack:** cells the run steps back past sink to a muted, greyer shade of their own colour, so dead ends stand out from the live branch.
  - **Beacon:** a halo in the accent on the open cells around the start and the goal, never over them, so the ends
    are found at a glance: around the start strongest on the cells beside it, around the goal on the ring beyond. It breathes slowly (twice every
    four seconds) without dimming below three quarters of its brightest, and holds still in Calm.

  Pausing holds the run: the maze, the torch and the trail stand still, and **Step** moves the trail on by one step.
  What moves keeps going: ripples finish spreading, popped cells finish growing, fades complete, the band along the
  route travels on and the beacon and the frontier doors breathe. For 12 seconds after pausing, the paused newest cell keeps pulsing: it
  starts a ripple and pops again every second, and the torch around it breathes gently. Then it
  settles, and with nothing left moving a paused app draws no new frames. The effects that end
  with a run come in over 0.2 seconds as it starts and fade out over a second as it ends, however far they had come in; when a watched generation ends, the cells also turn from the build's colours to the new maze's over that second, and **Backtrack** goes on marking the cells the build left until it has faded. The ripples and the burst
  keep their own time, and **Flow** goes on along the route, as described above. With **Thin walls**, the walls take the light and the ripples too, and
  move with their cells.
  Their size follows the canvas, not the cell count, so they look the same on every shape, maze size and zoom.
  On a [wrapped grid](algorithms.md#wrapped-grids) the torch, the ripples and the burst go on over the joined edges and
  come in at the far side. So do the torch and the ripples in GIFs, which draw no burst.
  **Strength** (0.5 to 2.0) makes them weaker or stronger. Presets keep the chosen effects, **Calm** and the
  strength, by the names `export --effects` takes; effects are off at each launch, and the web app starts the mode
  at **Calm**, still with every effect off, when the browser asks for reduced motion. When more than 20,000 cells are in
  reach, cells stay still and only their colours change.
- **File ▸ Presets…:** type a name and click **Save preset** to keep the Build, Solve and view settings; click a name to
  load it. Saving under the same name replaces it. Names may use letters, digits, spaces, `-` and `_`.

**Export…** and **Import…** copy a preset to or from any file. A preset includes the mask image, so one file is enough
to share the settings and, with **Keep** ticked, the seed.

The app remembers the window size, the library folder, the theme, which panels are open and
whether the Theme section is, in `settings.toml`, next to the presets folder.

Presets are TOML files in `$XDG_CONFIG_HOME/amazeing/presets` (usually `~/.config/amazeing/presets`), or
`%APPDATA%\amazeing\presets` on Windows.

## Language

**Language**, under **More** at the right end of the top bar or under **Menu** in an upright window, shows the window in English, Bangla (বাংলা), Chittagonian (চাটগাঁইয়া) or Sylheti (সিলেটি);
the choice is remembered. Chittagonian and Sylheti are written in Bengali script. Names of generators,
solvers and shapes, and maze codes, stay in English. Numbers in text, the status bar, statistics, the Play, Snake and Mouse panels, sliders and number fields use the language's own digits (Bangla, Chittagonian
and Sylheti: ০১২৩৪৫৬৭৮৯); the seed keeps ASCII digits, since it is typed back in.
A number field also reads back what you type in either digits. Each language is a file in `assets/language/`; see
[development.md](../development/README.md) to add one.

## Accessibility

- **Keyboard:** Tab moves through every control in reading order: the top bar, the panels
  from top to bottom, the canvas, then the bottom bar; Shift+Tab goes back, and Enter presses the focused control.
  A ring in the theme's accent, or its text colour where the accent would show under 3:1, marks the focused control
  while the keyboard moves focus; a click or touch hides it.
- **Screen readers:** the app speaks through AccessKit. The canvas reads as the maze's shape and size and where its
  start and goal are. The status reads every piece about the maze and the run, also those it has no room to
  show, and is read again when a run ends or its result changes; errors are read at once.
- **Motion:** effects are off at each launch, and **None** keeps them off; in a browser that asks for reduced motion
  the mode starts at **Calm**, and the settings open and close at once instead of sliding.

## Shortcuts

| Input | Action |
|---|---|
| Drag (right or middle drag with a drawing tool) | Pan |
| Scroll or pinch | Zoom |
| `0` | Fit the maze to the window |
| `F` on Build | Fill the canvas |
| `Page Down`, `Page Up` | Show the next floor, the one before, or all (a maze of floors) |
| `B` | Show or hide the settings panel |
| `Shift`+`B` | Enter or leave [Focus](#focus) |
| `V` | Show or hide the view's settings |
| `S`, `G`, `O`, `W`, `M`, `A`, `E` | Pick a [tool](#tools) |
| `Shift`+click with Start | Set the goal |
| Hold `F` / `Shift`+`F` on Solve | Drag the start / goal with the pointer |
| `Space` | Watch (Build, Solve); pause or resume |
| `.` | Take one step while paused |
| `,` | Go back one step while paused |
| `R` | Reset (also stops a recording) |
| `Ctrl`/`Cmd`+`R` | Stop recording and save the video (desktop app) |
| `Esc` | Abort the recording, after asking |
| `Ctrl`/`Cmd`+`S` | Save the maze |
| `Ctrl`/`Cmd`+`I` | Save a PNG of the canvas |
| `Ctrl`/`Cmd`+`Z`, with `Shift` | Undo, redo |
| Arrows or `W` `A` `S` `D` while playing | Step towards that side |
| `H`, `F`, `N`, `Esc` while playing | Hint, fog, again, stop |
| `Enter` while playing | Take the stair you stand on |
| `F`, `Esc`, `C` on Snake | Drop random food, clear food, keep changing |
| `T` on Mouse | Switch between the maze and its text |

Shortcuts are ignored while you type in a text box. While playing, only the play keys work.
