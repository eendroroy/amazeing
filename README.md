# amazeing

Amazeing is a maze generator/solver application with simulation/visualization.

![title_animation_1.gif](assets/image/title_animation_1.gif)
![title_animation_2.gif](assets/image/title_animation_2.gif)
![title_animation_3.gif](assets/image/title_animation_3.gif)

## Installation

Clone the repository and build the project:

```sh
git clone https://github.com/eendroroy/amazeing.git
cd amazeing
make install # this will install shell-completions
amazeing --help
```

### Key/Mouse events

| Input | Action | Available in |
|---|---|---|
| `Q` or `Escape` | Quit the current view | All interactive modes |
| `Ctrl`+`I` | Save the current screen as a PNG in the current directory | All interactive modes |
| `Ctrl`+`S` | Save the maze | Non-simulation create with a `--maze` path; view update mode |
| `Space` | Start generation or a solve simulation; pause/resume a running simulation | Create; solve simulation (`--verbose`/`-v`) |
| `R` | Reset the simulation and clear selections | Create and solve simulations |
| Hold `F` and move mouse | Move the source to an open cell under the mouse | Non-simulation solve |
| Hold `Shift`+`F` and move mouse | Move the destination to an open cell under the mouse | Non-simulation solve |
| Left click | Toggle a source in create; select a source in solve | Create and solve |
| `Shift`+left click | Select the destination | Create and solve |
| Left click / `Shift`+left click | Open / block a cell | View update mode (`--update`/`-u`) |

Select sources and the destination before starting generation. A destination is required for `a-star`
generation. Non-simulation solve runs automatically once a source and destination are selected.

For solving, optional `--start ROW,COL` and `--end ROW,COL` select zero-based maze cells, for example
`amazeing solve --maze assets/maze/001_005_005_square.maze --start 0,0 --end 4,4`.
Each must be an open cell within the maze. Either endpoint may be omitted and selected with the mouse.
With both supplied, non-simulation solving starts automatically; in simulation press `Space` to start as usual.
In simulation, reset clears both selections. In a config file, use `start = "0,0"` and `end = "4,4"` in `[solve]`;
see `assets/configs/solve-endpoints.toml`.

To add occasional alternative routes, pass `create --max-extra-cycles N`. The default is `0`, which leaves
generation unchanged. Eligible blocked cells connect only to an existing component. Cells adding one independent
cycle are preferred; a cell adding multiple cycles can be used if it fits the remaining budget. The randomized,
greedy selection does not guarantee a globally maximal result, and reports the actual count when it falls short.
Loops may appear anywhere and do not guarantee an
alternative between selected endpoints. Existing generators may already produce cycles or disconnected regions,
particularly with multiple sources, so the option limits **additional** cycles rather than total cycles.

To list every alternative route, pass `solve --all-paths` (optionally `--max-paths N`, default `100`). All simple
paths (no repeated cell) between the selected source and destination are drawn in the path colour and the shortest
one is highlighted in a lighter colour. This works with and without `--verbose`; in simulations the routes appear
when the solve finishes, and selection stays locked until reset. Mazes without cycles have exactly one path, so use
`create --max-extra-cycles N` to get alternatives. The number of paths grows quickly with cycles; when the cap is
reached a notice is printed and the shortest route is still included.

When run in a terminal, missing mandatory values (the command, `--rows`/`--cols` for `create`, `--maze` for
`view`/`solve`, and `--maze` for `create` without `--verbose`) are asked interactively; invalid answers are asked
again. When stdin or stdout is not a terminal, the usual argument error is shown instead.

All command parameters can also be supplied in a TOML file with `--config`:

```toml
command = "create"
zoom = 1.5
show_perimeter = true

[create]
rows = 20
cols = 30
maze = "maze.maze"
unit_shape = "hexagon"
procedure = "dfs"
```

