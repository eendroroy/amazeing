# Sample mazes

[Documentation](../README.md) · [Worked examples](README.md) · [Demo videos](demos.md)

Every `.maze` file in `assets/maze/` is built into the program (`build.rs` lists the folder for `src/samples.rs`) and shown under
**File ▸ Library**, in the browser too. To add a sample, put its file there. The large mazes in
`contrib/maze/` are not built in.

Files there are named `tier-shape-kind-ROWSxCOLS.maze`, where ROWS × COLS is the file's grid; files in
`contrib/maze/` drop the tier. A test (`every_bundled_maze_loads_and_is_named_for_its_shape_and_size` in `src/file.rs`) holds every
name to its shape and grid.

Tiers go by open cells, so every shape has about the same amount of maze in each:

| Tier | Open cells | Square idea |
|---|---|---|
| demo | any | Tiny or special-purpose mazes |
| small | about 150–600 | 20×20 |
| medium | about 1,500–4,500 | 70×70 |
| large | about 6,000–15,000 | 120×120 |

## Built-in samples

The start and goal are open cells far apart; `amazeing solve FILE --start S --goal G` opens the maze on that route.
**Routes** says whether there is more than one route between them; at least one maze of each size has several.
`samples_with_loops_have_several_routes_between_their_ends` (`src/samples.rs`) checks both: a name with
`braided`, `loops`, `terrain`, `ring`, `spiral` or `corridors` has several routes, any other has one.

| File | Shape | Open cells | Kind | Start | Goal | Routes |
|---|---|---|---|---|---|---|
| `demo-square-ring-5x5` | square | 16 | Open ring around a block | 0,0 | 4,4 | Several |
| `demo-square-spiral-10x10` | square | 60 | Spiral | 0,0 | 9,9 | Several |
| `demo-square-corridors-41x41` | square | 889 | Long straight corridors, 8 loops | 0,0 | 40,40 | Several |
| `demo-hexagon-strip-5x60` | hexagon | 103 | A thin strip; the README title GIFs were made from it | 1,4 | 3,58 | One |
| `small-square-perfect-15x21` | square | 139 | Perfect, long corridors | 1,1 | 13,19 | One |
| `small-square-loops-31x31` | square | 478 | 4 loops | 0,0 | 30,29 | Several |
| `medium-square-perfect-55x90` | square | 2,767 | Perfect | 1,1 | 53,88 | One |
| `medium-square-braided-71x71` | square | 2,532 | Braided, 83 loops | 1,1 | 69,69 | Several |
| `medium-square-terrain-71x71` | square | 2,531 | Braided, mud and water on a fifth of the cells | 1,1 | 69,69 | Several |
| `medium-hexagon-perfect-50x70` | hexagon | 1,539 | Perfect | 1,1 | 48,68 | One |
| `medium-hexagon-braided-49x79` | hexagon | 1,737 | Braided, 49 loops | 1,1 | 47,77 | Several |
| `medium-octagon-square-perfect-81x41` | octagon-square | 1,544 | Perfect | 1,1 | 79,39 | One |
| `medium-cairo-perfect-75x75` | cairo | 2,956 | Perfect | 0,0 | 74,74 | One |
| `medium-triangle-perfect-89x45` | triangle | 2,925 | Perfect | 0,0 | 88,44 | One |
| `medium-triangle-braided-89x45` | triangle | 3,049 | Braided, 219 loops | 0,0 | 88,44 | Several |
| `medium-circular-perfect-46x192` | circular | 2,826 | Perfect | 0,0 | 45,191 | One |
| `medium-circular-braided-46x192` | circular | 2,957 | Braided, 231 loops | 0,0 | 45,191 | Several |
| `medium-voronoi-perfect-75x75` | voronoi | 2,798 | Perfect | 0,0 | 74,74 | One |
| `medium-voronoi-braided-75x75` | voronoi | 2,930 | Braided, 244 loops | 0,1 | 74,73 | Several |
| `medium-penrose-perfect-65x144` | penrose | 2,947 | Perfect | 0,50 | 64,75 | One |
| `medium-snub-square-perfect-65x65` | snub-square | 2,834 | Perfect | 0,0 | 64,64 | One |
| `medium-floret-pentagonal-perfect-75x75` | floret-pentagonal | 2,957 | Perfect | 0,0 | 74,74 | One |
| `large-square-perfect-110x180` | square | 11,368 | Perfect | 1,1 | 108,178 | One |
| `large-hexagon-perfect-135x135` | hexagon | 8,381 | Perfect | 0,0 | 134,134 | One |
| `large-cairo-perfect-90x145` | cairo | 6,526 | Perfect | 1,4 | 88,143 | One |
| `large-cairo-braided-120x175` | cairo | 10,513 | Braided, 30 loops, short route | 2,2 | 117,173 | Several |

