# amazeing

Amazeing is a maze generator, solver and editor with animated visualization.

![title_animation_1.gif](assets/image/title_animation_1.gif)
![title_animation_2.gif](assets/image/title_animation_2.gif)
![title_animation_3.gif](assets/image/title_animation_3.gif)

Try it in the browser: <https://eendroroy.github.io/amazeing/app/>

## Installation

Clone the repository and build the project:

```sh
git clone https://github.com/eendroroy/amazeing.git
cd amazeing
cargo install --path .
amazeing            # opens the app
```

## Usage guides

- [App guide](docs/gui.md): building, solving, effects, exporting and shortcuts.
- [Algorithms](docs/algorithms.md): every generator, solver and heuristic.
- [Command line guide](docs/cli.md): opening the app on a view, and generating, reporting and exporting without a window, file formats and completions.
- [Browser version](docs/web.md): building it and how it differs.
- [Themes](docs/themes.md): every built-in theme, the scheme file format, how the window follows the theme, and the contrast rules.
- [Sample mazes](assets/maze/README.md): the mazes built into the app, by size and shape, with a start and goal for each.
- [Developer guide](docs/development.md): code layout, checks, coverage, benchmarks, shell completions, and adding
  algorithms, themes and sample mazes.
- [Changelog](CHANGELOG.md)

```sh
amazeing                                                   # open the app
amazeing FILE.maze                                         # open the app on a maze
amazeing build --rows 41 --cols 61 --start 0,0 --goal 40,60  # open Build and make a maze
amazeing solve FILE.maze --start 0,0 --goal 40,60          # open Solve on a route
amazeing generate --rows 41 --cols 61 -o FILE.maze         # write a maze without a window
amazeing report FILE.maze --start 0,0 --goal 40,60         # route and statistics
amazeing export FILE.maze -o FILE.svg                      # draw a maze without a window
amazeing export FILE.maze -o FILE.gif --start 0,0 --goal 40,60 --effects glow,trail  # animate a solve
```

## Algorithms