Run it with `amazeing --config maze.toml`. The file uses root-level keys for global options and a `[create]`,
`[view]`, or `[solve]` table for that command's options. TOML keys use the CLI option names with underscores
(for example, `show_perimeter` for `--show-perimeter`); list-valued options such as `effect` use TOML arrays.
Command-line options may be added to override values in the file, but the command must match the file's
`command`. CLI options take precedence over config values.
For `create` and `solve`, a config file's `fps` is ignored when `verbose = false`, unless `--verbose` is
provided on the command line. An explicit CLI `--fps` still requires `--verbose`.

Example configurations for each command are available in `assets/configs/`. Run these from the repository root
so their relative paths resolve correctly:

```sh
amazeing --config assets/configs/create.toml
amazeing --config assets/configs/solve.toml
```

### Algorithm behavior

| Procedure | Generate | Solve | Notes |
|---|---|---|---|
| DFS | Yes | Yes | Randomized stack growth per source; solving uses a stack and need not find a shortest path. |
| BFS | Yes | Yes | Generation uses a randomized frontier rather than a FIFO queue; solving uses FIFO and finds a shortest path. |
| Prim | Yes | No | Randomly chooses a frontier cell with exactly one open neighbor; differs from BFS at boundaries, VOID cells and with multiple sources. |
| A* | Yes | Yes | Generation requires a destination and uses randomized heuristic-guided growth; it is not a shortest-path search. Solving uses path cost and heuristic. |
| Greedy best-first | No | Yes | Prioritizes the heuristic, rather than total path cost; no shortest-path guarantee. |
| Beam | Yes | Yes | Limits each layer of candidate cells to 16. Generation uses randomized heuristic priorities and a frontier fallback; solving can miss a reachable path. |
| Kruskal | Yes | No | Seeds non-adjacent "rooms" (sources first), then opens cells that join different components; regions that could only be joined by closing a loop are pruned, so the maze is a tree reachable from the sources. |
| Growing tree | Yes | No | Takes the newest candidate (DFS-like) or a random one (Prim-like) with equal odds, giving a mix of long corridors and branching. |
| Hunt and kill | Yes | No | Random walk until stuck, then scans for an unopened cell next to the carved maze and resumes from there. |
| Dead-end filling | No | Yes | Fills every dead end within the source's region, then runs BFS on what remains; finds a shortest path and animates the filled cells. |
| Wall follower | No | Yes | Right-hand rule walk with loop erasure. Always finishes on mazes without cycles; with cycles it may return no path (the destination is on an island) and the result need not be shortest. |

For A* solving, Dijkstra (zero heuristic) is safe for every unit shape; Manhattan is suitable for square grids
and Hex for hexagon grids. Other heuristic and shape combinations may overestimate
distance, so A* can return a non-shortest path.
Corrected A* cost scaling and parent selection can change traversal order and animation compared with earlier versions.

Generation accepts multiple sources; they may grow separate components, and a selected destination does not
guarantee connectivity. Except for directed procedures, generation does not require a destination. Trace events
contain paths to the active frontier, not a complete history; reset discards the old event queue and, in the
default unwind-enabled builds, cancels its worker at its next trace emission. Pausing applies bounded backpressure
rather than accumulating unlimited traces.
The existing DFS and BFS generation rules count blocked neighbors against the shape's full side count;
near a boundary or VOID region they can leave a selected source blocked or leave nearby cells untouched.
Greedy best-first is available only for solving.

Shapes `brick` (`bk`, offset rectangles, hexagon topology) and `cairo` (`cp`, Cairo pentagonal tiling with five
neighbours per cell) are also available. Use Dijkstra for A* on `cairo`; Manhattan and Hex heuristics are not
admissible there. Brick uses the Hex heuristic like hexagons.

Further shape: `herringbone` (`hb`, interlocking horizontal/vertical bricks, 6 neighbours). Use Dijkstra
for A* on it. `--cols` counts tile groups (2 cells per group).

**Breaking change:** the `hexagon-rectangle` shape was removed; maze files that use it can no longer be loaded.

