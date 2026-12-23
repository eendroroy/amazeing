# Command line guide

[Documentation](../README.md) · [Command examples](../guide/10-cli.md) · [App guide](gui.md)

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
| `export` | no | Draw a maze as SVG, PNG, GIF or PDF, or write it as a micromouse map |
| `list` | no | List the shapes, generators, solvers or themes, with what each is |
| `theme-preview` | no | Draw a theme preview as SVG |
| `shape-preview` | no | Draw a shape preview as SVG |
| `maze-preview` | no | Draw a maze preview as SVG |
| `help` | no | Show help; `amazeing <command> --help` also works |

`-h`/`--help` and `-V`/`--version` are also available.

## Options for every command

| Option | Meaning |
|---|---|
| `-C`, `--colors <FILE>` | Colour scheme file (TOML); in the app it is offered as the theme `custom`, and `export` draws with it |
| `-q`, `--quiet` | Print no notes on standard error, and no `seed` and `difficulty` lines after `generate`; errors still show |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Done; the window closed normally |
| 2 | Refused: a bad option or value, a file that cannot be read or written, a grid or method that cannot be used, or a solver that found no route. The reason is on standard error |

## Open the app

```sh
amazeing
amazeing assets/maze/medium-hexagon-perfect-50x70.maze
amazeing --colors assets/theme/parchment-night.toml assets/maze/demo-square-ring-5x5.maze
```

## `build`

Opens the Build tab with the form filled in and a blank grid shown. With both `--start` and `--goal` the maze is also
made, as **Generate** does; with fewer, the window waits for you to pick them.

