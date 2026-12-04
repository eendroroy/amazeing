# amazeing

Amazeing is a maze generator, solver and editor with animated visualization.

![title_animation_1.gif](assets/image/title_animation_1.gif)
![title_animation_2.gif](assets/image/title_animation_2.gif)
![title_animation_3.gif](assets/image/title_animation_3.gif)

## Installation

Clone the repository and build the project:

```sh
git clone https://github.com/eendroroy/amazeing.git
cd amazeing
make install # this will install shell-completions
amazeing            # opens the app
```

## Usage guides

- [App guide](docs/gui.md): creating, solving, editing, exporting and shortcuts.
- [Command line guide](docs/cli.md): opening the app, generating, solving and exporting without a window, file formats and completions.
- [Browser version](docs/web.md): building it and how it differs.
- [Feature plan](docs/roadmap.md): what was planned, in phases.
- [Changelog](CHANGELOG.md)

```sh
amazeing                                                   # open the app
amazeing export --maze FILE.maze --output FILE.svg         # draw a maze without a window
amazeing generate --rows 41 --cols 61 -o FILE.maze         # make a maze
amazeing solve -m FILE.maze --start 0,0 --end 40,60        # route and statistics
```

## Algorithms

"Extra loops" on the Create tab adds occasional alternative routes; `0` leaves generation unchanged. Eligible
blocked cells connect only to an existing component, preferring cells that add one independent cycle. The randomized,
greedy selection may fall short of the requested number. Existing generators may already produce cycles or
disconnected regions, so this limits **additional** cycles. Mazes without cycles have exactly one path between two
cells. The number of paths grows quickly with cycles, so "Show every path" stops at its limit or after a fixed search
budget, says so, and still includes the shortest path.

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
| Random walk | Yes | No | Wanders while it can carve, then starts again from a random cell passed earlier. |
| Loop-erased walk | Yes | No | Adapted from Wilson's method; not a uniform sample of mazes. Fills what walks miss. |
| Recursive division | Yes | No | Splits the grid with walls that have one gap. Square and octagon grids only. |
| Sidewinder | Yes | No | Row by row runs joined upwards. Square and octagon grids only. |
| Dead-end filling | No | Yes | Fills every dead end within the source's region, then runs BFS on what remains; finds a shortest path and animates the filled cells. |
| Wall follower | No | Yes | Right-hand rule walk with loop erasure. Always finishes on mazes without cycles; with cycles it may return no path (the destination is on an island) and the result need not be shortest. |
| Bidirectional BFS | No | Yes | Searches from both ends, a whole layer at a time; finds a shortest path. Ignores terrain cost. |
| Weighted A* | No | Yes | A* with the heuristic multiplied by a weight; usually visits less, and with an admissible heuristic costs at most weight times the cheapest. |
| Bidirectional A* | No | Yes | A* from both ends; cheapest route with a consistent heuristic, terrain included. |
| Trémaux | No | Yes | Walks and backtracks, marking cells; finds a route if there is one, not necessarily shortest. |
| Flood fill | No | Yes | Micromouse walk that replans as it discovers walls; route need not be shortest. |
| IDA* | No | Yes | Cost-limited depth-first searches; gives up after 100,000 steps. |
| Left wall follower | No | Yes | Wall follower with the left hand; same limits. |

For A* solving, Dijkstra (zero heuristic) is safe for every unit shape; Manhattan is suitable for square grids
and Hex for hexagon grids. Other heuristic and shape combinations may overestimate
distance, so A* can return a non-shortest path.

Generation accepts multiple sources; they may grow separate components, and a selected destination does not
guarantee connectivity. Except for directed procedures, generation does not require a destination. Trace events
contain paths to the active frontier, not a complete history; reset discards the old event queue and, in the
default unwind-enabled builds, cancels its worker at its next trace emission. Pausing applies bounded backpressure
rather than accumulating unlimited traces.
The existing DFS and BFS generation rules count blocked neighbors against the shape's full side count;
near a boundary or VOID region they can leave a selected source blocked or leave nearby cells untouched.
Greedy best-first is available only for solving.

The `brick` (offset rectangles, hexagon topology) and `cairo` (Cairo pentagonal tiling with five
neighbours per cell) shapes are also available. Use Dijkstra for A* on `cairo`; Manhattan and Hex heuristics are not
admissible there. Brick uses the Hex heuristic like hexagons.

`herringbone` has interlocking horizontal and vertical bricks with 6 neighbours. Use Dijkstra
for A* on it. Its column count is in tile groups (2 cells per group).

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

## Color schemes

The default palette is **Twilight Aurora**, with dark blue maze tones, a reddish visiting trail, and a pale
yellow visiting peak. Choose another on the Settings tab, or start with `--colors` (`-C`):

```sh
amazeing --colors assets/scheme/parchment.toml gui --maze assets/maze/001_005_005_square.maze
```

The collection contains nine soft dark themes: `twilight-aurora`, `ocean-night`, `ember-night`, `violet-night`, `forest-night`,
`parchment`, `mist-blue`, `rose-day`, and `sage-day`. Each file is in `assets/scheme/` with a `.toml` extension.
Their base colors increase in relative luminance from background to block, traversed, open, and visiting; the
visiting peak is lighter still, with at least 2:1 base-color contrast against every other semantic color and
4:1 against open cells. Visiting uses a distinct color with at least 2:1 contrast against open cells.
Effects modify displayed colour and geometry while an animation runs. The effects compose:
torch and glow shape the frontier's light and tint, chromatic wave adds soft moving brightness rings, and the
fish-eye, gravity-well, and shockwave combine into one bounded deformation instead of overwriting one another.
For a restrained animated look, try chromatic wave with fish-eye.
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
