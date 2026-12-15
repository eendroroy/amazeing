# Command line guide

[Back to the README](../README.md) · [App guide](gui.md)

The command line opens the app, on a view with your data already in place, and writes and draws mazes without a window.
Rows and columns count from 0.

```text
amazeing [OPTIONS] [MAZE]
amazeing [OPTIONS] <COMMAND>
```

| Command | Window | What it does |
|---|---|---|
| (none) | yes | Open the app, optionally on a maze file |
| `build` | yes | Open Build, with the form filled in and, given both ends, the maze made |
| `solve` | yes | Open Solve on a maze, showing the route and compared solvers |
| `generate` | no | Write a new maze file |
| `report` | no | Solve a maze file and print statistics |
| `export` | no | Draw a maze as SVG, PNG or GIF |
| `help` | no | Show help; `amazeing <command> --help` also works |

`-h`/`--help` and `-V`/`--version` are also available.

## Option for every command

| Option | Meaning |
|---|---|
| `-C`, `--colors <FILE>` | Colour scheme file (TOML); in the app it is offered as the theme `custom`, and `export` draws with it |

## Open the app

```sh
amazeing
amazeing assets/maze/included/medium-hexagon-perfect-50x70.maze
amazeing --colors assets/scheme/parchment-night.toml assets/maze/included/demo-square-ring-5x5.maze
```

## `build`

Opens the Build tab with the form filled in and a blank grid shown. With both `--start` and `--goal` the maze is also
made, as **Generate** does; with fewer, the window waits for you to pick them.

| Option | Meaning |
|---|---|
| `--shape <NAME>` | Cell shape; without it the last one used |
| `--rows <N>`, `--cols <N>` | Area to cover, 1 to 1000 |
| `--generator <NAME>` | `dfs`, `bfs`, `prim`, `kruskal`, `growing-tree`, `hunt-and-kill`, `beam-search`, `a-star`, `random-walk`, `loop-erased-walk`, `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `growing-forest`, `cellular`, `mazectric`, `spiral`, `unicursal`, `houston`, `gradient`, `edge-kruskal`, `fractal`, `bsp`, `ant`, `drunkards-walk` ([limits](algorithms.md#generators)) |
| `--seed <N>` | Repeat a maze: the same seed and settings give the same result |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | The two ends; they go together and need `--rows` and `--cols` |
| `--routes <N>` | Routes between the ends besides the first, 0 to 10; a soft limit |
| `--watch` | Watch the maze being made (needs both ends) |

```sh
amazeing build --shape hexagon --rows 41 --cols 61 --generator prim
amazeing build --shape square --rows 31 --cols 31 --start 0,0 --goal 30,30 --seed 42
amazeing build --rows 41 --cols 41 --start 0,0 --goal 40,40 --routes 3 --watch
```

## `solve`

Opens the Solve tab on a maze file. With `--start` and `--goal` it shows the route at once. Both cells must be open.

| Option | Meaning |
|---|---|
| `<MAZE>` | Maze file to open (required) |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | The two ends; they go together |
| `--solver <LIST>` | One solver, or up to nine separated by commas: the first is the chosen one and the rest are compared with it (default `dfs`) |
| `--heuristic <LIST>` | Heuristics, separated by commas, one for each solver in the order of `--solver` (a solver that uses none ignores its own); the last one given repeats (default `auto`). A solver may be listed twice with different heuristics |
| `--watch` | Watch the run (needs both ends) |
| `--stats` | Open the statistics window (needs both ends) |

The solvers are `dfs`, `bfs`, `greedy-best-first`, `beam-search`, `a-star`, `dead-end-filling`, `wall-follower`,
`bidirectional-bfs`, `weighted-a-star`, `bidirectional-a-star`, `tremaux`, `flood-fill`, `ida-star`,
`left-wall-follower`, `random-mouse`, `pledge`, `chain`, `cul-de-sac-filling`, `blind-alley-filling`,
`flood-all-shortest`, `fringe-search`, `dijkstra`, `lee`, `iterative-deepening`, `jump-search`, `swarm` and `ant-colony`; [Algorithms](algorithms.md) describes them.

```sh
amazeing solve assets/maze/included/demo-square-ring-5x5.maze --start 0,0 --goal 4,4
amazeing solve assets/maze/included/medium-hexagon-perfect-50x70.maze --start 1,1 --goal 48,68 --solver a-star,bfs,dfs
amazeing solve maze.maze --start 0,0 --goal 40,60 --solver a-star --watch
amazeing solve maze.maze --start 0,0 --goal 40,60 --solver a-star,a-star --heuristic dijkstra,landmarks
amazeing solve maze.maze --start 0,0 --goal 40,60 --stats
```

## `generate`

Writes a new maze file, growing it from the middle, and prints the seed used as `seed <N>`. A generator that needs a
goal, such as `a-star`, is made with `build`.

| Option | Meaning |
|---|---|
| `-o`, `--output <FILE>` | Maze file to write (required); an existing file is replaced |
| `--rows <N>`, `--cols <N>` | Area to cover, 1 to 1000 (required) |
| `--shape <NAME>` | Cell shape (default `square`); for `circular` the smaller of rows and cols is about the width |
| `--generator <NAME>` | Generator (default `dfs`) |
| `--seed <N>` | Repeat a maze; without it a new seed is drawn |
| `--mask <PICTURE>` | Cut the grid to the dark parts of a PNG, JPEG or WebP, stretched over it, before carving |
| `--map <PICTURE>` | Make the maze from a picture of a map (PNG, JPEG or WebP), stretched over the grid |
| `--osm-bbox <S,W,N,E>` | Make the maze from [OpenStreetMap](https://www.openstreetmap.org/copyright)'s streets, water and parks in an area, in degrees, at most 0.25° a side; needs the network |
| `--osm-place <PLACE>` | Like `--osm-bbox`, for the place OpenStreetMap's search finds first: its middle, at most 0.25° a side |
| `--map-kind <KIND>` | `streets` (default): the street network itself, written as it is, loops and all; `in-streets`: a perfect maze carved inside the streets; `in-land`: a maze over everything but the water |
| `--road-style <STYLE>` | `light` (default: pale yellow and orange roads), `grey` (blue-grey, pale blue and grey roads on near-white) or `dark` (grey roads on near-black); major and secondary roads count |
| `--road-color <#RRGGBB>` | A road colour, in place of the style; repeat for more |
| `--tolerance <N>` | How far, in RGB, a pixel may be from a road colour (default 30) |
| `--coverage <P>` | The share of a cell, 1 to 100 %, that must be road (default 25) |
| `--no-water`, `--no-parks` | For `streets`: keep road cells over water and parks plain. Otherwise they get [water and mud terrain](terrain.md), which cost-aware solvers go around |

