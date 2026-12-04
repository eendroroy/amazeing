# Algorithm plan

[Back to the README](../README.md) · [Feature plan](roadmap.md) · [App guide](gui.md) · [Command line guide](cli.md)

New generators and solvers, now that seeds, statistics and race mode make them comparable. All six phases are built.

## What is there now

- **Generators:** bfs, dfs, prim, kruskal, growing-tree, hunt-and-kill, beam-search, a-star, random-walk, loop-erased-walk, recursive-division,
  sidewinder.
- **Solvers:** bfs, dfs, greedy-best-first, beam-search, a-star (dijkstra is one of its heuristics),
  dead-end-filling, wall-follower, bidirectional-bfs, weighted-a-star, bidirectional-a-star, tremaux,
  flood-fill, ida-star, left-wall-follower.

## What a new algorithm must do

- **Work on every shape**, using only `Node::neighbours_iter`, unless it is clearly marked as limited.
- **Fit the cell model.** Walls are blocked cells, not edges between cells. Many textbook generators assume edges, so
  they need adapting and may lose their textbook properties.
- **Repeat from a seed:** draw only from `maze::Random`, and never depend on `HashMap` or `HashSet` iteration order.
- **Keep existing seeds unchanged.** A new algorithm must not alter what an existing one draws.
- **Report its progress** as traces, in both the instant and the animated form.
- **Say what it guarantees:** shortest path or not, and whether it respects terrain cost.

## Solvers

| Item | Name | What it shows | Shortest path | Terrain cost | Size |
|---|---|---|---|---|---|
| 1.1 | `bidirectional-bfs` | Two searches meeting, often with fewer cells visited than bfs | Yes, in steps | No | Small |
| 1.2 | `weighted-a-star` | Trading route quality for speed, set by a weight | Within the weight (see below) | Yes | Small |
| 3.1 | `bidirectional-a-star` | The same idea with a heuristic; the stopping rule is easy to get wrong | Yes | Yes | Medium |
| 3.2 | `tremaux` | A walker that marks passages, and unlike wall-follower copes with loops | No | No | Medium |
| 6.1 | `flood-fill` | The micromouse method: walk, discover walls, update distances | No on the first run | No | Medium |
| 6.2 | `ida-star` | A* with very little memory, at the price of repeated work | Yes | Yes | Medium |

Notes:

- The `weighted-a-star` bound holds only with a heuristic that never overestimates on that shape. Check each
  heuristic and shape pair before the app or the guides claim it.
- `ida-star` can take extremely long on large mazes with loops. It needs a step limit and a clear "gave up" result.
- `tremaux` and `flood-fill` move one cell at a time, so their step counts in a race are not comparable with the
  frontier searches without saying so.
- A left-hand option for `wall-follower` is a very small extra.

## Generators

| Item | Name | Texture and purpose | Shapes | Size |
|---|---|---|---|---|
| 2.1 | `random-walk` | Wanders and carves where allowed, restarting from the carved area when stuck | All | Small |
| 4 | `loop-erased-walk` | Adapted from Wilson's method: walk until reaching the maze, erase loops, carve | All | Medium |
| 2.2 | `braid` | Not a generator but an option: remove a chosen share of dead ends | All | Small to medium |
| 5.2 | `recursive-division` | Long straight walls and rooms, very unlike the others | Square only | Medium |
| 5.3 | `sidewinder` | Strong directional bias, a good teaching example | Square only | Small |

Notes:

- `loop-erased-walk` will **not** give the uniform sampling Wilson's method is known for, because of the cell model.
  The name avoids promising it. Prototype it first: erased walks may often be impossible to carve, which would make
  it slow or leave large blocked areas.
- `braid` fits beside **Extra loops** and should share its code in `maze/cycles.rs`.
- Square-only generators need the app and command line to refuse or hide them for other shapes. Build that once,
  with the first of them.
- Several sources must either work or be refused with a message.

## Phases

