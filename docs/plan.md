# Plan: more algorithms, shapes and modes

[Back to the README](../README.md) · [Algorithms](algorithms.md) · [App guide](gui.md)

A proposal, researched in December 2026. Phases 1 to 12 are built, except items 7.2 and 8.4, and so is item 13.2; the rest are not. Order and scope are open to change.

Sizes are rough: **S** is about a day's work, **M** several days, **L** more.

## Phases

| Phase | Theme | Items | Size | Needs |
|---|---|---|---|---|
| [1](#phase-1-measure) | Measure | Metrics, comparison reports | S to M | |
| [2](#phase-2-room-lattice-generators) | Room-lattice generators | Binary tree, Eller, Aldous-Broder, Wilson | M | |
| [3](#phase-3-more-generators-and-options) | More generators and options | Cellular, unicursal, growing forest, mix, sparse | M | |
| [4](#phase-4-walkers) | Walkers | Random mouse, Pledge, chain | M | |
| [5](#phase-5-fillers-and-searches) | Fillers and searches | Cul-de-sac, blind alley, all shortest, fringe | M | |
| [6](#phase-6-tilings-with-up-to-eight-neighbours) | Tilings, up to 8 neighbours | Five shapes | M to L | |
| [7](#phase-7-tilings-with-large-cells) | Tilings with large cells | Two shapes with 12 neighbours | M | 6 |
| [8](#phase-8-dual-tilings) | Dual tilings | Floret, deltoidal, tetrakis, triakis | M | 6 |
| [9](#phase-9-simple-play-modes) | Simple play modes | Fog, daily, time trial, terrain, challenges | M | |
| [10](#phase-10-challenge-play-modes) | Challenge play modes | Keys, chaser, race | M | 9 |
| [11](#phase-11-graph-model) | Graph model | Topology interface, file format | L | |
| [12](#phase-12-step-by-step-runs) | Step-by-step runs | New algorithm interface, stepping backwards | L | |
| [13](#phase-13-flat-topologies) | Flat topologies | Wrap-around, circular, Voronoi, Penrose | L | 11 |
| [14](#phase-14-layers-and-surfaces) | Layers and surfaces | 3D, weave, cube | L | 11 |
| [15](#phase-15-living-mazes) | Living mazes | Shifting mazes, replanning, agents | L | 9; 12 helps |
| [16](#phase-16-deferred) | Deferred | Ideas that need a reason or a server | Open | Decision |

Each numbered item is one change with its own commit. Phases without a dependency can be taken in any order.

## What shapes the choices

- **Walls are cells.** Most textbook generators remove walls between cells. Here they need adapting, and may lose
  properties: the adapted `loop-erased-walk` is not uniform, unlike Wilson's method.
- **A grid of rows and columns.** A cell's neighbours are fixed offsets that repeat. Any repeating tiling fits; circular,
  random and non-repeating layouts do not.
- **At most 8 neighbours** (`neighbours_iter` returns an array of that size).
- **Everything repeats from a seed**, and existing seeds must keep giving the same maze.
- **Two forms of each algorithm** (plain and `_stream`).

## Research summary

Mazes are usually classified by dimension, topology, cell tessellation, routing (perfect, braid, unicursal, sparse),
texture and generation focus ([Think Labyrinth](https://www.astrolog.org/labyrnth/algrithm.htm)). amazeing covers
several tessellations and perfect to braided routing; it has no other topologies or dimensions.

- **Generation.** Only Aldous-Broder and Wilson's method sample all perfect mazes equally. Eller's builds a row at a
  time using memory for one row. Binary tree and sidewinder are strongly biased
  ([Wikipedia](https://en.wikipedia.org/wiki/Maze_generation_algorithm)). Two cellular automata make maze-like
  patterns: Maze (B3/S12345) and Mazectric (B3/S1234).
- **Origin shift** turns one perfect maze into another with small steps, so a maze can change as it is used. A library
  [describes it](https://awesome.ecosyste.ms/projects/github.com%2Fcryptocode%2Famazig) as a rediscovery of older work;
  that is not checked here.
- **Solving.** Beyond what is built: random mouse, Pledge and chain (walkers); cul-de-sac and blind-alley filling and
  "all shortest paths" flooding (see the whole maze). D* Lite and LPA* repair a route when the map changes
  ([overview](https://arxiv.org/pdf/1804.07276)). Jump point search needs uniform square grids
  ([Wikipedia](https://en.wikipedia.org/wiki/Jump_point_search)).
- **Weave mazes** pass over and under themselves. A known method places the crossings first and fills in with Kruskal's
  ([example](https://gist.github.com/jamis/856138)).
- **Difficulty** has no agreed measure. Dead ends, solution length and branching are common ingredients, and a long
  solution alone does not make a maze hard ([discussion](https://revk.uk/2019/01/maze-complexity.html)).
- **Games** commonly use fog of war, keys before the exit, patrolling enemies and a daily seed shared by all players
  ([example](https://beeline-web.onrender.com/about/)).

## Phase 1: Measure

**Built.** See the [texture table](algorithms.md#texture) and the [`compare` command](cli.md#compare).

Comes first, so that every later addition can be compared.

| Item | What | Size |
|---|---|---|
| 1.1 | Metrics beside dead ends and junctions: solution length and its share of open cells, average corridor length, turns on the solution, branches off the solution, loop count | S |
| 1.2 | `amazeing compare`: run chosen generators or solvers over many seeds and print a table or CSV | M |
| 1.3 | A "texture" table in the algorithm reference, produced by 1.2 | S |

**Done when** the app and command line report the same numbers, and a fixed seed list reproduces a report.

## Phase 2: Room-lattice generators

**Built.** See [Algorithms](algorithms.md#generators).

These work on rooms at every other row and column, so square and octagon grids only, like `sidewinder`.

| Item | Name | Idea | Size |
|---|---|---|---|
| 2.1 | `binary-tree` | Each room links one of two ways | S |
| 2.2 | `eller` | Row by row with sets | M |
| 2.3 | `aldous-broder` | Random walk until all rooms are reached; samples all mazes on the lattice equally | S |
| 2.4 | `wilson` | The textbook loop-erased walk, beside `loop-erased-walk` | S |

`aldous-broder` was among the procedures removed after 0.9.1. This brings back a generator only.

**Done when** each makes a loop-free maze through every room and refuses other grids with a reason.

## Phase 3: More generators and options

**Built.** The `cellular` item became two generators, `cellular` and `mazectric`.

| Item | Name | Idea | Notes | Size |
|---|---|---|---|---|
| 3.1 | `cellular` | Maze or Mazectric automaton | Result is not connected; needs a joining or pruning pass. Square and octagon first | M |
| 3.2 | `spiral` and `unicursal` | A single path with no junctions | Square first | M |
| 3.3 | `growing-forest` | Several growing trees that merge | All shapes | M |
| 3.4 | Mix setting | Share of newest against random in `growing-tree` | All shapes | S |
| 3.5 | Sparse option | Shorten dead ends, beside braid | All shapes | S |

**Done when** each passes the [checks for any addition](#checks-for-any-addition).

## Phase 4: Walkers

**Built.** `chain` reports its moves only, not its searching.

Solvers that only see where they are.

| Item | Name | Idea | Shortest | Size |
|---|---|---|---|---|
| 4.1 | `random-mouse` | Random turns; needs a step limit | No | S |
| 4.2 | `pledge` | Wall following with a turn count, using real angles from the cell layout | No | M |
| 4.3 | `chain` | Follow a straight line, searching round walls | No | M |

**Done when** each stops with a clear result when there is no route, and its step counts are explained in race mode.

## Phase 5: Fillers and searches

**Built.**

Solvers that see the whole maze.

| Item | Name | Idea | Shortest | Size |
|---|---|---|---|---|
| 5.1 | `cul-de-sac-filling` | Also removes loops that lead nowhere | Keeps every route | M |
| 5.2 | `blind-alley-filling` | Removes all passages that lead back to where they began | Keeps every route | M |
| 5.3 | `flood-all-shortest` | Flood, then show every shortest route | Yes | S |
| 5.4 | `fringe-search` | Between `a-star` and `ida-star` | Yes | M |

**Done when** routes match Dijkstra or breadth-first search wherever a shortest route is promised.

## Phase 6: Tilings with up to eight neighbours

**Built.** Only `dijkstra` is a safe heuristic on these; no others were worked out.

Each repeating shape is a neighbour table, a polygon layout and a name, as `cairo` and `herringbone` were.

| Item | Shape | Vertices | Neighbours | Size |
|---|---|---|---|---|
| 6.1 | `elongated-triangular` | 3.3.3.4.4 | 3 or 4 | S |
| 6.2 | `trihexagonal` (kagome) | 3.6.3.6 | 3 or 6 | M |
| 6.3 | `snub-square` | 3.3.4.3.4 | 3 or 4 | M |
| 6.4 | `rhombitrihexagonal` | 3.4.6.4 | 3, 4 or 6 | M |
| 6.5 | `snub-hexagonal` | 3.3.3.3.6 | 3 or 6 | M |

**Done when** neighbours are mutual, drawn cells that are neighbours share an edge, safe heuristics are worked out and
tested, and every generator and solver that claims all shapes passes.

## Phase 7: Tilings with large cells

**Built, except 7.2.** `truncated-hexagonal` was tried and left out: its cells meet in threes everywhere, so a maze of
open cells with no loops can hardly branch, and only a few percent of the grid ever opened. The eleven regular-polygon
tilings are therefore not complete.

| Item | What | Vertices | Neighbours | Size |
|---|---|---|---|---|
| 7.1 | Allow 12 neighbours | | | S |
| 7.2 | `truncated-hexagonal` | 3.12.12 | 3 or 12 | M |
| 7.3 | `truncated-trihexagonal` | 4.6.12 | 4, 6 or 12 | M |

Phases 6 and 7, with the triangle, square, hexagon and octagon-square grids, complete the eleven tilings by regular
polygons ([list](https://en.wikipedia.org/wiki/List_of_Euclidean_uniform_tilings)).

**Done when** the same checks as phase 6 pass.

## Phase 8: Dual tilings

**Built, except 8.4.** `triakis-triangular` was left out for the same reason as `truncated-hexagonal`. The `rhombus`
grid covers none of these.

First check what the present `rhombus` grid already covers.

| Item | Shape | Dual of | Size |
|---|---|---|---|
| 8.1 | `floret-pentagonal` | snub hexagonal | M |
| 8.2 | `deltoidal` | rhombitrihexagonal | M |
| 8.3 | `tetrakis-square` | truncated square | S |
| 8.4 | `triakis-triangular` | truncated hexagonal | M |

**Done when** the same checks as phase 6 pass.

## Phase 9: Simple play modes

**Built.** Fog uses steps from the walker, not line of sight. A drawn maze is shared as a code rather than a preset, so
that it also works in a browser.

| Item | Mode | What happens | Size |
|---|---|---|---|
| 9.1 | Fog | Only cells near you, or in line of sight, are shown | S |
| 9.2 | Daily maze | The date gives the seed; share a code for shape, size, settings and seed | S |
| 9.3 | Time trial | Timer and best times per code | S |
| 9.4 | Terrain run | Lowest total cost wins, not fewest moves | S |
| 9.5 | Draw and challenge | Paint a maze in the editor and share it as a preset | S |

**Done when** a shared code gives the same maze in the app and the browser.

## Phase 10: Challenge play modes

**Built.** The one door is the goal itself. The chaser moves in turns with you
rather than on a clock, and catching costs time instead of ending the walk: fetching keys from dead ends would otherwise
often be impossible.

| Item | Mode | What happens | Size |
|---|---|---|---|
| 10.1 | Keys and doors | Collect keys before the exit opens | M |
| 10.2 | Chaser | An enemy follows you using a chosen solver | M |
| 10.3 | Race a solver | You and a solver move at the same time | M |

**Done when** keys and enemies are placed from the seed and every maze can be finished.

## Phase 11: Graph model

**Built in a first form.** `Topology` gives cell counts, neighbours and polygons, and the app draws through it; the
algorithms still address cells by row and column, which a topology that is not a grid will have to change. Files may
carry `name=value` settings after the shape, which nothing writes yet.

The step that unusual topologies depend on. Decide it deliberately.

| Item | What | Size |
|---|---|---|
| 11.1 | A topology interface: cell count, neighbours of a cell, polygon of a cell. Today's shapes implement it | L |
| 11.2 | A maze file format that names its topology and settings, still reading today's files | M |

**Done when** every existing seed gives the same maze as before and old files load unchanged.

## Phase 12: Step-by-step runs

Not needed for new topologies, but it halves the work of each later algorithm. The longer it waits, the more there is to
convert.

| Item | What | Size |
|---|---|---|
| 12.1 | A step-by-step algorithm interface, replacing the plain and `_stream` pairs | L |
| 12.2 | Run algorithms as they animate in the browser, instead of computing everything first | M |
| 12.3 | Step backwards through a run | M |

**Done when** every algorithm uses the interface with unchanged results and traces.

**Built.** Each algorithm is one `async` function that waits after each step it shows (`maze::steps`). The plain and
`_stream` functions stay as thin wrappers over it.

## Phase 13: Flat topologies

| Item | Topology | Notes | Size |
|---|---|---|---|
| 13.1 | Wrap-around (torus and cylinder) | For shapes whose pattern allows it | M |
| 13.2 | Circular (theta), built as `circular` | Rings of cells that split as they widen | M |
| 13.3 | Voronoi | Irregular cells from seeded points | M |
| 13.4 | Penrose | Non-repeating rhombi | M |

Heuristics based on row and column stop being meaningful here. Take distances from cell positions instead.

**Done when** generators and solvers that claim all shapes pass on each topology.

## Phase 14: Layers and surfaces

| Item | Topology | Notes | Size |
|---|---|---|---|
| 14.1 | Layered 3D | Floors joined by stairs; show one floor and its neighbours | L |
| 14.2 | Weave | Passages crossing over and under; needs two cells in one place | L |
| 14.3 | Cube surface | Six faces joined at their edges | L |

**Done when** each can be drawn, edited, saved, solved and played.

## Phase 15: Living mazes

| Item | What | Notes | Size |
|---|---|---|---|
| 15.1 | `origin-shift`: the maze slowly changes while staying perfect | Room lattice; square first | M |
| 15.2 | `lpa-star`: reuses its last search when the maze changes | After 15.1, or editing during a run | M |
| 15.3 | `d-star-lite`: the same from a moving start | After 15.2 | M |
| 15.4 | Several agents sharing what they find | Phase 12 helps | L |
| 15.5 | Play in a shifting maze | After 15.1 and phase 9 | M |

**Done when** a changing run repeats from its seed.

## Phase 16: Deferred

Kept in the plan, but not to be started without a decision. Each has an obstacle.

| Item | Idea | Obstacle |
|---|---|---|
| 16.1 | Jump point search | Needs uniform grids with diagonal moves |
| 16.2 | Contraction hierarchies and similar | Built for repeated queries on large road-like maps |
| 16.3 | Genetic and ant colony solvers | Slow, and hard to reproduce or compare |
| 16.4 | Learned solvers | The same, and need a trained model |
| 16.5 | Wave function collapse | Does not promise a connected maze |
| 16.6 | Online play and leaderboards | Need a server |

## Checks for any addition

- The same seed gives the same result, animated and instant.
- Every shape it claims is tested; shapes it cannot handle are refused with a reason, in the app and command line.
- Solvers return a connected open route, or none when there is none. A solver that promises the cheapest matches
  Dijkstra with terrain.
- Generators open every source and do not create loops unless asked.
- It works on the largest maze in the browser build, or the limit is stated.
- Existing seeds are unchanged.
- Updated: the algorithm reference, app and command line guides, completions, presets and changelog.

## Decisions needed

1. **Order:** phases as numbered, or the graph model (11) and step-by-step runs (12) first, so that later work is written
   once?
2. **Square-only generators:** is phase 2 worth it, when it does not work on other shapes?
3. **Direction:** is this mainly a tool for comparing algorithms (favour 1 to 5) or a game (favour 9 and 10)?
4. **Deferred ideas:** does any item of phase 16 now have a reason to be built?

## How reliable the research is

It rests on web searches and a few pages, not on the original papers. Item descriptions, sizes and fit with the code
are judgements to confirm with a prototype, in particular for `cellular`, `pledge`, `wilson` on a room lattice, and
the new tilings.