On `medium-square-terrain-71x71`, BFS finds the fewest cells (route cost 367) and Dijkstra the cheapest route
(cost 327).

## Pictures

To draw every sample solved from its start to its goal, as SVG in `docs/assets/mazes/` (not kept in the repository), run
from the repository's root:

```sh
cargo mazes
```

or, with amazeing installed, `amazeing maze-preview`. See [`maze-preview`](../reference/cli.md#maze-preview) for one maze or
another folder.

## Large mazes (`contrib/maze/`)

Mazes over 15,000 open cells, kept for performance checks. They are not built in and are left out of the published
crate; the desktop Library shows them when it lists that folder.

| File | Open cells | Kind | Start | Goal |
|---|---|---|---|---|
| `square-perfect-150x250` | 21,565 | Perfect | 1,3 | 148,247 |
| `square-perfect-175x285` | 28,773 | Perfect | 1,1 | 173,283 |
| `hexagon-perfect-250x350` | 37,678 | Perfect, void corners | 5,4 | 244,344 |
| `hexagon-perfect-300x500` | 65,538 | Perfect, void corners | 4,4 | 294,495 |
| `cairo-perfect-240x350` | 41,435 | Nearly perfect, 3 loops | 4,4 | 235,345 |

## How they were made

Files not listed here were made before December 2026 and how they were made was not recorded.

```sh
amazeing generate -o medium-cairo-perfect-75x75.maze --shape cairo --rows 75 --cols 75 --seed 13
amazeing generate -o medium-triangle-perfect-89x45.maze --shape triangle --rows 45 --cols 45 --seed 14
amazeing generate -o medium-circular-perfect-46x192.maze --shape circular --rows 90 --cols 90 --seed 15
amazeing generate -o medium-voronoi-perfect-75x75.maze --shape voronoi --rows 75 --cols 75 --seed 16
amazeing generate -o medium-penrose-perfect-65x144.maze --shape penrose --rows 65 --cols 65 --seed 17
amazeing generate -o medium-snub-square-perfect-65x65.maze --shape snub-square --rows 65 --cols 65 --seed 18
amazeing generate -o medium-floret-pentagonal-perfect-75x75.maze --shape floret-pentagonal --rows 75 --cols 75 --seed 19
amazeing generate -o large-hexagon-perfect-135x135.maze --shape hexagon --rows 135 --cols 135 --seed 20
```

`--rows` and `--cols` give the area to cover, so triangle, circular and Penrose files have a different grid.

The braided mazes were generated as below and then changed by a short program using the library:
`maze::cycles::braid` at 40% with `Random::new(seed)`, and, for the terrain one, then mud or water on 20% of open
cells, chosen with the same `Random` (the rule `scatter_terrain` in `src/engine/dispatch.rs` uses).

```sh
amazeing generate -o medium-square-braided-71x71.maze --rows 71 --cols 71 --generator wilson --seed 11  # braid 40%, seed 11
amazeing generate -o medium-square-terrain-71x71.maze --rows 71 --cols 71 --generator wilson --seed 12  # braid 40%, terrain 20%, seed 12
amazeing generate -o medium-triangle-braided-89x45.maze --shape triangle --rows 45 --cols 45 --seed 21  # braid 40%, seed 21
amazeing generate -o medium-circular-braided-46x192.maze --shape circular --rows 90 --cols 90 --seed 22  # braid 40%, seed 22
amazeing generate -o medium-voronoi-braided-75x75.maze --shape voronoi --rows 75 --cols 75 --seed 23  # braid 40%, seed 23
```

The CLI has no braid or terrain option; in the app, **Create** has both.
