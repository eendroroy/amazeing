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

- [App guide](docs/gui.md): building, solving, playing, exporting and shortcuts.
- [Algorithms](docs/algorithms.md): every generator, solver and heuristic.
- [Command line guide](docs/cli.md): opening the app on a view, and generating, reporting and exporting without a window, file formats and completions.
- [Browser version](docs/web.md): building it and how it differs.
- [Changelog](CHANGELOG.md)

```sh
amazeing                                                   # open the app
amazeing FILE.maze                                         # open the app on a maze
amazeing build --rows 41 --cols 61 --start 0,0 --goal 40,60  # open Build and make a maze
amazeing solve FILE.maze --start 0,0 --goal 40,60          # open Solve on a route
amazeing play FILE.maze --start 0,0 --goal 40,60           # open Play and start the walk
amazeing generate --rows 41 --cols 61 -o FILE.maze         # write a maze without a window
amazeing report FILE.maze --start 0,0 --goal 40,60         # route and statistics
amazeing export FILE.maze -o FILE.svg                      # draw a maze without a window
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

## Shell completions

The scripts in `contrib/completions/` are committed. After changing command-line options, regenerate them with
`UPDATE_COMPLETIONS=1 cargo test --lib shell_completions_are_up_to_date`; `cargo test` fails while they are out of date.

## Test coverage

Coverage uses [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov): install it with
`cargo install cargo-llvm-cov` and add the tools with `rustup component add llvm-tools-preview`. Then
`cargo cov` prints a summary per file, `cargo cov-html` writes a browsable report to
`target/llvm-cov/html/`, and `cargo cov-lcov` writes `lcov.info` for other tools; they are aliases in
`.cargo/config.toml`. The full test suite runs under
instrumentation, so expect it to take several minutes.

## Benchmarks

Run the Criterion suite with `cargo bench --bench benchmarks`. To check that the harness runs without collecting
timings, use `cargo bench --bench benchmarks -- --test`. Per-benchmark sample counts, warm-up times, and
measurement times are configured in `benches/bench-config.toml`; edits are included when the benchmark target
is rebuilt. Sample counts must be between 10 and 1000, and durations must be positive.

## Color schemes

The default palette is **Twilight Aurora**, with blue passages, a pink visiting trail, a pale yellow visiting peak
and an amber path. Choose another under **View ▸ Theme**, or start with `--colors` (`-C`):

```sh
amazeing --colors assets/scheme/parchment.toml assets/maze/001_005_005_square.maze
```

There are sixteen themes, each a `.toml` file in `assets/scheme/`. Eleven are dark: `twilight-aurora`,
`ocean-night`, `ember-night`, `forest-night`, `neon-grid`, `lava`, `deep-reef`, `aurora-pop`, `mono-amber`,
`safe-night` and `high-contrast`. Five are light: `parchment`, `mist-blue`, `sage-day`, `safe-day` and `ink`.
All of them use soft colours, easy on the eyes, chosen so the trail, path and ends are still easy to tell apart.
`safe-night` and `safe-day` keep them apart with red-green colour blindness too.
`high-contrast` has near-black walls and near-white passages, for a phone in sunlight or low vision. `ink` is for
printing exports: white passages, black walls, greys for the search and a dark red path. With a light theme the app's
panels and menus turn light too.

Every theme passes the same rules, checked by the tests (WCAG contrast ratios, and distances in OKLab colour space):
- passages and walls at least 4.5:1, which also holds for thin walls, drawn in the wall colour;
- the visiting trail, its peak, the path and the ends each stand apart from passages, visited cells and one another;
- mud and water differ from passages and from each other, and the heatmap's ends differ from walls and from each other;
- the chaser's fixed red stands out against passages.

Effects modify displayed colour and geometry while an animation runs. The effects compose:
torch and glow shape the frontier's light and tint, chromatic wave adds soft moving brightness rings, and the
fish-eye, gravity-well, and shockwave combine into one bounded deformation instead of overwriting one another.
For a restrained animated look, try chromatic wave with fish-eye.
Glow and luminance effects are deliberately softened to preserve cell and path contrast; color schemes remain
unchanged when effects are disabled.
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