| Option | Meaning |
|---|---|
| `--shape <NAME>` | Cell shape; without it the last one used |
| `--wrap <WRAP>` | `none`, `horizontal` (left and right edges join: a cylinder) or `both` (a torus), for square, hexagon and triangle grids; without it the last one used. See [wrapped grids](algorithms.md#wrapped-grids) |
| `--weave <PERCENT>` | 0 to 100: lay tunnels under about that share of the places where one fits, on a flat square or hexagon grid; without it the last one used. See [weave crossings](algorithms.md#weave-crossings) |
| `--floors <N>` | 1 to 8: stack that many floors joined by stairs, on a flat square or hexagon grid; without it the last one used. See [floors](algorithms.md#floors) |
| `--stairs <N>` | 1 to 20 stairs between each floor and the next; without it the last one used |
| `--outline <SHAPE>`, `--text <LETTERS>` | Set Build's **Outline** to `heart`, `star`, `circle`, or these letters |
| `--symmetry <HOW>` | `none`, `mirrored` or `half-turn`: make one half and copy it onto the other, on a whole, flat grid of one floor; without it the last one used. See [symmetric mazes](algorithms.md#symmetric-mazes) |
| `--rows <N>`, `--cols <N>` | Area to cover, 1 to 1000 |
| `--generator <NAME>` | `dfs`, `bfs`, `prim`, `kruskal`, `growing-tree`, `hunt-and-kill`, `beam-search`, `a-star`, `random-walk`, `loop-erased-walk`, `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `growing-forest`, `cellular`, `mazectric`, `spiral`, `unicursal`, `houston`, `gradient`, `edge-kruskal`, `fractal`, `bsp`, `ant`, `drunkards-walk`, `origin-shift` ([limits](algorithms.md#generators)) |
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
amazeing solve assets/maze/demo-square-ring-5x5.maze --start 0,0 --goal 4,4
amazeing solve assets/maze/medium-hexagon-perfect-50x70.maze --start 1,1 --goal 48,68 --solver a-star,bfs,dfs
amazeing solve maze.maze --start 0,0 --goal 40,60 --solver a-star --watch
amazeing solve maze.maze --start 0,0 --goal 40,60 --solver a-star,a-star --heuristic dijkstra,landmarks
amazeing solve maze.maze --start 0,0 --goal 40,60 --stats
```

## `generate`

Writes a new maze file, growing it from the middle, and prints the seed used as `seed <N>`. A generator that needs a
goal, such as `a-star`, is made with `build`. A `.pdf` output is a [printable sheet](#printable-sheets) instead.

| Option | Meaning |
|---|---|
| `-o`, `--output <FILE>` | Maze file to write (required); an existing file is replaced |
| `--rows <N>`, `--cols <N>` | Area to cover, 1 to 1000 (required) |
| `--shape <NAME>` | Cell shape (default `square`); for `circular` the smaller of rows and cols is about the width |
| `--wrap <WRAP>` | `none` (default), `horizontal` (left and right edges join: a cylinder) or `both` (a torus); square, hexagon and triangle grids, at least 4 columns, and on a torus at least 4 rows, a whole number of the shape's row pattern (2 for hexagons, 4 for triangle rows as laid out). See [wrapped grids](algorithms.md#wrapped-grids) |
| `--weave <PERCENT>` | 0 (default) to 100: lay tunnels under about that share of the places where one fits, so passages cross; flat square and hexagon grids only, refused otherwise. See [weave crossings](algorithms.md#weave-crossings) |
| `--floors <N>` | 1 (default) to 8: stack that many floors of `--rows` by `--cols`, joined by stairs; flat square and hexagon grids only, refused otherwise, as are generators that need a plain grid. See [floors](algorithms.md#floors) |
| `--stairs <N>` | 1 (default) to 20 stairs between each floor and the next; more make loops |
| `--outline <SHAPE>` | `heart`, `star` or `circle`: cut the grid to that shape, fitted with a small margin; not with `--wrap` or `--floors` |
| `--text <LETTERS>` | Cut the grid to these letters (up to 24), joined by a bar along their foot; not with `--outline`, `--wrap` or `--floors` |
| `--symmetry <HOW>` | `none` (default), `mirrored` or `half-turn`: make one half and copy it onto the other, growing it from the middle of the first half. Whole, flat grids of one floor without `--weave`; not every shape can; `half-turn` on `square` needs an odd number of rows or columns; refused otherwise. See [symmetric mazes](algorithms.md#symmetric-mazes) |
| `--generator <NAME>` | Generator (default `dfs`) |
| `--seed <N>` | Repeat a maze; without it a new seed is drawn |
| `--difficulty <LEVEL>` | `easy`, `medium`, `hard` or `expert`: try up to 32 seeds, from `--seed` on, for a maze of that [difficulty](algorithms.md#difficulty), walked from the middle to the farthest cell; prints `difficulty <SCORE> (<LEVEL>)` after the seed, and a note on standard error when no seed reached it |
| `--count <N>` | Mazes to make, 1 (default) to 500, one seed each from `--seed` on; more than one needs a `.pdf` output |
| `--paper`, `--per-page`, `--solution` | Layout of a `.pdf` output; see [printable sheets](#printable-sheets) |

```sh
amazeing generate --shape hexagon --rows 41 --cols 61 --seed 42 --output hex.maze
amazeing generate --rows 31 --cols 31 --generator prim --difficulty expert --output hard.maze
amazeing generate --shape hexagon --rows 40 --cols 60 --wrap both --output torus.maze
amazeing generate --rows 15 --cols 15 --seed 1 --count 12 --per-page 2x2 --solution --output worksheet.pdf
```

## `report`

Solves a maze file and prints the cells in the route and in a shortest route, the cells the solver visited (for
`dead-end-filling`, the cells it filled in), the time of one solve, and the maze's open cells, dead ends, junctions,
loops and average corridor length, with the shortest route's share of the open cells, turns and branches, and the
walk's [difficulty](algorithms.md#difficulty) as `<SCORE> (<LEVEL>)`. [Algorithms](algorithms.md#texture) defines
these measures.

| Option | Meaning |
|---|---|
| `<MAZE>` | Maze file to solve (required) |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | Open cells to join (required) |
| `--solver <NAME>` | Solver (default `dfs`) |
| `--heuristic <NAME>` | Heuristic for a solver that uses one (default `auto`); see [Heuristics](algorithms.md#heuristics) |
| `--json` | Print one JSON object instead: `solver`, `path_cells`, `shortest`, `cells_visited`, `time_ms`, `open_cells`, `dead_ends`, `junctions`, `loops`, `corridor`, `solution_share` (percent), `solution_turns`, `branches`, and when they apply `heuristic`, `preparing_ms`, `route_cost`, `cheapest_cost` and `difficulty` (`level`, `score`) |

A solver that uses a heuristic also prints its name and, for `landmarks`, how long making it ready took. That is not part
of the time, which is a second solve that reuses it. A heuristic that may overestimate on the maze's shape gets a note on standard error.

```sh
amazeing report hex.maze --start 0,0 --goal 40,60 --solver bfs
amazeing report hex.maze --start 0,0 --goal 40,60 --solver a-star --heuristic landmarks
amazeing report hex.maze --start 0,0 --goal 40,60 --json
```

## `list`

Prints one kind of item a line: its name as the options take it, its group, and what it is.

| Argument | Meaning |
|---|---|
| `shapes` | Cell shapes with their family |
| `generators` | Generators with their group and the kind of maze they make, and whether they need a goal |
| `solvers` | Solvers with their group and what they find |
| `themes` | Built-in themes: id, category key (`night`, `single_hue`, `high_contrast`, `e_ink`, `light`) and name key |
| `--json` | Print a JSON array of objects with `name`, `family` or `group`, and `about` where there is one; themes give `id`, `name`, `category` and `tone` (`dark` or `light`) |

```sh
amazeing list generators
amazeing list shapes --json
```

## `theme-preview`

Draws a theme preview as SVG: the sample maze `small-square-loops-31x31` solved, part way through a search, as a
heatmap and with a snake heading for food, with every colour key named below. Prints each file written.

| Option | Meaning |
|---|---|
| `FILE` | A scheme file to preview, named by its `name` key, else its file name; without it, every built-in theme |
| `-o`, `--output <PATH>` | With `FILE`, the SVG to write; without it, the folder. Default: `docs/assets/themes/` |
| `--here` | Write into the current folder instead; not with `--output` |

Folders are made when missing. A file that cannot be read or is not a valid scheme is refused, as with `--colors`.

```sh
amazeing theme-preview                               # every built-in theme -> docs/assets/themes/<name_key>.svg
amazeing theme-preview -o out/themes                 # every built-in theme -> out/themes/<name>.svg
amazeing theme-preview my.toml --here                # -> ./my.svg
amazeing theme-preview my.toml -o previews/mine.svg
```

## `shape-preview`

Draws a shape preview as SVG: a 10 by 10 maze in the shape, made by depth-first search from a fixed seed, with the
route between its farthest ends, in the `--colors` theme or the default one. Prints each file written. The pictures in
[Shapes](shapes.md) come from it.

| Option | Meaning |
|---|---|
| `SHAPE` | A shape to preview, as `--shape` takes it; without it, every shape |
| `-o`, `--output <PATH>` | With `SHAPE`, the SVG to write; without it, the folder. Default: `docs/assets/shapes/` |
| `--here` | Write into the current folder instead; not with `--output` |

```sh
amazeing shape-preview                     # every shape -> docs/assets/shapes/<name>.svg
amazeing shape-preview cairo --here        # -> ./cairo.svg
amazeing shape-preview hexagon -o hex.svg
```

## `maze-preview`

Draws a maze preview as SVG: the maze solved by breadth-first search from its first open cell to its last, in the
`--colors` theme or the default one, with thin walls and the cells of each colour merged so large mazes stay small. Prints each file written. [Sample mazes](../examples/mazes.md#pictures) says how to
draw every sample.

| Option | Meaning |
|---|---|
| `MAZE` | A maze file, or a built-in sample by name, with or without `.maze`; without it, every built-in sample |
| `-o`, `--output <PATH>` | With `MAZE`, the SVG to write; without it, the folder. Default: `docs/assets/mazes/` |
| `--here` | Write into the current folder instead; not with `--output` |

```sh
amazeing maze-preview                                  # every sample -> docs/assets/mazes/<name>.svg
amazeing maze-preview demo-square-spiral-10x10 --here  # -> ./demo-square-spiral-10x10.svg
amazeing maze-preview my.maze -o my.svg
```

## `export`

Draws a maze as a picture. The extension of `--output` picks the format: `.svg` (also a name without one), `.png`,
`.gif`, `.pdf` (a [printable sheet](#printable-sheets)) or `.txt` (a [micromouse map](#micromouse-maps)). A GIF animates the solve between the ends, so it needs both, and can draw effects with `--effects`.

| Option | Meaning |
|---|---|
| `<MAZE>` | Maze to draw (required) |
| `-o`, `--output <FILE>` | `.svg`, `.png`, `.gif`, `.pdf` or `.txt` file to write (required); an existing file is replaced |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | Ends of a shortest route to draw; they go together |
| `--thin-walls` | Draw passages as cells grown until they meet, leave wall cells out, and draw walls as lines |
| `--walls-only` | Draw faint passage-coloured interiors and full-colour closed-boundary walls; SVG, PNG and GIF only; excludes `--thin-walls` |
| `--wall-width <PIXELS>` | Wall line thickness, from 0.5 to 10 (default 3); needs `--thin-walls` or `--walls-only` |
| `--no-seam-marks` | Leave out the coloured bars that pair up passages across a [wrapped grid](algorithms.md#wrapped-grids)'s edges |
| `--effects <EFFECTS>` | Effects to draw into a GIF, comma-separated (see below); only with a `.gif` output |
| `--strength <AMOUNT>` | How far the effects reach and how strong they are, from 0.5 to 2.0 (default 1); needs `--effects` |

```sh
amazeing export hex.maze -o hex.svg
amazeing export hex.maze -o thin.svg --thin-walls
amazeing export hex.maze -o bold.png --thin-walls --wall-width 6
amazeing export hex.maze -o coloured-walls.svg --walls-only --wall-width 6
amazeing export hex.maze -o hex.png --start 0,0 --goal 40,60
amazeing export hex.maze -o solve.gif --start 0,0 --goal 40,60
amazeing export hex.maze -o lit.gif --start 0,0 --goal 40,60 --effects torch,trail,reveal,flow --strength 1.5
amazeing export hex.maze -o print.pdf --paper letter --start 0,0 --goal 40,60 --solution
amazeing export rooms.maze -o rooms.txt   # a micromouse map
```

`--effects` takes the names presets keep. A GIF draws `torch` around the newest cell,
`ripple` as rings of light and shade from newly reached cells, `trail`, `reveal`, `frontier`, `backtrack`, `beacon`, and
`flow`, a band crossing the route from start to goal after the solve, at the GIF's steps per frame; `calm` leaves out the ripples and `flow` and holds the
beacon and the frontier still. A GIF draws the frontier as colour only: its cells turn lighter or darker than their
own colour, without the app's inset door. The beacon lights the open cells beside each end fully and the ring beyond
them at half. The command accepts `pop` and `cell-transitions` for preset compatibility. GIFs omit both.
The removed names `glow`, `magnify`, `ripple-colour`, `ripple-shape` and `gravity-well`, and their short forms, are
rejected. Sizes come from the picture's shorter side, and time follows the frames, so the same maze always gives
the same GIF.

Export every maze in a folder (POSIX shell):

```sh
for maze in assets/maze/*.maze; do amazeing export "$maze" -o "$(basename "$maze" .maze).svg"; done
```

### Printable sheets

A `.pdf` output of `export` or `generate` lays mazes out for printing, in black lines on white with the start and
goal as green and red dots. Each maze has a caption below it; one made by `generate` also has its
[maze code](gui.md#maze-code), as text and as a QR code, which opens the same maze in the window. To keep that
promise, `generate` makes a sheet's mazes with Build's usual settings, which a `.maze` output of the same seed need
not share for generators that leave loops.

| Option | Meaning |
|---|---|
| `--paper <PAPER>` | `a4` (default) or `letter` |
| `--per-page <COLSxROWS>` | Mazes across and down each page, 1 to 6 each (default `1x1`) |
| `--solution` | After the mazes, the same pages again with each route from start to goal; `export` needs `--start` and `--goal` |

These options are refused for any other output.

Every command exits with a non-zero status and a message when an argument is invalid, a file cannot be read or
written, a cell is not open, there is no path between the two cells, or `--output` is the maze file itself. PNG and GIF
pictures are limited to 40 million pixels.

## Maze files

A maze is a text file. The first line names the shape: `triangle`, `square`, `rhombus`, `hexagon`,
`octagon-square`, `brick`, `cairo`, `herringbone`, `elongated-triangular`, `trihexagonal`, `snub-square`,
`rhombitrihexagonal`, `snub-hexagonal`, `truncated-trihexagonal`, `floret-pentagonal`, `deltoidal`,
`tetrakis-square`, `circular`, `prismatic-pentagonal`, `kisrhombille`, `pythagorean`, `basketweave`, `voronoi` (with a layout seed, as in `voronoi-42`), `penrose` or `ammann-beenker`. `--shape` takes the same names. In a `circular` file each row is a ring, from the
centre out, and a column is a place in it, clockwise from the top; places past the end of a ring are `-1`. In a `penrose` file
each row is a band of the picture, and places without a cell are `-1`. `ammann-beenker` files also use row bands with
`-1` for void places.

Some shapes have quirks. Files that name `octagon`, a shape through 0.14, open as `square`. `herringbone` counts columns in tile groups of two cells. On the repeating tilings, one block
of rows and columns holds one repeat of the pattern, so the outline need not be as wide as it is high. `pythagorean`
and `basketweave` cells that share part of an edge are neighbours. `circular`, `voronoi`, `penrose` and
`ammann-beenker` do not offer the
room-based generators, `cellular` or `mazectric`. The `voronoi` layout seed is separate from the generator's seed.

The first line may carry settings after the name, as `name=value` words; they are kept when the maze is saved.
`wrap=horizontal` or `wrap=both` makes a square, hexagon or triangle grid [wrap](algorithms.md#wrapped-grids), as
`square wrap=both`; a value that is unknown or does not fit the shape and size opens the grid flat.
`weave=4,7a/9,2d` lists the [bridges](algorithms.md#weave-crossings) of a square or hexagon grid; ones that do not fit are left
out. `floors=3` stacks the rows into three [floors](algorithms.md#floors), and
`stairs=2,5/13,11` lists their stairs. No other setting has a meaning yet. Files from 0.7 and before carry
the maze's outline (`rectangle`, `triangle`, `hexagon` or `circle`) on a line of its own before the shape; it is
read past, as the cells already hold the outline. Each further line is a row of cells separated by spaces:
`1` open, `0` blocked, `-1` outside the maze. `2` (mud) and `3` (water) are open cells that cost 5 and 10 to
enter; see [weighted terrain](terrain.md).

```text
square
 1  1  1
 0  0  1
 1  1  1
```

`assets/maze` holds ready-made mazes of every size and most shapes, the ones the app has built in;
[docs/examples/mazes.md](../examples/mazes.md) gives a start and goal for each.

### Micromouse maps

Every command that reads a maze file also reads the text maps of micromouse contests and of the
[`mms`](https://github.com/mackorone/mms) simulator, told apart by the first line. A room is four characters wide and
two lines tall:

```text
+---+---+---+
|       |   |
+   +---+   +
|   |       |
+   +   +---+
|           |
+---+---+---+
```

Posts are `+` or `o`; between them any other character than a space is a wall. Walls are cells here, so 16 × 16 rooms
open as a `square` maze of 33 × 33 cells. In the app the start is the room marked `S`, otherwise the bottom left one,
and the goal the room marked `G`, otherwise one in the middle; of several, the one nearest the start. A map with lines of
different lengths, without its bottom wall or with a gap in the outer wall is refused, naming the line.

`export` writes a map to a `.txt` file, and **Save as…** in the app does too. It takes flat square mazes laid out in
rooms: open cells on every other row and column, with walls where their corners meet, as `eller`, `wilson` and the
other room-based generators make them. Mazes with terrain, weave, floors, wrapped edges or an outline are refused. The map
gets the outer walls the maze lacks, and any opening in them is closed. `--start`, `--goal` and the wall options do not
apply. `generate` always writes a maze file.

## Colour scheme files

[Themes](themes.md) describes each key, the built-in themes and the rules they follow. All values are RGB numbers. `color_heat_low` and `color_heat_high`, the ends of the heatmap gradient, and `color_mud` and `color_water` are optional. Thin walls take `color_block`; `color_perimeter` is the outline around the maze. A scheme whose background has a relative luminance of at least 0.4 is light, and the app's panels turn light with it. The files in `assets/theme/` are ready to use or copy; this is `parchment-night.toml`:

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