Each numbered item is one reviewable change with its own commit. A phase is finished when its items meet the
[tests](#tests) below and the guides are updated.

| Phase | Theme | Items | Size |
|---|---|---|---|
| 1 | Quick comparisons | Bidirectional bfs, weighted A* | Small |
| 2 | New textures | Random walk, braid | Small to medium |
| 3 | Smarter searches and walkers | Bidirectional A*, Trémaux | Medium |
| 4 | Experiment | Loop-erased walk | Medium |
| 5 | Square-only generators | Shape limits, recursive division, sidewinder | Medium |
| 6 | Optional | Flood fill, IDA*, left-hand wall follower | Medium |

### Phase 1: Quick comparisons

**Status:** done.

- **1.1 `bidirectional-bfs`.** Done when its path length equals bfs on every shape and race mode shows both fronts.
- **1.2 `weighted-a-star`.** Adds a weight setting. Done when weight 1 matches a-star and the setting is in the app,
  presets and command line.

### Phase 2: New textures

**Status:** done. Braid opens a cell beside a dead end; a few dead ends have no such cell and stay.

- **2.1 `random-walk`.** Done when it is repeatable from a seed and carves a reasonable share of every shape.
- **2.2 `braid`.** Done when the chosen share of dead ends is removed without joining separate areas.

### Phase 3: Smarter searches and walkers

**Status:** done.

- **3.1 `bidirectional-a-star`.** Done when its path cost matches dijkstra, with and without terrain.
- **3.2 `tremaux`.** Done when it finds a route on mazes with loops wherever one exists.

### Phase 4: Experiment

**Status:** done; kept.

Measured on 101×101 mazes of square, hexagon, cairo, triangle, octagon-square and herringbone, five seeds each: it opens
about as many cells as `dfs` (about 10% fewer on octagon-square), with a number of dead ends between `dfs` and `prim`.
A 500×500 maze takes well under half a second. On one seed each of four of those shapes, the walks themselves carved 82%
to 93% of the maze and the final filling in did the rest.

- **4.1 Prototype `loop-erased-walk`.** Measure carved share and running time on every shape.
- **4.2 Keep or drop it.** Add it only if 4.1 gives good mazes; otherwise record why here.

### Phase 5: Square-only generators

**Status:** done. Octagon grids are allowed too, having the same neighbours as square ones. Masks and several sources are
refused.

- **5.1 Shape limits.** The app and command line hide or refuse a generator the shape does not support.
- **5.2 `recursive-division`.** Needs 5.1.
- **5.3 `sidewinder`.** Needs 5.1.

### Phase 6: Optional

**Status:** done. The left hand is a solver of its own, `left-wall-follower`, rather than a setting, so that the two can
race. `ida-star` gives up after 100,000 steps.

- **6.1 `flood-fill`.**
- **6.2 `ida-star`**, with a step limit.
- **6.3 Left-hand option** for `wall-follower`.

## For each addition

- The implementation in `maze/solver.rs` or `maze/generator.rs`. Both files are large, so consider one module per
  algorithm first.
- The kind in `engine/procedure.rs` with a short alias, and both dispatch functions in `engine/dispatch.rs`.
- Controls in `gui/forms.rs` for any new setting, also saved in presets and offered on the command line.
- `make completions`, the [app guide](gui.md) and the [command line guide](cli.md).

## Tests

- **All:** every shape it claims, the same result from the same seed, and identical instant and animated results.
- **Solvers:** the path is connected and open from start to end; no path when there is none; mazes with and without
  loops. Optimal ones match bfs, or dijkstra on terrain.
- **Generators:** every source ends up open, the result has no loops unless asked for, and a minimum share of cells
  is carved.

## Worth deciding first

- The [feature plan](roadmap.md) leaves open a step-by-step interface to replace the paired plain and `_stream`
  functions. Doing it first means writing each new algorithm once instead of converting it later. It is a large
  change; for phases 1 and 2 alone, it can wait.

## Left out

- Jump point search: it relies on uniform square grids with diagonal moves.
- Pledge: it relies on turn angles, which differ between these shapes.
- Eller's and binary tree generators: row-based, adding little beside `sidewinder`.
- Genetic, ant colony and learned solvers: slow and hard to reproduce or compare.
