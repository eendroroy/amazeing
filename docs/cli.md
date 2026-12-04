# Command line guide

[Back to the README](../README.md) · [App guide](gui.md)

The command line opens the app, and generates, solves, compares and exports mazes without a window. Editing is done in the
[app](gui.md).

```text
amazeing [OPTIONS] [COMMAND]
```

| Command | Alias | What it does |
|---|---|---|
| (none) | | Open the app |
| `gui` | `G` | Open the app, optionally on a maze |
| `export` | `E` | Write a maze as SVG, PNG or GIF without opening a window |
| `generate` | `M` | Write a new maze file |
| `solve` | `S` | Solve a maze file and print statistics |
| `compare` | `C` | Average measures or solver results over many seeds |
| `help` | | Show help; `amazeing <command> --help` also works |

## Options for every command

| Option | Meaning |
|---|---|
| `-C`, `--colors <FILE>` | Colour scheme file (TOML) |
| `-P`, `--show-perimeter` | Draw the maze boundary |

`-h`/`--help` and `-V`/`--version` are also available.

## `gui`

| Option | Meaning |
|---|---|
| `-m`, `--maze <FILE>` | Maze to open |

```sh
amazeing gui --maze assets/maze/018_050_070_hexagon.maze
```

```sh
amazeing --colors assets/scheme/parchment.toml --show-perimeter
```

## `export`

| Option | Meaning |
|---|---|
| `-m`, `--maze <FILE>` | Maze to draw (required) |
| `-o`, `--output <FILE>` | `.svg`, `.png` or `.gif` file to write (required); an existing file is replaced |
| `--frames <N>` | Most frames of a GIF (default `200`) |
| `-Z`, `--zoom <NUMBER>` | Drawing size, above zero (default `1`) |
| `--start <ROW,COL>` | One end of a route to draw |
| `--end <ROW,COL>` | The other end |
| `--solver <NAME>` | Solver that finds the route (default `bfs`) |

```sh
amazeing export --maze assets/maze/001_005_005_square.maze --output maze.svg
```

`--start` and `--end` go together and draw a route, a shortest one with the default solver. Rows and columns count from 0, and both cells must be
open:

```sh
amazeing export --maze assets/maze/001_005_005_square.maze --output solved.svg --start 0,0 --end 4,4
```

Export every maze in a folder (POSIX shell):

```sh
for maze in assets/maze/*.maze; do amazeing export -m "$maze" -o "$(basename "$maze" .maze).svg"; done
```

The command exits with a non-zero status and a message when an argument is invalid, a file cannot be read or written,
there is no path between the two cells, or `--output` is the maze file itself.

## `generate`

