# Plan: a CLI that opens app views

Status: built.

Commands named after the app's tabs open the window, ready with the data given. A few other commands do work without
it. Rows and columns count from 0. Sample mazes are in `assets/maze/`, colour schemes in `assets/scheme/`.

```text
amazeing [FILE]                 open the app
amazeing build  [OPTIONS]       open Build
amazeing solve  FILE [OPTIONS]  open Solve
amazeing play   [FILE] [OPTIONS] open Play
amazeing generate -o FILE --rows N --cols N [OPTIONS]   no window
amazeing report   FILE --start R,C --goal R,C [OPTIONS] no window
amazeing export   FILE -o OUT [OPTIONS]                 no window
amazeing help [COMMAND]         also: -h, --help, -V, --version
```

## Option for every command

| Option | Meaning |
|---|---|
| `-C`, `--colors <FILE>` | Colour scheme file (TOML), offered as the theme "custom"; `export` draws with it too |

## Commands that open the window

### `amazeing [FILE]`

Opens the app. With a maze file it opens on that maze; without one it shows a blank grid from the last settings.

```bash
amazeing
amazeing assets/maze/018_050_070_hexagon.maze
amazeing --colors assets/scheme/parchment.toml assets/maze/001_005_005_square.maze
```

### `build`

Opens the Build tab with the form filled in and a blank grid shown. Giving both `--start` and `--goal` also generates
the maze, as Generate does; with fewer the window waits for them to be picked.

| Option | Meaning |
|---|---|
| `--shape <NAME>` | Cell shape (default: the one last used) |
| `--rows <N>`, `--cols <N>` | Area to cover, 1 to 1000 |
| `--generator <NAME>` | Generator to use |
| `--seed <N>` | Repeat a maze: the same seed and settings give the same result |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | The two ends; both are needed to generate |
| `--routes <N>` | Alternate routes between the ends besides the first, 0 to 10 (a soft limit) |
| `--watch` | Animate the generation |

```bash
amazeing build --shape hexagon --rows 41 --cols 61 --generator prim
amazeing build --shape square --rows 31 --cols 31 --start 0,0 --goal 30,30 --seed 42
amazeing build --rows 41 --cols 41 --start 0,0 --goal 40,40 --routes 3 --watch
```

### `solve`

Opens the Solve tab on a maze file. With `--start` and `--goal` it solves at once and shows the route and its summary.
Several solvers are compared side by side.

| Option | Meaning |
|---|---|
| `FILE` | Maze to open (required) |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | Open cells to join |
| `--solver <LIST>` | One solver, or up to nine separated by commas; the first is the chosen one and the rest are compared |
| `--watch` | Animate the run |
| `--stats` | Open the statistics window |

```bash
amazeing solve assets/maze/001_005_005_square.maze --start 0,0 --goal 4,4
amazeing solve assets/maze/018_050_070_hexagon.maze --start 0,0 --goal 49,69 --solver a-star,bfs,dfs
amazeing solve maze.maze --start 0,0 --goal 40,60 --solver a-star --watch
amazeing solve maze.maze --start 0,0 --goal 40,60 --stats
```

### `play`

Opens the Play tab. With both ends it starts the walk. A maze comes either from a file or from a challenge code.

| Option | Meaning |
|---|---|
| `FILE` | Maze to play; not needed with `--code` |
| `--code <CODE>` | Open a shared challenge; it brings its own ends |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | Ends of the walk |
| `--keys <N>` | Keys to collect before the goal counts |
| `--chaser <SOLVER>` | An enemy that follows the walker, using this solver |
| `--rival <SOLVER>` | A solver walking against the player |
| `--fog [RADIUS]` | Hide cells beyond the radius (default 4) |

```bash
amazeing play maze.maze --start 0,0 --goal 40,60
amazeing play maze.maze --start 0,0 --goal 40,60 --keys 3 --chaser bfs --rival a-star --fog 4
amazeing play --code CODE
```