- **Generators (28):** `dfs`, `bfs`, `prim`, `kruskal`, `growing-tree`, `hunt-and-kill`, `random-walk`,
  `loop-erased-walk`, `beam-search`, `a-star`, `recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `growing-forest`, `cellular`, `mazectric`, `spiral`, `unicursal`, `houston`, `gradient`, `edge-kruskal`, `fractal`, `bsp`, `ant`, `drunkards-walk`.
- **Solvers (27):** `dfs`, `bfs`, `bidirectional-bfs`, `dead-end-filling`, `a-star`, `bidirectional-a-star`, `ida-star`,
  `weighted-a-star`, `greedy-best-first`, `beam-search`, `tremaux`, `flood-fill`, `wall-follower`,
  `left-wall-follower`, `random-mouse`, `pledge`, `chain`, `cul-de-sac-filling`, `blind-alley-filling`, `flood-all-shortest`, `fringe-search`, `dijkstra`, `lee`, `iterative-deepening`, `jump-search`, `swarm`, `ant-colony`.

[Algorithms](docs/algorithms.md) describes how each one works, what it guarantees, its limits and the heuristics.

Besides the common shapes there are `brick` (offset rectangles, joined like hexagons), `cairo` (pentagons with five
neighbours each) and `herringbone` (interlocking bricks with six neighbours; its column count is in tile groups of two
cells).

Repeating tilings are also offered: `elongated-triangular`, `trihexagonal` (kagome), `snub-square`,
`rhombitrihexagonal`, `snub-hexagonal` and `truncated-trihexagonal` (cells of 4, 6 and 12 sides), and the duals
`floret-pentagonal`, `deltoidal`, `tetrakis-square`, `prismatic-pentagonal` and `kisrhombille` (30-60-90 triangles).
Two more repeat without meeting edge to edge: `pythagorean` (squares of two sizes) and `basketweave` (pairs of bricks);
cells that share part of an edge are neighbours. One grid block of rows and columns holds one repeat of the
pattern, so their outline need not be as wide as it is high for equal rows and columns. On `trihexagonal` the `bfs`,
`prim`, `kruskal` and `beam-search` generators stop early and leave much of the grid unused.

`circular` is a centre cell inside rings of wedge-shaped cells, which split in two as the rings widen. The smaller of
rows and columns sets about how many cells it is across. The room-based generators and `cellular` and `mazectric` are
not offered on it.

`voronoi` gives irregular cells around scattered points. A **layout seed** moves the points: choose it under the shape
in the app, or write it after the name, as in `voronoi-42`; plain `voronoi` is seed 0. The layout seed is separate from
the generator's seed. The room-based generators and `cellular` and `mazectric` are not offered on it.

`penrose` is a pattern of thick and thin rhombi that never repeats. It needs no layout seed, and its outline is ragged.
A row is a band of the picture and a column a place in it. The room-based generators and `cellular` and `mazectric` are
not offered on it.

In the app, a click in a gap between cells selects the nearest cell.

## Color schemes

The default palette is **Twilight Aurora**, with blue passages, a pink visiting trail, a pale yellow visiting peak
and an amber path. Choose another in the view panel's **Theme** section, or start with `--colors` (`-C`):

```sh
amazeing --colors assets/scheme/parchment-night.toml assets/maze/included/demo-square-ring-5x5.maze
```

There are thirteen themes, all dark, each a `.toml` file in `assets/scheme/`: `twilight-aurora`, `ocean-night`,
`ember-night`, `parchment-night`, `sage-night`, `mocha-pastel`, `rose-dusk`, `wave-ink`, `city-night`,
`evergreen-night`, `fjord`, `safe-night` and `high-contrast`.
All of them use soft colours, easy on the eyes, chosen so the trail, path and ends are still easy to tell apart.
`safe-night` keeps them apart with red-green colour blindness too.
`high-contrast` has near-black walls and near-white passages, for a phone in sunlight or low vision. A custom scheme
with a light background turns the app's panels and menus light too.

Every theme passes the same rules ([listed in full](docs/themes.md#contrast-rules)), checked by the tests (WCAG contrast ratios, and distances in OKLab colour space):
- passages and walls at least 4.5:1, which also holds for thin walls, drawn in the wall colour;
- the visiting trail, its peak, the path and the ends each stand apart from passages, visited cells and one another;
- mud and water differ from passages and from each other, and the heatmap's ends differ from walls and from each other.

Effects change the displayed colour and shape of the cells around the newest cell while an animation runs. Three
controls combine: **Light** (a torch that fades distant cells toward the background, or a glow in the theme's accent),
**Lens** (magnify) and **Ripple** (rings of colour, or rings that push cells aside). For a restrained animated look,
try a colour ripple with magnify. Effects along the run follow the whole run instead: a fading **Trail**, cells that
**Pop** into place, **Reveal** of cells not reached yet, a **Flow** band along the found route, the solve's
**Frontier** and muted **Backtrack** cells. **Calm** keeps the light and leaves out everything that moves. When
comparing solvers, each lane has its own light. Exported GIFs draw the light, ripples, trail, reveal and flow too,
from the app or with `export --effects`. Color schemes are unchanged when effects are off.
Custom TOML schemes need the ten base fields; mud, water and the heatmap's ends are optional.

The offline [color scheme generator](assets/scheme-generator.html) previews all palette colors in an animated
hexagonal maze, with terrain and thin walls, and produces TOML that can be copied into a scheme file. Choose
**Dark** or **Light**, and optionally a color affinity to guide the maze's base hue, then randomize: palettes use
soft, tinted maze colors with accents spread around the color wheel, and follow the same rules as the bundled themes.
The generator suggests a name for each palette, ending in "Night" or "Day", and marks it as modified after manual
edits. Manual color choices remain unrestricted, with a warning when they break a rule. These checks do not
restrict custom schemes loaded by the application.

## Generate Maze

| Algorithm          | Maze Shape | Unit Shape |                                                                                                  |
|--------------------|------------|------------|--------------------------------------------------------------------------------------------------|
| Dfs                | Rectangle  | Hexagon    | [![](https://img.youtube.com/vi/twafvSeVQOs/0.jpg)](https://www.youtube.com/watch?v=twafvSeVQOs) |
| Dfs (Multi Source) | Rectangle  | Square     | [![](https://img.youtube.com/vi/fL93bHyf6-M/0.jpg)](https://www.youtube.com/watch?v=fL93bHyf6-M) |
| Dfs                | Rectangle  | Square     | [![](https://img.youtube.com/vi/iyxUARc2T2g/0.jpg)](https://www.youtube.com/watch?v=iyxUARc2T2g) |
| Bfs                | Rectangle  | Square     | [![](https://img.youtube.com/vi/st8RLTgAuuE/0.jpg)](https://www.youtube.com/watch?v=st8RLTgAuuE) |
| Dfs                | Triangle   | Hexagon    | [![](https://img.youtube.com/vi/0c4s49G1RAk/0.jpg)](https://www.youtube.com/watch?v=0c4s49G1RAk) |
| A* (Manhattan)     | Circle     | Hexagon    | [![](https://img.youtube.com/vi/CZanPMEyYZE/0.jpg)](https://www.youtube.com/shorts/CZanPMEyYZE)  |

## Solve Maze

| Algorithm      | Maze Shape | Unit Shape |                                                                                                  |
|----------------|------------|------------|--------------------------------------------------------------------------------------------------|
| A* (Octile)    | Rectangle  | Hexagon    | [![](https://img.youtube.com/vi/MRt7X6JGDuo/0.jpg)](https://www.youtube.com/watch?v=MRt7X6JGDuo) |
| A* (Manhattan) | Rectangle  | Square     | [![](https://img.youtube.com/vi/LkxyikxTX6Y/0.jpg)](https://www.youtube.com/watch?v=LkxyikxTX6Y) |
| DFS            | Rectangle  | Square     | [![](https://img.youtube.com/vi/9F8XRL7lnIU/0.jpg)](https://www.youtube.com/shorts/9F8XRL7lnIU)  |
| BFS            | Rectangle  | Square     | [![](https://img.youtube.com/vi/h8q5vi68fz0/0.jpg)](https://www.youtube.com/shorts/h8q5vi68fz0)  |

## License

This project is licensed under the [GNU AGPL-3.0 License](https://www.gnu.org/licenses/agpl-3.0.html).
See the [LICENSE](./LICENSE) file for more details.
