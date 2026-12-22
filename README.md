# amazeing

**Build, solve and watch mazes come alive.**

A maze generator, solver and editor with animated visualization, for the desktop, the browser and the command line.

[![Crates.io](https://img.shields.io/crates/v/amazeing.svg)](https://crates.io/crates/amazeing)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)
[![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-orange.svg)](https://www.rust-lang.org)
[![Try it online](https://img.shields.io/badge/try%20it-in%20your%20browser-brightgreen.svg)](https://eendroroy.github.io/amazeing/app/)

![A maze being generated](contrib/image/title_animation_1.gif)
![A maze being solved](contrib/image/title_animation_2.gif)
![Effects during a solve](contrib/image/title_animation_3.gif)

**[Try it in your browser](https://eendroroy.github.io/amazeing/app/)**: nothing to install.

## Contents

- [Features](#features)
- [Quick start](#quick-start)
- [Usage](#usage)
- [Shapes](#shapes)
- [Algorithms](#algorithms)
- [Themes and effects](#themes-and-effects)
- [Demo videos](#demo-videos)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)

## Features

- **Make mazes** with 31 generators on 25 cell shapes, from squares and hexagons to circles, Voronoi cells, and
  the aperiodic Penrose and Ammann–Beenker tilings. The same seed always makes the same maze.
- **Solve them** with 27 solvers, from simple wall followers to A* with smart heuristics, and see the route at once.
- **Play them yourself**: walk from start to goal by keys, clicks, taps or swipes, with hints, fog and a best score per maze.
- **Rate the difficulty** of a maze, or ask for an Easy, Medium, Hard or Expert one.
- **Wrap the grid** into a cylinder or a torus: passages leave one edge and come back at the other.
- **Weave** square and hexagon mazes: passages cross over and under each other on bridges.
- **Race up to nine solvers** side by side, or overlay two searches to see where they differ.
- **Watch every step**: pause, step forward or back, change speed, and add effects such as torches, trails and ripples.
- **Draw your own**: paint walls, passages, mud and water by hand, with undo and redo.
- **Export** SVG and PNG pictures and animated GIFs of solves, races and generations.
- **Record videos**: turn on **Record** and every watched run is saved as an MP4, ready for YouTube, in HD or 4K.
- **Share a maze as one line**: its maze code makes the same maze again anywhere.
- **Share a maze as a link**: it opens in the browser, with your solver and theme.
- **21 themes** in five groups, night, single hue, high contrast, e-ink and light, all checked for contrast,
  including one safe for red-green colour blindness.
- **Script it**: generate, solve and draw mazes from the command line, without a window.
- **Runs anywhere**: macOS, Windows, Linux, any modern browser, and phones.

## Quick start

### In the browser

Open **<https://eendroroy.github.io/amazeing/app/>**.

### On your computer

You need [Rust](https://www.rust-lang.org/tools/install) 1.95 or newer.

```sh
git clone https://github.com/eendroroy/amazeing.git
cd amazeing
cargo install --path .
amazeing
```

> [!NOTE]
> crates.io may not have the latest version. Check before installing.

Where a [release](https://github.com/eendroroy/amazeing/releases) has them, download a ready-made build for Linux,
macOS or Windows instead.

### Your first maze

1. Click **Generate** on the **Build** tab.
2. Switch to the **Solve** tab and click **Solve**: the route appears.
3. Click **Watch** to see the search, step by step.

## Usage

### The app

```sh
amazeing                     # open the app
amazeing FILE.maze           # open the app on a maze
```

The [app guide](docs/gui.md) covers building, drawing, solving, comparing, the Snake tab, effects, exporting and every shortcut.

### The command line

| Command | Opens a window | What it does |
|---|:---:|---|
| `amazeing build` | yes | Open **Build** with the form filled in |
| `amazeing solve` | yes | Open **Solve** on a maze, with compared solvers |
| `amazeing generate` | no | Write a new maze file |
| `amazeing report` | no | Solve a maze and print statistics |
| `amazeing export` | no | Draw a maze as SVG, PNG, GIF or a printable PDF |
| `amazeing list` | no | List the shapes, generators, solvers or themes |

```sh
amazeing build --rows 41 --cols 61 --start 0,0 --goal 40,60          # make a maze in the app
amazeing solve FILE.maze --start 0,0 --goal 40,60 --solver a-star,bfs  # race two solvers
amazeing generate --rows 41 --cols 61 --seed 42 -o FILE.maze         # write a maze
amazeing report FILE.maze --start 0,0 --goal 40,60                   # route and statistics
amazeing export FILE.maze -o FILE.svg                                # draw it
amazeing generate --rows 15 --cols 15 --count 12 --per-page 2x2 --solution -o sheet.pdf  # a worksheet
amazeing export FILE.maze -o FILE.gif --start 0,0 --goal 40,60 --effects torch,trail  # animate a solve
```

The [command line guide](docs/cli.md) lists every option and the maze file format.

## Shapes

| Family | Shapes |
|---|---|
| Regular | `triangle`, `square`, `rhombus`, `hexagon`, `octagon-square` |
| Bricks and weaves | `brick` (offset rectangles; same mazes as hexagon), `herringbone` (interlocking bricks), `pythagorean` (squares of two sizes), `basketweave` (pairs of bricks) |
| Tilings | `elongated-triangular`, `trihexagonal`, `snub-square`, `rhombitrihexagonal`, `snub-hexagonal`, `truncated-trihexagonal` |
| Pentagons and duals | `cairo` (pentagons), `floret-pentagonal`, `deltoidal`, `tetrakis-square`, `prismatic-pentagonal`, `kisrhombille` |
| Round and irregular | `circular` (rings around a centre), `voronoi` (irregular cells; add a layout seed, as in voronoi-42), `penrose` (never repeats), `ammann-beenker` (squares and 45° rhombi; eightfold aperiodic tiling) |

Some generators need a square grid; the app greys out the ones that cannot work on the chosen shape.
[Algorithms](docs/algorithms.md) and the [command line guide](docs/cli.md#maze-files) give the details.

## Algorithms

### Generators (31)

`dfs`, `bfs`, `prim`, `kruskal`, `growing-tree`, `hunt-and-kill`, `random-walk`, `loop-erased-walk`, `beam-search`,
`a-star`, `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `growing-forest`,
`cellular`, `mazectric`, `spiral`, `unicursal`, `houston`, `gradient`, `edge-kruskal`, `fractal`, `bsp`, `ant`,
`drunkards-walk`, `classical`, `chartres`, `roman`

### Solvers (27)

`dfs`, `bfs`, `bidirectional-bfs`, `dead-end-filling`, `a-star`, `bidirectional-a-star`, `ida-star`, `weighted-a-star`,
`greedy-best-first`, `beam-search`, `tremaux`, `flood-fill`, `wall-follower`, `left-wall-follower`, `random-mouse`,
`pledge`, `chain`, `cul-de-sac-filling`, `blind-alley-filling`, `flood-all-shortest`, `fringe-search`, `dijkstra`,
`lee`, `iterative-deepening`, `jump-search`, `swarm`, `ant-colony`

Mud (cost 5) and water (cost 10) make some routes dearer; cost-aware solvers such as `dijkstra` and `a-star` go
around them. [Algorithms](docs/algorithms.md) explains how each one works, what it guarantees and the heuristics.

## Themes and effects

The default theme is **Twilight Aurora**. Pick another in the **View** panel, or load your own colours:

```sh
amazeing --colors assets/theme/parchment-night.toml
```

The 21 built-in themes, dark, high contrast, e-ink and light, all pass the same
[contrast rules](docs/themes.md#contrast-rules), checked by the tests. `safe-night` suits red-green colour blindness,
the high-contrast themes bright sunlight or low vision, and `paper-day` and `linen-day` daylight and print.
**Colours…** in the **View** panel shows what each colour of a theme means.

While a run plays, effects make the search easier to follow: a **Torch** and **Ripples** around the newest cell,
**Trail**, **Pop**, **Reveal**, **Flow**, **Frontier** and **Backtrack** along the run, and a **Beacon** around the
start and goal. Four modes pick them at once: **None**, **Calm** (only the gentle ones), **All** and
**Custom**. GIF exports draw them too. On a phone the maze takes the screen, settings open over it, and two fingers
pan and pinch.

See [Themes](docs/themes.md) for every theme and the scheme file format.

## Demo videos

### Generating mazes

| Algorithm | Maze shape | Cell shape | Video |
|---|---|---|---|
| DFS | Rectangle | Hexagon | [![DFS on hexagons](https://img.youtube.com/vi/twafvSeVQOs/0.jpg)](https://www.youtube.com/watch?v=twafvSeVQOs) |
| DFS (several starts) | Rectangle | Square | [![DFS from several starts](https://img.youtube.com/vi/fL93bHyf6-M/0.jpg)](https://www.youtube.com/watch?v=fL93bHyf6-M) |
| DFS | Rectangle | Square | [![DFS on squares](https://img.youtube.com/vi/iyxUARc2T2g/0.jpg)](https://www.youtube.com/watch?v=iyxUARc2T2g) |
| BFS | Rectangle | Square | [![BFS on squares](https://img.youtube.com/vi/st8RLTgAuuE/0.jpg)](https://www.youtube.com/watch?v=st8RLTgAuuE) |
| DFS | Triangle | Hexagon | [![DFS in a triangle](https://img.youtube.com/vi/0c4s49G1RAk/0.jpg)](https://www.youtube.com/watch?v=0c4s49G1RAk) |
| A* (Manhattan) | Circle | Hexagon | [![A* in a circle](https://img.youtube.com/vi/CZanPMEyYZE/0.jpg)](https://www.youtube.com/shorts/CZanPMEyYZE) |

### Solving mazes

| Algorithm | Maze shape | Cell shape | Video |
|---|---|---|---|
| A* (Octile) | Rectangle | Hexagon | [![A* on hexagons](https://img.youtube.com/vi/MRt7X6JGDuo/0.jpg)](https://www.youtube.com/watch?v=MRt7X6JGDuo) |
| A* (Manhattan) | Rectangle | Square | [![A* on squares](https://img.youtube.com/vi/LkxyikxTX6Y/0.jpg)](https://www.youtube.com/watch?v=LkxyikxTX6Y) |
| DFS | Rectangle | Square | [![DFS solve](https://img.youtube.com/vi/9F8XRL7lnIU/0.jpg)](https://www.youtube.com/shorts/9F8XRL7lnIU) |
| BFS | Rectangle | Square | [![BFS solve](https://img.youtube.com/vi/h8q5vi68fz0/0.jpg)](https://www.youtube.com/shorts/h8q5vi68fz0) |

## Documentation

| Guide | What it covers |
|---|---|
| [App guide](docs/gui.md) | Building, drawing, solving, comparing, effects, exporting and shortcuts |
| [Command line guide](docs/cli.md) | Every command and option, maze and colour scheme files, shell completions |
| [Algorithms](docs/algorithms.md) | Every generator, solver and heuristic |
| [Shapes](docs/shapes.md) | Every cell shape, with a picture of each |
| [Themes](docs/themes.md) | The built-in themes, the scheme format and the contrast rules |
| [Browser version](docs/web.md) | Building it and how it differs from the desktop |
| [Weighted terrain](docs/terrain.md) | How mud and water work |
| [Sample mazes](docs/mazes.md) | The mazes built into the app |
| [Specifications](docs/specs/README.md) | Requirements, user journeys and user stories |
| [Developer guide](docs/development.md) | Code layout, checks, benchmarks, and adding algorithms, themes and samples |
| [Changelog](CHANGELOG.md) | What changed in each release |

## Contributing

Bug reports, ideas and pull requests are welcome. [Contributing](CONTRIBUTING.md) explains how to report a problem,
the checks to run and what a change brings with it; the [developer guide](docs/development.md) covers the code.
Please follow the [code of conduct](CODE_OF_CONDUCT.md), and report security problems as the
[security policy](SECURITY.md) says.

## License

amazeing is licensed under the [GNU AGPL-3.0](https://www.gnu.org/licenses/agpl-3.0.html). See [LICENSE](LICENSE).