| Option | Meaning |
|---|---|
| `-o`, `--output <FILE>` | Maze file to write (required); an existing file is replaced |
| `--rows <N>`, `--cols <N>` | Area to cover, 1 to 1000 (required) |
| `--shape <NAME>` | Cell shape (default `square`); for `circular` the smaller of rows and cols is about the width |
| `--generator <NAME>` | `dfs` (default), `bfs`, `prim`, `kruskal`, `growing-tree`, `hunt-and-kill`, `beam-search`, `a-star`, `random-walk`, `loop-erased-walk`, `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `growing-forest`, `cellular`, `mazectric`, `spiral`, `unicursal` ([limits](algorithms.md#generators)) |
| `--seed <N>` | Repeat a maze; without it a new seed is drawn |
| `--mask <FILE>` | PNG whose dark pixels give the maze its outline |
| `--source <ROW,COL>` | Cell to grow from, repeatable (default: the middle) |
| `--destination <ROW,COL>` | Target for `beam-search`; required for `a-star` |
| `--heuristic`, `--jumble`, `--weighting` | Settings of `a-star` and `beam-search` |
| `--extra-loops <N>` | Open up to this many extra routes |
| `--braid <PERCENT>` | Remove about this share of the dead ends, adding loops (default `0`) |
| `--sparse <PERCENT>` | Take back this share of the open cells from the ends of dead ends (default `0`) |
| `--mix <PERCENT>` | How often `growing-tree` and `growing-forest` extend their newest cell (default `50`) |
| `--gif <FILE>` | Also write an animation of the generation |
| `-Z`, `--zoom`, `--frames` | Size (default `0.5`) and frame limit (default `200`) of that GIF |

The seed used is printed as `seed <N>`:

```sh
amazeing generate --shape hexagon --rows 41 --cols 61 --seed 42 --output hex.maze
```

## `solve`

The generators and solvers, with their short aliases, are described in [Algorithms](algorithms.md).

| Option | Meaning |
|---|---|
| `-m`, `--maze <FILE>` | Maze to solve (required) |
| `--start <ROW,COL>`, `--end <ROW,COL>` | Open cells to join (required) |
| `--solver <NAME>` | `dfs` (default), `bfs`, `greedy-best-first`, `beam-search`, `a-star`, `dead-end-filling`, `wall-follower`, `bidirectional-bfs`, `weighted-a-star`, `bidirectional-a-star`, `tremaux`, `flood-fill`, `ida-star`, `left-wall-follower`, `random-mouse`, `pledge`, `chain`, `cul-de-sac-filling`, `blind-alley-filling`, `flood-all-shortest`, `fringe-search` |
| `--heuristic <NAME>` | Guide for the distance-guided solvers |
| `--weight <N>` | How strongly `weighted-a-star` follows its guide, 1 to 10 (default `2`); no effect with the default `dijkstra` heuristic |
| `-o`, `--output <FILE>`, `-Z`, `--zoom` | Also write an SVG with the route |
| `--heatmap <order\|distance>` | Colour the SVG by visit order or distance (needs `--output`) |

```sh
amazeing solve --maze assets/maze/001_005_005_square.maze --start 0,0 --end 4,4 --solver a-star
```

It prints the cells in the route and in a shortest route, the cells the solver visited (for `dead-end-filling`, the
cells it filled in), the time of one solve, and the maze's open cells, dead ends, junctions, loops and average corridor
length, with the shortest route's share of the open cells, turns and branches. [Algorithms](algorithms.md#texture)
defines these measures.

## `compare`

Builds mazes from a list of seeds and prints averages, one row for each generator:

```sh
amazeing compare --seeds 30
```

Naming solvers prints one row for each generator and solver instead: how often a route was found, its length against a
shortest one, and the share of open cells visited. Both ends are the first and last open cells.

```sh
amazeing compare --generator dfs,prim --solver bfs,a-star --csv
```

| Option | Meaning |
|---|---|
| `--shape` | Cell shape (default `square`) |
| `--rows`, `--cols` | Size (default `41` by `41`) |
| `--generator <LIST>` | Generators, separated by commas (default: all that accept the shape) |
| `--solver <LIST>` | Solvers, separated by commas |
| `--seeds <N>` | Number of mazes for each generator (default `20`) |
| `--first-seed <N>` | The first seed; the rest follow it (default `1`) |
| `--heuristic` | Distance estimate for generators and solvers that use one |
| `--csv` | Print comma-separated values |

The same options print the same table.

## Pictures

The extension of `export --output` picks the format. A GIF animates the solve between `--start` and `--end`:

```sh
amazeing export -m maze.maze -o solve.gif --start 0,0 --end 40,60 --solver a-star -Z 0.4
```

PNG and GIF pictures are limited to 40 million pixels; lower `--zoom` for large mazes.

## Maze files

A maze is a text file. The first line names the shape: `triangle`, `square`, `rhombus`, `hexagon`, `octagon`,
`octagon-square`, `brick`, `cairo`, `herringbone`, `elongated-triangular`, `trihexagonal`, `snub-square`,
`rhombitrihexagonal`, `snub-hexagonal`, `truncated-trihexagonal`, `floret-pentagonal`, `deltoidal`,
`tetrakis-square`, `circular`, `prismatic-pentagonal`, `kisrhombille`, `pythagorean`, `basketweave`, `voronoi` (with a layout seed, as in `voronoi-42`) or `penrose`. `--shape` takes the same names. In a `circular` file each row is a ring, from the
centre out, and a column is a place in it, clockwise from the top; places past the end of a ring are `-1`. In a `penrose` file
each row is a band of the picture, and places without a cell are `-1`.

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

## Colour scheme files

All values are RGB numbers. `color_heat_low` and `color_heat_high`, the ends of the heatmap gradient, and `color_mud` and `color_water` are optional. The files in `assets/scheme/` are ready to use or copy:

```toml
color_bg = 0x100e0b
color_block = 0x24231e
color_open = 0x7b766b
color_visiting = 0x7abe77
color_visiting_peak = 0xffffe8
color_path = 0xd78f9e
color_source = 0xbe966f
color_destination = 0x8aafbe
color_traversed = 0x3a382f
color_perimeter = 0x8e897a
color_heat_low = 0x4b2e83
color_heat_high = 0x4fd1a5
color_mud = 0x8a6a3f
color_water = 0x2f6fb0
```

## Shell completions

`make install` installs the program with completions for Zsh, Bash and Fish; `make install-completions` installs only
the completions. Scripts for those shells, Elvish and PowerShell are in `contrib/completions/`.