## Commands without the window

These print or write files and exit with a non-zero status and a message when something is wrong.

### `generate`

Writes a new maze file and prints `seed <N>`, so an unseeded run can be repeated. It picks the middle cell as the
source and needs no ends.

| Option | Meaning |
|---|---|
| `-o`, `--output <FILE>` | Maze file to write (required); an existing file is replaced |
| `--rows <N>`, `--cols <N>` | Area to cover, 1 to 1000 (required) |
| `--shape <NAME>` | Cell shape (default `square`) |
| `--generator <NAME>` | Generator (default `dfs`) |
| `--seed <N>` | Repeat a maze |

```bash
amazeing generate -o hex.maze --shape hexagon --rows 41 --cols 61 --seed 42
```

### `report`

Solves a maze file and prints numbers: the cells in the route and in a shortest route, the cells visited, the time, and
the maze's open cells, dead ends, junctions, loops and corridor length. This is today's headless `solve`.

| Option | Meaning |
|---|---|
| `FILE` | Maze to solve (required) |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | Open cells to join (required) |
| `--solver <NAME>` | Solver (default `dfs`) |

```bash
amazeing report hex.maze --start 0,0 --goal 40,60 --solver bfs
```

### `export`

Draws a maze as a picture. The extension of `--output` picks the format: `.svg` (also for no extension), `.png`, or
`.gif`, which animates a solve and so needs both ends. With both ends the other formats show a shortest route.

| Option | Meaning |
|---|---|
| `FILE` | Maze to draw (required) |
| `-o`, `--output <FILE>` | `.svg`, `.png` or `.gif` file to write (required); an existing file is replaced; it may not be the maze file |
| `--start <ROW,COL>`, `--goal <ROW,COL>` | Ends of a route to draw; they go together |

```bash
amazeing export hex.maze -o hex.svg
amazeing export hex.maze -o hex.png --start 0,0 --goal 40,60
amazeing export hex.maze -o solve.gif --start 0,0 --goal 40,60
```

Export every maze in a folder (POSIX shell):

```bash
for maze in assets/maze/*.maze; do amazeing export "$maze" -o "$(basename "$maze" .maze).svg"; done
```

### `help`

`amazeing help`, `amazeing help <command>` and `<command> --help` show usage. `-V`, `--version` prints the version.

## What goes away

- The `gui` and `compare` commands, and the short aliases (`G`, `E`, `M`, `S`, `C`).
- The advanced generation and solving flags (masks, sources, heuristics, jumble, weighting, braid, sparse, mix, GIF
  options, zoom, frames, heatmap); those settings stay in the app.
- `--end` becomes `--goal`, matching the app.
- `-m` for the maze: the maze is now a plain argument.

## Steps

1. **Arguments:** rewrite `src/cli/args.rs` around the commands above.
2. **Launch request:** give `gui::Options` a `Launch` value (`Open`, `Build`, `Solve` or `Play`) in place of the lone
   maze.
3. **Applying it:** after `App::new`, fill the forms and call what the buttons already call, so there is no second code
   path.
4. **Errors:** check files, cells and solver counts before the window opens, and report problems in the terminal.
5. **Settings:** command-line values apply to that run and override remembered ones.
6. **Cleanup:** delete `src/engine/compare.rs` and `src/app/compare.rs`; update tests, shell completions (`make
   completions`), `README.md`, `docs/cli.md`, `docs/gui.md` and the changelog. The texture table in
   `docs/algorithms.md` tells readers to run `compare`, and needs new wording.

## Choices to confirm

- **`solve` opens the window**, so the headless version is renamed `report`. Existing scripts using `solve` would break.
- **`--colors` stays** on the window commands, as it is the only way to load a custom colour file.
- **`--show-perimeter` goes**, since it is in the View menu. Exported pictures would then have no boundary option.
- **The web version is left out.** The same choices could later come from the page address.