Mouse selection uses a spatial index and snaps clicks in the gaps between cells to the nearest cell.

On bounded-degree maze graphs, ordinary BFS/DFS take linear time and memory in the explored cells; heap-based
searches generally add logarithmic priority-queue overhead. Beam search has different completion and memory
trade-offs. Simulation trace reconstruction additionally
costs space and time proportional to the displayed path at each emitted step.

## Shell completions

The scripts in `contrib/completions/` are committed. After changing command-line options, regenerate them with
`make completions`; `cargo test` fails while they are out of date.

## Benchmarks

Run the Criterion suite with `cargo bench --bench benchmarks`. To check that the harness runs without collecting
timings, use `cargo bench --bench benchmarks -- --test`. Per-benchmark sample counts, warm-up times, and
measurement times are configured in `benches/bench-config.toml`; edits are included when the benchmark target
is rebuilt. Sample counts must be between 10 and 1000, and durations must be positive.

**Breaking change:** `iddfs` (`i`), `aldous-broder` (`ab`), and `simulated-annealing-search` (`sas`)
are no longer available as CLI procedures or library functions. For solving, use `bfs` for shortest paths
or `dfs` for depth-first traversal; for generation, use `dfs`, `bfs`, or `prim`. These alternatives produce
different traversal patterns and are not exact replacements.

**Breaking change:** `bidirectional-bfs` (`bb`), `bidirectional-greedy-best-first` (`bgbf`), and
`bidirectional-a-start` (`ba`) are no longer available as CLI procedures or library functions. Replace them
with `bfs`, `greedy-best-first`, and `a-star`, respectively, for solving; for generation use `a-star`,
`beam-search`, `dfs`, `bfs`, or `prim`. These alternatives use a single search direction and produce different
traversal patterns.

## Color schemes

The default palette is **Twilight Aurora**, with dark blue maze tones, a reddish visiting trail, and a pale
yellow visiting peak. Select another scheme with the global `--colors` (`-C`) option:

```sh
amazeing --colors assets/scheme/parchment.toml view --maze assets/maze/001_005_005_square.maze
```

The collection contains nine soft dark themes: `twilight-aurora`, `ocean-night`, `ember-night`, `violet-night`, `forest-night`,
`parchment`, `mist-blue`, `rose-day`, and `sage-day`. Each file is in `assets/scheme/` with a `.toml` extension.
Their base colors increase in relative luminance from background to block, traversed, open, and visiting; the
visiting peak is lighter still, with at least 2:1 base-color contrast against every other semantic color and
4:1 against open cells. Visiting uses a distinct color with at least 2:1 contrast against open cells.
Simulation effects modify displayed colour and geometry while a verbose run is active. The effects compose:
torch and glow shape the frontier's light and tint, chromatic wave adds soft moving brightness rings, and the
fish-eye, gravity-well, and shockwave combine into one bounded deformation instead of overwriting one another.
For a restrained animated look, try `effect = ["chromatic-wave", "fish-eye"]` in the create example config.
Glow and luminance effects are deliberately softened to preserve cell and path contrast; color schemes remain
unchanged when effects are disabled.
The older numbered and color-named schemes are also still available in `assets/scheme/`.
Custom TOML schemes using the existing ten color fields remain supported.

The offline [color scheme generator](assets/scheme-generator.html) previews all palette colors in an animated
hexagonal maze and produces TOML that can be copied into a scheme file. Random palettes follow the same darkness,
lightness-order and contrast rules as the bundled themes, using analogous maze colors with complementary and
contrasting accents. Visiting colors are also checked for perceptual separation from open cells, the path,
endpoints, and perimeter. The generator suggests a name for each palette and marks it as modified after manual
edits. Optionally select a color affinity to guide the maze's base hue before randomizing. Manual color choices
remain unrestricted, with a warning when they violate those rules. These checks do not restrict custom schemes
loaded by the application.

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
