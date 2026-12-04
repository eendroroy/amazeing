# Using the app

[Back to the README](../README.md) · [Command line guide](cli.md)

The app creates, solves and edits mazes in one window.

```sh
amazeing                                                       # open the app
amazeing gui --maze assets/maze/001_005_005_square.maze        # open it on a maze
```

## The window

- **Toolbar** (top): fit, perimeter, save a PNG, and the file name box with **Save** and **Export SVG**.
- **Side panel** (left): the **Files**, **Create**, **Solve**, **Race**, **Play**, **Edit** and **Settings** tabs.
- **Canvas** (centre): the maze.
- **Playback and status** (bottom): pause, reset, speed, step count and messages, then the file, shape, size, zoom
  and the cell under the pointer (as `row,column`, counted from 0).

Drag to pan and scroll or pinch to zoom. `0` fits the maze to the window again.

## Open a maze

1. On **Files**, click a maze in the list. The list shows the `.maze` files of one folder: the folder of the maze you
   started with, otherwise `assets/maze` if it exists, otherwise the current directory.
2. To list another folder, type its path in **Folder** and press `Enter`, or click **Refresh**.
3. **Open…** picks a file with the system dialog.

You can also drop a maze file on the window.

## Create a maze

1. On **Create**, choose a **Shape**, **Rows** and **Columns** (1 to 500) and click **New grid**. Triangle and
   octagon-square grids use about twice the rows, and herringbone twice the columns, to cover the same area. A
   `circular` grid is rings around a centre cell, about as many cells across as the smaller of **Rows** and
   **Columns**; the status bar shows its rings and the cells in the outermost one. `voronoi` also has a **Layout
   seed**, which moves its cells. A `penrose` grid is a ragged patch of rhombi; it
   gets a little over twice the columns, to cover the same area.
   To give the maze an outline, enter a PNG path in **Mask PNG** before **New grid**: dark pixels are inside the maze,
   light or transparent ones outside. The picture is stretched over the grid, only the largest connected part is kept,
   and strokes thinner than about three cells may stay closed.

2. Choose a **Generator**:

   | Generator | Extra settings |
   |---|---|
   | `dfs` (default), `bfs`, `prim`, `kruskal`, `hunt-and-kill`, `random-walk`, `loop-erased-walk`, `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `cellular`, `mazectric`, `spiral`, `unicursal` | none |
   | `growing-tree`, `growing-forest` | Newest (the mix) |
   | `beam-search` | Heuristic, Jumble |
   | `a-star` | Heuristic, Jumble, Weighting; needs a destination |

   `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `spiral` and `unicursal` work only on
   square and octagon grids without a mask, from a single source, which decides which rows and columns hold the rooms.
   `cellular` and `mazectric` need a square or octagon grid.

3. Optionally set **Extra loops** to open some alternative routes, or **Braid** to remove about that share of the
   dead ends, which also adds loops. A few dead ends have no cell that can be opened and stay.
   **Sparse** takes back about that share of the open cells from the ends of dead ends, leaving more wall.
   **Terrain** turns about that share of the open cells into [mud or water](terrain.md) once the maze is made, the same
   way each time for a seed. During an animation it appears at the end.

   **Seed** shows the number behind the last maze. Tick **Keep** (or type a seed) to build the same maze again from
   the same shape, size, settings and sources; otherwise each generation draws a new seed.
4. Click cells to add sources; click a source again to remove it. Shift-click sets the destination.
5. Click **Generate** for the result at once, or **Animate** (`Space`) to watch it being built.

See [Algorithms](algorithms.md) for how the generators differ.

## Solve a maze

1. On **Solve**, choose a **Solver**: `dfs` (default), `bfs`, `greedy-best-first`, `beam-search`, `a-star`,
   `dead-end-filling`, `wall-follower`, `bidirectional-bfs`, `weighted-a-star`, `bidirectional-a-star`,
   `tremaux`, `flood-fill`, `ida-star`, `left-wall-follower`, `random-mouse`, `pledge`, `chain`, `cul-de-sac-filling`, `blind-alley-filling`, `flood-all-shortest` or `fringe-search`. Those guided by distance
   (`greedy-best-first`, `beam-search`, `a-star`, `weighted-a-star`, `bidirectional-a-star`, `ida-star`, `fringe-search`) also take a **Heuristic**, and
   `weighted-a-star` a **Weight**.
2. Click an open cell for the source and Shift-click another for the destination. The route appears at once and
   follows later changes to the settings.
3. Hold `F` (source) or `Shift`+`F` (destination) and move the pointer to drag an end around.
4. Click **Animate** (`Space`) to watch the search. **Clear** removes both ends.

