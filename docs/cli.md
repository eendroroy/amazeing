# Command line guide

[Back to the README](../README.md) · [App guide](gui.md)

The command line opens the app and exports mazes as SVG. Creating, solving and editing are done in the
[app](gui.md).

```text
amazeing [OPTIONS] [COMMAND]
```

| Command | Alias | What it does |
|---|---|---|
| (none) | | Open the app |
| `gui` | `G` | Open the app, optionally on a maze |
| `export` | `E` | Write a maze as SVG without opening a window |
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
| `-o`, `--output <FILE>` | SVG file to write (required); an existing file is replaced |
| `-Z`, `--zoom <NUMBER>` | Drawing size, above zero (default `1`) |
| `--start <ROW,COL>` | One end of a route to draw |
| `--end <ROW,COL>` | The other end |

```sh
amazeing export --maze assets/maze/001_005_005_square.maze --output maze.svg
```

`--start` and `--end` go together and draw a shortest path. Rows and columns count from 0, and both cells must be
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

## Maze files

A maze is a text file. The first line names the shape: `triangle`, `square`, `rhombus`, `hexagon`, `octagon`,
`octagon-square`, `brick`, `cairo` or `herringbone`. Each further line is a row of cells separated by spaces:
`1` open, `0` blocked, `-1` outside the maze.

```text
square
 1  1  1
 0  0  1
 1  1  1
```

## Colour scheme files

All ten values are RGB numbers. The files in `assets/scheme/` are ready to use or copy:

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
```

## Shell completions

`make install` installs the program with completions for Zsh, Bash and Fish; `make install-completions` installs only
the completions. Scripts for those shells, Elvish and PowerShell are in `contrib/completions/`.