```sh
amazeing generate --shape hexagon --rows 41 --cols 61 --seed 42 --output hex.maze
amazeing generate --shape square --rows 60 --cols 80 --map town.png --output town.maze
amazeing generate --rows 60 --cols 80 --map town.png --map-kind in-streets --generator prim --output town-maze.maze
amazeing generate --rows 120 --cols 120 --osm-place "Motijheel, Dhaka" --output motijheel.maze
```

`--osm-bbox` and `--osm-place` fetch the area's data from OpenStreetMap (© OpenStreetMap contributors, ODbL) and draw
roads by their class, major and secondary ones counting, with no colours to read; `--map-kind`, `--coverage`,
`--no-water` and `--no-parks` apply. `--map` takes a screenshot or export of any map you may use; amazeing never
fetches map pictures. Roads are
found by colour, small gaps such as labels are bridged, and specks such as icons are dropped. Only the largest
connected part is kept; the program says how many parts it left out. `streets` writes the map as it is and prints
the two cells farthest apart as `start ROW,COL goal ROW,COL`; the other kinds print the seed. `--mask`, `--map`,
`--osm-bbox` and `--osm-place` cannot be used together.

## `report`

Solves a maze file and prints the cells in the route and in a shortest route, the cells the solver visited (for
`dead-end-filling`, the cells it filled in), the time of one solve, and the maze's open cells, dead ends, junctions,
loops and average corridor length, with the shortest route's share of the open cells, turns and branches.
[Algorithms](algorithms.md#texture) defines these measures.

| Option | Meaning |
|---|---|
| `<MAZE>` | Maze file to solve (required) |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | Open cells to join (required) |
| `--solver <NAME>` | Solver (default `dfs`) |
| `--heuristic <NAME>` | Heuristic for a solver that uses one (default `auto`); see [Heuristics](algorithms.md#heuristics) |

A solver that uses a heuristic also prints its name and, for `landmarks`, how long making it ready took. That is not part
of the time, which is a second solve that reuses it. A heuristic that may overestimate on the maze's shape gets a note on standard error.

```sh
amazeing report hex.maze --start 0,0 --goal 40,60 --solver bfs
amazeing report hex.maze --start 0,0 --goal 40,60 --solver a-star --heuristic landmarks
```

## `export`

Draws a maze as a picture. The extension of `--output` picks the format: `.svg` (also a name without one), `.png` or
`.gif`. A GIF animates the solve between the ends, so it needs both, and can draw effects with `--effects`.

| Option | Meaning |
|---|---|
| `<MAZE>` | Maze to draw (required) |
| `-o`, `--output <FILE>` | `.svg`, `.png` or `.gif` file to write (required); an existing file is replaced |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | Ends of a shortest route to draw; they go together |
| `--thin-walls` | Draw passages as cells grown until they meet, leave wall cells out, and draw walls as lines |
| `--wall-width <PIXELS>` | How thick thin walls are, from 0.5 to 10 (default 3); needs `--thin-walls` |
| `--effects <EFFECTS>` | Effects to draw into a GIF, comma-separated (see below); only with a `.gif` output |
| `--strength <AMOUNT>` | How far the effects reach and how strong they are, from 0.5 to 2.0 (default 1); needs `--effects` |

```sh
amazeing export hex.maze -o hex.svg
amazeing export hex.maze -o thin.svg --thin-walls
amazeing export hex.maze -o bold.png --thin-walls --wall-width 6
amazeing export hex.maze -o hex.png --start 0,0 --goal 40,60
amazeing export hex.maze -o solve.gif --start 0,0 --goal 40,60
amazeing export hex.maze -o lit.gif --start 0,0 --goal 40,60 --effects torch,trail,reveal,flow --strength 1.5
```

`--effects` takes the names presets keep. A GIF draws `torch` around the newest cell,
`ripple` as rings of light and shade from newly reached cells, `trail`, `reveal`, `frontier`, `backtrack`, `beacon`, and
`flow`, a band crossing the route from start to goal after the solve, at the GIF's steps per frame; `calm` leaves out the ripples and `flow` and holds the
beacon and the frontier still. A GIF draws the frontier as colour only: its cells turn lighter or darker than their
own colour, without the app's inset door. The beacon lights the open cells beside each end fully and the ring beyond
them at half. `pop` is accepted
but not drawn into GIFs. The removed names `glow`, `magnify`, `ripple-colour`, `ripple-shape` and `gravity-well`, and
their short forms, are rejected. Sizes come
from the picture's shorter side, and time follows the frames, so the same maze always gives the same GIF.

Export every maze in a folder (POSIX shell):

```sh
for maze in assets/maze/included/*.maze; do amazeing export "$maze" -o "$(basename "$maze" .maze).svg"; done
```

Every command exits with a non-zero status and a message when an argument is invalid, a file cannot be read or
written, a cell is not open, there is no path between the two cells, or `--output` is the maze file itself. PNG and GIF
pictures are limited to 40 million pixels.

## Maze files

A maze is a text file. The first line names the shape: `triangle`, `square`, `rhombus`, `hexagon`,
`octagon-square`, `brick`, `cairo`, `herringbone`, `elongated-triangular`, `trihexagonal`, `snub-square`,
`rhombitrihexagonal`, `snub-hexagonal`, `truncated-trihexagonal`, `floret-pentagonal`, `deltoidal`,
`tetrakis-square`, `circular`, `prismatic-pentagonal`, `kisrhombille`, `pythagorean`, `basketweave`, `voronoi` (with a layout seed, as in `voronoi-42`) or `penrose`. `--shape` takes the same names. In a `circular` file each row is a ring, from the
centre out, and a column is a place in it, clockwise from the top; places past the end of a ring are `-1`. In a `penrose` file
each row is a band of the picture, and places without a cell are `-1`.

Some shapes have quirks. Files that name `octagon`, a shape through 0.14, open as `square`. `herringbone` counts columns in tile groups of two cells. On the repeating tilings, one block
of rows and columns holds one repeat of the pattern, so the outline need not be as wide as it is high. `pythagorean`
and `basketweave` cells that share part of an edge are neighbours. `circular`, `voronoi` and `penrose` do not offer the
room-based generators, `cellular` or `mazectric`. The `voronoi` layout seed is separate from the generator's seed.

The first line may carry settings after the name, as `name=value` words; they are kept when the maze is saved, and no
release so far gives any of them a meaning. Each further line is a row of cells separated by spaces:
`1` open, `0` blocked, `-1` outside the maze. `2` (mud) and `3` (water) are open cells that cost 5 and 10 to
enter; see [weighted terrain](terrain.md).

```text
square
 1  1  1
 0  0  1
 1  1  1
```

`assets/maze/included` holds ready-made mazes of every size and most shapes, the ones the app has built in;
[its README](../assets/maze/README.md) gives a start and goal for each.

## Colour scheme files

[Themes](themes.md) describes each key, the built-in themes and the rules they follow. All values are RGB numbers. `color_heat_low` and `color_heat_high`, the ends of the heatmap gradient, and `color_mud` and `color_water` are optional. Thin walls take `color_block`; `color_perimeter` is the outline around the maze. A scheme whose background has a relative luminance of at least 0.4 is light, and the app's panels turn light with it. The files in `assets/scheme/` are ready to use or copy; this is `parchment-night.toml`:

```toml
color_bg = 0x14110d
color_block = 0x2b241b
color_open = 0x938b7d
color_visiting = 0x7fd6cf
color_visiting_peak = 0xfff8eb
color_path = 0x9ee493
color_source = 0xa5a3e9
color_destination = 0xefa464
color_traversed = 0x4c4133
color_perimeter = 0x8a6f55
color_mud = 0x8f6648
color_water = 0x8bc2e9
color_heat_low = 0xa34a3d
color_heat_high = 0xe0cb7e
```

## Shell completions

Scripts for Zsh, Bash, Fish, Elvish and PowerShell are in `contrib/completions/`. Copy the one for your shell to where
it looks for completions, for example `contrib/completions/_amazeing` into a directory on Zsh's `fpath`.