Under the controls, the app shows the length of the route and of a shortest one, the cells the solver visited (for
`dead-end-filling`, the cells it filled in), the time of one solve, and the maze's open cells, dead ends, junctions,
loops and average corridor length, followed by the shortest route's share of the open cells, its turns and the branches
off it ([what these mean](algorithms.md#texture)). `amazeing compare` averages them over many seeds.

**Heatmap** colours cells by the order the solver reached them, or by their distance from the source. It is included
in **Export SVG**.

Tick **Show every path** to draw all routes that do not repeat a cell, with the shortest highlighted. **Path limit**
(default 100) caps how many are drawn; the app says when the search stopped early.

For `a-star`, `dijkstra` is safe on every shape, `manhattan` suits square grids and `hex` suits hexagon grids.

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

## Race solvers

On **Race**, tick two to four solvers, click a source and Shift-click a destination, then **Start race**. The solvers
run side by side on the same maze, each taking the same number of steps. The table shows the finishing place, steps,
cells visited and path length (the visited count and path are known from the start). `Space` pauses, `R` or **Close**
returns to the maze. Heuristics follow the Solve tab, and the weight of `weighted-a-star` can be set here too; effects are not shown while racing.

## Play

On **Play**, click a start, Shift-click a goal and click **Play**. Move by dragging over neighbouring open cells or with
the arrow keys; right-drag pans. At the goal the app shows a shortest route and compares your moves with it. **Restart**
begins again.

- **Daily maze:** a 31 × 31 maze that is the same for everyone on one date (counted in UTC).
- **New from Create settings:** a maze from the shape, size, generator and seed on Create, with its share of mud and
  water (**Terrain**, also shown here). The generator starts from a cell near the middle, and the mask is not used.
- **Copy code** puts a code for the maze in the box and on the clipboard; **Open code** opens one. A code of a maze made
  by the two buttons above holds its settings and seed (it starts `r1`). Any other maze is written out cell by cell,
  with the start and goal you picked (`m1`); on a large maze that code is long. A code from another release may give a
  different maze if a generator has changed since.
- **Fog** shows only the cells within **Sight** steps of you, walls or not. The whole maze returns at the goal. A maze with a code is
  hidden before **Play** too, so that it cannot be studied off the clock.
- **Time and best:** the clock starts with **Play**. The best time of each code is kept, between its own start and goal.
  A browser keeps best times in its local storage.
- **Keys to collect:** the goal counts only once every key is picked up. Keys lie in dead ends where there are enough.
- **Chaser:** a red enemy follows you with the chosen solver. It moves when you do, after resting for ten moves, and
  misses every third. When it reaches you, 10 seconds are added and it goes back to its lair to rest again, so a walk
  can always be finished.
- **Race:** a solver walks its route against you at **Pace** cells a second.
- **Mud and water:** on a maze with terrain, the lowest total cost wins rather than the fewest moves.

The same maze, start and goal always get the same keys and chaser. Best times are kept apart for each number of keys and
chaser.

## Animations

**Pause** / **Resume** (`Space`) holds a run, **Step** (`.`) advances a held run by one step, **Back** (`,`) takes the latest step off again (very long runs
forget their oldest steps; a finished run cannot be gone back over), **Reset** (`R`) stops it and removes its traces, and the slider sets the
speed in steps per second. Resetting an unfinished generation brings back the blank grid.

## Edit a maze

On **Edit**, drag to open cells and Shift-drag to block them. Pan with the right or middle button here.

Choose **Mud** or **Water** to paint open cells that cost more to cross, and **Plain** to remove it. Only `a-star`,
`weighted-a-star`, `bidirectional-a-star` and `ida-star` take the cost into account; see [weighted terrain](terrain.md). **Undo**
(`Ctrl`/`Cmd`+`Z`) takes back one stroke at a time.

To draw a maze from nothing, make a **New grid** on Create and press **Draw by hand** on Edit. Pick a start and goal on
Play and use **Copy code** to challenge someone with it.

## Save and export

| What | How | Where it goes |
|---|---|---|
| Maze | **Save** (`Ctrl`/`Cmd`+`S`) | The path in the toolbar box |
| SVG drawing, with the shown route | **Export SVG** | The same path with a `.svg` extension |
| Animated GIF of the picked solve | **Export GIF** on Solve | The maze path with a `.gif` extension |
| Picture of the canvas | **Save PNG** (`Ctrl`/`Cmd`+`I`) | `maze_<time>_<rows>_<cols>.png` in the current directory |

**Save as…** beside **Save** picks the place with the system dialog.

The file name box appears once a maze is generated or opened and no animation is running. A new grid is named
`maze_<rows>_<cols>_<shape>.maze` in the listed folder. To overwrite a different existing file, press the button a
second time.

Opening another maze, making a new grid or closing the window asks before discarding unsaved changes.

## Settings

- **Theme:** fifteen built-in colour themes, plus `custom` when you start with `--colors`.
- **Animation effects:** `torch`, `fish-eye`, `glow`, `shockwave-pulse`, `gravity-well`, `chromatic-wave`. They can be
  combined and apply while an animation runs.
- **Presets:** type a name and click **Save preset** to keep the Create, Solve and display settings; click a name to
  load it. Saving under the same name replaces it. Names may use letters, digits, spaces, `-` and `_`.

**Export…** and **Import…** copy a preset to or from any file. A preset includes the mask image, so one file is enough
to share the settings and, with **Keep** ticked, the seed.

The app remembers the window size, the listed folder and the theme in `settings.toml`, next to the presets folder.

Presets are TOML files in `$XDG_CONFIG_HOME/amazeing/presets` (usually `~/.config/amazeing/presets`), or
`%APPDATA%\amazeing\presets` on Windows.

## Shortcuts

| Input | Action |
|---|---|
| Drag (right or middle drag on Edit) | Pan |
| Scroll or pinch | Zoom |
| `0` | Fit the maze to the window |
| Click / `Shift`+click on Create | Add or remove a source / set the destination |
| Click / `Shift`+click on Solve | Set the source / destination |
| Hold `F` / `Shift`+`F` on Solve | Drag the source / destination with the pointer |
| Drag / `Shift`+drag on Edit | Open / block cells |
| `Space` | Start an animation (Create, Solve); pause or resume it |
| `.` | Take one step while paused |
| `,` | Go back one step while paused |
| `R` | Reset |
| Arrow keys | Move (Play) |
| `Ctrl`/`Cmd`+`S` | Save the maze |
| `Ctrl`/`Cmd`+`I` | Save a PNG of the canvas |
| `Ctrl`/`Cmd`+`Z` | Undo an edit (Edit) |

Shortcuts are ignored while you type in a text box.
