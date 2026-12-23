# Algorithms

[Documentation](../README.md) · [Choose a generator](../guide/02-generators.md) · [Choose a solver](../guide/04-solvers.md)

Every generator and solver in amazeing: 32 generators and 27 solvers. Names are the ones used in the app and on the
command line, where the short alias works too.

- [How mazes are modelled](#how-mazes-are-modelled)
- [Generators](#generators)
- [Options after generating](#options-after-generating)
- [Solvers](#solvers)
- [Heuristics](#heuristics)
- [Comparing solvers](#comparing-solvers)

## How mazes are modelled

Walls are **blocked cells**, not edges between cells. A generator starts from a grid of blocked cells and opens some of
them. Many textbook algorithms assume walls on edges, so the versions here are adapted and may not keep their textbook
properties. Each cell's neighbours depend on the shape of the grid.

Starting from the same shape, size, mask, sources, settings and seed gives the same maze.

### Wrapped grids

Square, hexagon and triangle grids can **wrap**: with `wrap=horizontal` the left and right edges join, as on a
cylinder; with `wrap=both` the top and bottom join too, as on a torus. A cell on a joined edge has the cell on the far
edge as a neighbour, so passages leave one side and come back on the other. A torus has no edge at all.

- Columns wrap at any width of 4 or more. Rows wrap only in whole repeats of the shape's row pattern: 2 for hexagons
  and 4 for triangles, counted on the grid as laid out (triangles lay out about twice the rows asked for, and a torus
  keeps the largest multiple of 4 below that), with at least 4 rows, and at least two repeats (8 rows of triangles).
- On a flat grid every cell keeps its neighbours in the same order as before wrapping existed, so seeds keep their
  mazes.
- Every generator with a limit in the [table below](#generators), such as the room generators (`binary-tree`,
  `sidewinder`, `recursive-division`, `wilson` and others) and the labyrinths, needs a flat grid and is refused on a
  wrapped one.
- Which [heuristics](#heuristics) are safe differs across a joined edge.
- Thin walls stay open where a passage crosses the edge. Each such passage is marked by a short coloured bar across
  the edge on both sides, one colour per passage, so the two openings that lead into each other match; the window,
  SVG, PNG and GIF exports all show them, unless **Seam marks** is off (`export --no-seam-marks`). The drawing itself does not repeat across the edge.

### Weave crossings

On a flat square or hexagon grid a passage can run **under** another. The cell where they cross is a **bridge**: it carries one
straight passage over, and the cells on two other, opposite sides are joined to each other by a **tunnel** under it, as one
step. The bridge and the tunnel do not meet.

- `weave` (0–100%) runs once the generator is done, on every generator: it finds blocked cells on both sides of a
  straight open cell, opens them as the tunnel's ends, and closes cells on the way the tunnel short-cuts, so a maze
  without loops keeps none and nothing is cut apart. `0` draws nothing extra, so seeds keep their mazes.
- Solvers, play, hints and the effects step through tunnels with no change of their own. A tunnel covers two cells
  in one step, so distances on the plane overestimate across it: only `dijkstra`, `auto`,
  `geometric` and `landmarks` stay safe, and `auto` and `geometric` count steps.
- Drawn with thin walls, a wall line closes each side of the bridge that faces the tunnel; with block walls the
  bridge tile gets two rails along the passage it carries. On hexagons an end of the tunnel can also touch a cell of
  the passage beside the bridge; a wall, drawn the same way, parts them, so the passages never meet there. A watched build shows the bridges once the maze is done.
- A bridge stands while its cell is open: blocking it by hand takes its tunnel away, and opening it again brings
  both back. A tunnel end blocked by hand just ends the tunnel.
- The maze file keeps the bridges in the first line, as `weave=row,col` and a letter for the way the tunnel runs, split
  by `/`: `square weave=4,7a/9,2d`. `a` is across; `d` is down, on squares; `r` and `l` are down to the right and
  down to the left, on hexagons. Old files open unchanged, and bridges on another shape, on the
  edge, or malformed are left out.

## Floors

A flat square or hexagon maze can have up to 8 **floors**: mazes of one size stacked in one grid, the first at the
top, each split from the next by a row outside the maze. A **stair** joins a cell to the cell at the same place on
the next floor, as one step.

- Each floor is carved on its own by the chosen generator, from the source or, on a floor without one, from the
  cell at the same place as the first source. Generators that need a plain grid or a goal are refused. A hexagon
  floor gets an odd number of rows, so every floor lies the same way.
- After any weave, `stairs` (default 1) are laid between each floor and the next on cells open on both, away from
  the ends, bridges and each other. One stair per floor keeps a maze without loops without them; each further one
  is a loop. Loops, braid, sparse and terrain follow and never close a stair.
- Solvers, play, hints and the effects take stairs with no change of their own. A stair joins cells a floor apart,
  so as with weave only `dijkstra`, `auto`, `geometric` and `landmarks` stay safe. Players take a stair with its own
  key, never by an arrow.
- Both ends of a stair carry a triangle in one colour per stair, pointing toward the floor it leads to, in the
  window and in SVG, PNG and GIF exports.
- The maze file keeps `floors=N` and the stairs as `stairs=row,col` of each end on the upper floor of the pair,
  split by `/`: `square floors=3 stairs=2,5/13,11`. Floors that do not fit the rows, shape or edges count as one, and
  stairs without a floor below are left out.

## Symmetric mazes

A flat maze of one floor can have two matching halves: **mirrored** left to right, or the same after a **half turn**.
One half is made as a maze of its own and copied across a line of wall; one doorway through the line joins the two. Two
mazes without loops and one link are still a maze without loops, whatever the generator.

| Shapes | Mirrored | Half turn |
|---|---|---|
| `square`, `triangle`, `rhombus`, `hexagon`, `brick`, `octagon-square`, `elongated-triangular`, `trihexagonal`, `rhombitrihexagonal`, `truncated-trihexagonal`, `tetrakis-square`, `prismatic-pentagonal`, `basketweave`, `circular` | yes | yes |
| `deltoidal`, `kisrhombille`, `penrose`, `ammann-beenker` | yes | no |
| `cairo`, `snub-square`, `herringbone`, `snub-hexagonal`, `floret-pentagonal`, `pythagorean` | no | yes |
| `voronoi` | no | no |

- Which cells match is read from how the grid is drawn. Cells at the edge without a match are left out of the maze: 2
  to 9 in a hundred on a grid of 30 × 30, up to 20 for `ammann-beenker`, none for `square`, `circular` and `penrose`. A
  small grid that would lose more than a quarter is refused.
- The line is made of the cells that touch the other half: on a square grid one cell thick across an odd side and two
  across an even one. A generator on rooms can leave one more wall on each side of it.
- A mirrored maze has its doorway beside any cell the maze has next to the line, chosen by the seed. A half turn
  leaves only the middle of the grid where it was, so its doorway is there. On a square grid with an even number of
  both rows and columns the middle is a corner of four cells, where a doorway would be a loop, so a half turn is
  refused. On `deltoidal` and `kisrhombille` it is always such a corner.
- The generator, loops, braid, sparse and terrain run on the half before it is copied. Extra loops are shared out, so
  an odd number gives one more. **Alternate routes** limits the routes of the whole maze.
- Starts and goals on the second half count as the matching cells of the first. One on the middle line becomes the
  doorway; it is refused where the doorway cannot be.
- The generator must work on half of the grid: `classical` needs 14 rows and 37 columns, and the labyrinths on
  `circular` need the whole circle.
- Outlines, wrapped grids, floors and weave are left out for now. Without symmetry nothing extra is drawn, so seeds
  keep their mazes.

## Generators

| Name | Alias | Texture or method | Limits |
|---|---|---|---|
| [`dfs`](#dfs) (default) | `d` | Long corridors | |
| [`bfs`](#bfs) | `b` | Random growth from a bag of cells | |
| [`prim`](#prim) | `p` | Short, bushy branches | |
| [`kruskal`](#kruskal) | `k` | Joins scattered pieces | |
| [`growing-tree`](#growing-tree) | `gt` | Between `dfs` and `prim` | |
| [`hunt-and-kill`](#hunt-and-kill) | `hk` | Random walks, restarted by scanning | |
| [`random-walk`](#random-walk) | `rw` | A wanderer that restarts from its own trail | |
| [`loop-erased-walk`](#loop-erased-walk) | `lew` | Walks that drop their own loops | |
| [`beam-search`](#beam-search) | `bs` | Growth pulled towards a destination | |
| [`a-star`](#a-star) | `a` | Growth guided by cost and heuristic | Needs a destination |
| [`recursive-division`](#recursive-division) | `rd` | Straight walls and rooms | Square grids, no mask, one source |
| [`sidewinder`](#sidewinder) | `sw` | Runs joined upwards | Square grids, no mask, one source |
| [`binary-tree`](#binary-tree) | `bt` | Each room leads up or left | Square grids, no mask, one source |
| [`eller`](#eller) | `el` | Row by row, with sets | Square grids, no mask, one source |
| [`aldous-broder`](#aldous-broder) | `ab` | Unbiased, by a random walk | Square grids, no mask, one source |
| [`wilson`](#wilson) | `wi` | Unbiased, by loop-erased walks | Square grids, no mask, one source |
| [`growing-forest`](#growing-forest) | `gf` | Many trees that merge | |
| [`cellular`](#cellular-and-mazectric) | `ca` | Automaton, with loops | Square grids |
| [`mazectric`](#cellular-and-mazectric) | `mz` | Automaton, longer corridors | Square grids |
| [`spiral`](#spiral) | `sp` | One winding corridor | Square grids, no mask, one source |
| [`unicursal`](#unicursal) | `uc` | One path with no junctions | Square grids, no mask, one source, at least 4 by 4 |
| [`houston`](#houston) | `ho` | Unbiased, quicker than `aldous-broder` | Square grids, no mask, one source |
| [`gradient`](#gradient) | `gr` | Corridors leaning to one corner | Square grids, no mask, one source |
| [`edge-kruskal`](#edge-kruskal) | `ek` | Kruskal's method on the rooms | Square grids, no mask, one source |
| [`fractal`](#fractal) | `fr` | Mazes made of smaller mazes | Square grids, no mask, one source |
| [`bsp`](#bsp) | `bp` | Open chambers joined by passages | Square grids, no mask, one source |
| [`ant`](#ant) | `an` | Several corridors growing at once | |
| [`drunkards-walk`](#drunkards-walk) | `dw` | A cave dug by a wanderer | |
| [`classical`](#classical) | `cl` | The Cretan labyrinth, one path to the centre | Square and circular grids, no mask, one source, at least 14 by 18 or 7 rings |
| [`chartres`](#chartres) | `ch` | Four quarters, in the manner of Chartres | Circular grids, no mask, one source, at least 26 rings |
| [`roman`](#roman) | `ro` | A mosaic labyrinth, a quarter at a time | Square grids, no mask, one source, at least 4 by 4 |
| [`origin-shift`](#origin-shift) | `os` | A `binary-tree` maze, shifted until it is mixed | Square grids, no mask, one source |

`recursive-division`, `sidewinder`, `binary-tree`, `eller`, `aldous-broder`, `wilson`, `houston`, `gradient`,
`edge-kruskal`, `fractal`, `bsp`, `origin-shift`, `spiral`, `unicursal` and `roman`, and `classical` on a square grid, link **rooms** on every other row and column of a square grid. `cellular` and `mazectric` need such a grid too,
but accept masks and several sources. The others work on every shape and accept several **sources**. These may grow separate areas
that do not connect, and choosing a destination does not guarantee that it can be reached. The
[shapes guide](shapes.md#the-shapes) pictures every shape.

### dfs

Randomized depth-first growth: follows one path, opening random neighbours, and backs up when it cannot go on. With
several sources each has its own stack, and they take turns.

### bfs

Keeps a bag of candidate cells and opens a random one each time. Despite the name it is not first in, first out.

Generators that carve one cell at a time open a cell only if it touches at most one open cell. The edge of the grid and
cells outside the maze do not count, so cells there are used like any others.

### prim

Picks a random cell on the edge of the maze and opens it if exactly one of its neighbours is open.

### kruskal

First opens a random set of cells that do not touch each other ("rooms", the sources first), then opens cells that join
different pieces without closing a loop. Pieces that could only be joined by a loop are removed, so the result is one
loop-free maze reachable from the sources.

### growing-tree

Like `prim`, but takes either the newest candidate (long corridors) or a random one (branching). The
**mix** setting is the share of picks that take the newest (default 50).

### hunt-and-kill

Walks at random until it is boxed in, then scans the grid row by row for an unopened cell next to the maze and starts
again from there.

### random-walk

Wanders from each source, opening cells while it can. When stuck it restarts from a random cell it passed earlier.

### loop-erased-walk

Adapted from Wilson's method. A walk starts at an untouched cell and goes on until it is next to the maze, erasing any
loop it makes; the walk is then opened. Long walks are abandoned, and after repeated failures the remaining space is
filled in. It does **not** sample all mazes with equal odds, which is why it does not carry Wilson's name. It opens
about as many cells as `dfs`, with a number of dead ends between `dfs` and `prim`.

### beam-search

Each round scores the edge cells by their distance to a destination, plus random noise, and works on the best 16.
Without a destination it aims at the first source. Settings: **heuristic** and **jumble** (the amount of noise).

### a-star

Opens cells in order of the cost to reach them plus the heuristic to the destination. It is a way of drawing a maze,
not a shortest-path search. Settings: **heuristic**, **jumble** (default 2) and **weighting** (`backward` or
`forward`).

### recursive-division

Splits the grid across its longer side with a wall that has one gap, then does the same in each part. Rooms lie on
every other row and column, in step with the source.

### sidewinder

Works row by row. The top row is one corridor; in each later row, cells are joined sideways into runs, and each run is
joined upwards at a random point. This gives a strong directional bias.

### binary-tree

Every room links to the room above it or the one to its left. The top row and left column become straight corridors,
and the whole maze leans towards that corner.

### eller

Works row by row, remembering which rooms of the row are connected. Rooms in different sets may be joined sideways,
every set continues downwards at least once, and the last row joins what is still apart.

### aldous-broder

Wanders over the rooms at random and carves the way into each room it enters for the first time. Every loop-free maze
on the rooms is equally likely. It is slow to find the last few rooms.

### wilson

From a room outside the maze, walks at random until it reaches the maze, erasing the loops it makes, then carves the
walk. It gives every maze on the rooms equally often, like `aldous-broder`. `loop-erased-walk` is an adaptation of this
idea to every shape, and does not have that property.

### growing-forest

Plants a tree at each source and at scattered cells, and grows them all like `growing-tree`, with the same **mix**
setting. A cell touching two different trees joins them. Pieces that could only be joined by a loop are removed and the
rest grows on, so the result is one loop-free maze.

### cellular and mazectric

Starts with walls at random and repeats a rule: a wall appears where exactly three of the eight surrounding cells are
walls, and stays while one to five (`cellular`) or one to four (`mazectric`) of them are. The areas this leaves apart
are then joined by the shortest tunnels. These mazes have loops, including small open patches. The automaton is
computed first, so an animation shows its result spreading from the sources.

### spiral

One corridor winding from a corner to the middle through every room. The seed makes no difference.

### unicursal

A single path with no junctions: a random tree joins blocks of two by two rooms, and the walk around the tree is cut at
one place. A row or column of rooms left over by an odd count is not used.

### houston

Wanders over the rooms like `aldous-broder` until about a third of them are in the maze, then finishes the rest with
walks like `wilson`'s, which are quicker when few rooms remain. Like both, it gives every loop-free maze on the rooms
the same chance.

### gradient

A depth-first walk over the rooms that goes south or east when it can, **mix** percent of the time (default 50; the app
calls it **Lean**). At 0 it is a plain depth-first maze; at 100 the corridors run towards the far corner.

### edge-kruskal

Takes every passage between two neighbouring rooms in random order and opens it unless the rooms are already joined.
This is Kruskal's method as usually taught. `kruskal` above works on single cells and looks different.

### fractal

Halves the rooms again and again, makes each half a maze the same way, then joins the halves by random passages that
form a tree. Every part of the maze is a smaller maze of the same kind.

### bsp

Binary space partition. It splits the rooms into smaller and smaller blocks, opens every room of a small block as one
open chamber (with the pillars between rooms left standing), and joins the two sides of each split with one passage.
Loops form only around the pillars inside a chamber; the passages between chambers form a tree.

### ant

Four walkers carve at once, each going on from its newest cell like `dfs`. A boxed-in walker starts again beside a
random cell already carved. The maze has no loops.

### drunkards-walk

A wanderer from each source opens every blocked cell it steps on, until about two cells in five are open. The result is
a cave: wide in places, with loops, and one piece for each source. Cells outside a mask are never opened.

### Labyrinths

`classical`, `chartres` and `roman` draw historic labyrinths: one path with no junctions from the edge to the centre.
Solvers have no choice to make in them; they are for watching wall followers and the drawing itself. The circuits are
rings around the centre, numbered from the outside, and the path turns from one to another at an **axis**, a line out
from the centre. A turn crosses the circuits between the two it joins, so those stop short of it and turn inside it.
On a circular grid the rings left over go to a solid centre, with the path running through it to the middle cell.
A source off the path is joined to it by a short spur, and the labyrinth is turned to put the source on the path where
it can be.

### classical

The classical, or Cretan, labyrinth of coins and rock carvings, drawn from its seed: 3, 7, 11 or more circuits (a
number 4k+3), as many as the grid holds. The seven-circuit form walks its circuits in the order 3 2 1 4 7 6 5, then the
centre. All turns are at one axis, at twelve o'clock. On a square grid the circuits are rings of rooms. The seed makes
no difference.

### chartres

A labyrinth in the manner of the Chartres Cathedral floor: 11 circuits in four quarters, with turns at the four axes and
the way in at the fifth circuit. Each quarter walks every circuit once and carries one circuit on into the next
quarter. It is not the cathedral's own path. The seed makes no difference.

### roman

A Roman mosaic labyrinth: the square is cut into four quarters, walked one after another from the middle of the bottom
edge (bottom left, top left, top right, bottom right), ending at the centre. The seed picks how each of the first three
quarters is filled: rows, columns, or a meander of rows then columns, either way round. Rooms left over by the odd
sizes the quarters need are not used.

### origin-shift

Starts from a `binary-tree` maze, where every room links towards the first room, the root. Then the root wanders: it links
to a random neighbour, which drops its own link and becomes the root. Each shift opens one passage and closes another, or
changes nothing, so there is always one way between any two rooms. After ten shifts for each room the maze looks like
`wilson`'s, though a few rooms the root never reached still lean towards the first. **Keep changing** in
[Play](gui.md#play-a-maze) makes the same shifts while you walk.

### Texture

Averages over 30 seeds (1 to 30) on a 41 by 41 square grid, with default settings and one source. The solution runs
from the first open cell to the last.

| Generator | Open cells | Dead ends % | Junctions % | Loops | Corridor | Solution | Solution % | Turns | Branches |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `bfs` | 924.3 | 29.5 | 25.7 | 0.0 | 1.7 | 82.0 | 8.9 | 33.9 | 43.5 |
| `dfs` | 914.8 | 16.3 | 15.4 | 0.0 | 3.9 | 211.1 | 23.1 | 116.8 | 39.3 |
| `prim` | 1022.5 | 29.7 | 25.9 | 0.0 | 1.7 | 85.5 | 8.4 | 35.0 | 45.6 |
| `kruskal` | 1015.8 | 34.5 | 25.7 | 0.0 | 1.6 | 120.1 | 11.8 | 53.6 | 68.2 |
| `growing-tree` | 915.9 | 26.5 | 23.9 | 0.0 | 1.9 | 95.9 | 10.5 | 45.5 | 42.4 |
| `hunt-and-kill` | 918.0 | 16.3 | 15.6 | 0.0 | 3.7 | 129.1 | 14.1 | 69.2 | 28.9 |
| `beam-search` | 1024.5 | 30.5 | 26.2 | 0.0 | 1.7 | 83.0 | 8.1 | 30.6 | 48.3 |
| `a-star` | 913.6 | 17.2 | 16.3 | 0.0 | 3.6 | 198.2 | 21.7 | 106.3 | 38.4 |
| `random-walk` | 909.0 | 16.3 | 15.4 | 0.0 | 3.5 | 154.9 | 17.0 | 86.1 | 34.6 |
| `loop-erased-walk` | 909.0 | 24.4 | 22.3 | 0.0 | 2.0 | 107.1 | 11.8 | 47.2 | 43.2 |
| `recursive-division` | 881.0 | 13.5 | 12.0 | 0.0 | 2.9 | 143.5 | 16.3 | 41.3 | 37.0 |
| `sidewinder` | 881.0 | 13.5 | 12.1 | 0.0 | 2.9 | 97.5 | 11.1 | 16.4 | 23.5 |
| `binary-tree` | 881.0 | 12.4 | 12.2 | 0.0 | 3.1 | 81.0 | 9.2 | 17.7 | 19.3 |
| `eller` | 881.0 | 14.2 | 12.3 | 0.0 | 2.8 | 129.5 | 14.7 | 33.5 | 35.2 |
| `aldous-broder` | 881.0 | 14.5 | 12.8 | 0.0 | 2.7 | 124.7 | 14.2 | 33.6 | 34.5 |
| `wilson` | 881.0 | 14.6 | 12.7 | 0.0 | 2.7 | 131.0 | 14.9 | 35.9 | 36.6 |
| `growing-forest` | 1010.2 | 26.7 | 24.2 | 0.0 | 1.9 | 119.0 | 11.8 | 57.5 | 51.9 |
| `cellular` | 913.4 | 11.1 | 26.7 | 80.4 | 2.4 | 78.0 | 8.5 | 28.6 | 34.6 |
| `mazectric` | 866.5 | 9.0 | 16.1 | 34.4 | 3.8 | 84.8 | 9.8 | 22.8 | 24.6 |
| `spiral` | 881.0 | 0.2 | 0.0 | 0.0 | 879.0 | 81.0 | 9.2 | 1.0 | 1.0 |
| `unicursal` | 799.0 | 0.3 | 0.0 | 0.0 | 797.0 | 359.1 | 44.9 | 59.7 | 2.0 |
| `houston` | 881.0 | 14.5 | 12.8 | 0.0 | 2.7 | 129.7 | 14.7 | 36.9 | 36.0 |
| `gradient` | 881.0 | 4.4 | 4.1 | 0.0 | 11.0 | 547.3 | 62.1 | 176.1 | 26.7 |
| `edge-kruskal` | 881.0 | 15.3 | 13.2 | 0.0 | 2.5 | 119.1 | 13.5 | 33.9 | 35.8 |
| `fractal` | 881.0 | 14.1 | 12.4 | 0.0 | 2.8 | 136.9 | 15.5 | 40.6 | 37.9 |
| `bsp` | 971.0 | 4.9 | 19.9 | 90.0 | 2.2 | 131.9 | 13.6 | 31.6 | 54.4 |
| `ant` | 1005.3 | 16.0 | 15.1 | 0.0 | 3.9 | 209.3 | 20.8 | 117.3 | 35.5 |
| `drunkards-walk` | 672.0 | 1.6 | 87.0 | 492.3 | 1.2 | 56.3 | 8.4 | 12.8 | 74.5 |
| `origin-shift` | 881.0 | 14.3 | 12.5 | 0.0 | 2.7 | 117.1 | 13.3 | 32.8 | 33.1 |

**Open cells**, dead ends, junctions and loops describe the whole maze; dead ends and junctions are shares of its open
cells, and loops counts the independent cycles. **Corridor** is the average length of a run of cells with exactly two
open neighbours. **Solution** is the length of a shortest route in cells, **Solution %** its share of the open cells,
**Turns** the places where it changes heading by more than 30 degrees, and **Branches** the openings leading off it.

### Difficulty

A walk from a start to a goal is rated from 0 to 100 and given a level. The score weighs, each capped at 1:

| Part | Measure | Weight |
|---|---|---:|
| Branching | openings off a shortest route per cell of it, over 0.8 | 30% |
| Depth | mean steps from a dead end off the route to the nearest junction, over 8 | 25% |
| Hidden | share of the open cells off the route | 15% |
| Size | ln(open cells) over ln(2500) | 20% |
| Turns | turns per cell of the route, over 0.8 | 10% |

Levels: **Easy** below 47, **Medium** 47 to 52, **Hard** 53 to 59, **Expert** 60 and up. These are the quartiles of every
generator's scores on square, hexagon, triangle and circular grids of 10, 25 and 50 (seed 3, from the middle to the
farthest cell), so each level holds about a quarter of them. Which generator is used moves the score the most: `dfs`,
`spiral` and the labyrinths rate low, `prim`, `bfs` and `drunkards-walk` high; size raises every one. A labyrinth walked
from one end of its path to the other is Easy; started part way, the rest of the path counts as a deep wrong turn.

Asking for a difficulty tries up to 32 seeds, the first being the one given, and keeps the first maze of that level, or
the closest if none is. The maze and its code keep the seed found, so it makes the same maze again.

## Options after generating

- **Extra loops** opens blocked cells inside an already connected area, to make alternative routes. `0` changes
  nothing. The choice is random and greedy and may fall short of the number asked for.
- **Braid** (0–100%) removes that share of dead ends by opening a cell beside each. It never joins separate areas,
  leaves sources and the destination alone, and a few dead ends with no suitable cell remain.
- **Sparse** (0–100%) turns that share of the open cells back into walls, a tip of a dead end at a time. Nothing is cut
  apart, and sources and the destination stay. It never takes a bridge.
- **Weave** (0–100%), on flat square and hexagon grids, lays a tunnel under about that share of the places where one fits, so
  passages cross; see [weave crossings](#weave-crossings).

Weave runs first, right after the generator, then extra loops and braid, and sparse last. A maze without loops has exactly one path between two connected cells.

## Solvers

| Name | Alias | Finds | Uses terrain cost | Uses a heuristic |
|---|---|---|---|---|
| [`dfs`](#solver-dfs) (default) | `d` | A path | No | No |
| [`bfs`](#solver-bfs) | `b` | Shortest in steps | No | No |
| [`bidirectional-bfs`](#solver-bidirectional-bfs) | `bbfs` | Shortest in steps | No | No |
| [`dead-end-filling`](#solver-dead-end-filling) | `def` | Shortest in steps | No | No |
| [`a-star`](#solver-a-star) | `a` | Cheapest, with a safe heuristic | Yes | Yes |
| [`bidirectional-a-star`](#solver-bidirectional-a-star) | `ba` | Cheapest, with a safe heuristic | Yes | Yes |
| [`ida-star`](#solver-ida-star) | `ida` | Cheapest, with a safe heuristic, or gives up | Yes | Yes |
| [`weighted-a-star`](#solver-weighted-a-star) | `wa` | Within the weight of the cheapest, with a safe heuristic | Yes | Yes |
| [`greedy-best-first`](#solver-greedy-best-first) | `gbf` | A path | No | Yes |
| [`beam-search`](#solver-beam-search) | `bs` | A path; may miss one | No | Yes |
| [`tremaux`](#solver-tremaux) | `tm` | A path | No | No |
| [`flood-fill`](#solver-flood-fill) | `ff` | A path | No | No |
| [`wall-follower`](#solver-wall-follower) | `wf` | A path; may miss one when there are loops | No | No |
| [`left-wall-follower`](#solver-left-wall-follower) | `lwf` | A path; may miss one when there are loops | No | No |
| [`random-mouse`](#solver-random-mouse) | `rm` | A path, or gives up | No | No |
| [`pledge`](#solver-pledge) | `pl` | A path; may miss one | No | No |
| [`chain`](#solver-chain) | `ch` | A path | No | No |
| [`cul-de-sac-filling`](#solver-cul-de-sac-filling) | `csf` | Shortest in steps | No | No |
| [`blind-alley-filling`](#solver-blind-alley-filling) | `baf` | Shortest in steps | No | No |
| [`flood-all-shortest`](#solver-flood-all-shortest) | `fas` | Shortest in steps, marking all of them | No | No |
| [`fringe-search`](#solver-fringe-search) | `fr` | Cheapest, with a safe heuristic | Yes | Yes |
| [`dijkstra`](#solver-dijkstra) | `dj` | Cheapest | Yes | No |
| [`lee`](#solver-lee) | `le` | Shortest in steps | No | No |
| [`iterative-deepening`](#solver-iterative-deepening) | `id` | Shortest in steps, or gives up | No | No |
| [`jump-search`](#solver-jump-search) | `js` | Cheapest, with a safe heuristic | Yes | Yes |
| [`swarm`](#solver-swarm) | `sw` | A path | No | Yes |
| [`ant-colony`](#solver-ant-colony) | `ac` | A path, or gives up | No | No |

All solvers work on every shape. The app and the command line say so when a solver found no path although one exists.

### Searches

<a id="solver-dfs"></a>**dfs** follows one branch as far as it can before trying another. The path it finds can be far
from the shortest.

<a id="solver-bfs"></a>**bfs** spreads out one step at a time, so the first path to reach the destination is a shortest
one in steps.

<a id="solver-bidirectional-bfs"></a>**bidirectional-bfs** spreads from both ends, a whole layer at a time from the
smaller side, until they meet. It usually visits fewer cells than `bfs`, though not always.

<a id="solver-a-star"></a>**a-star** explores in order of the cost so far plus the heuristic to the destination. With
the `dijkstra` heuristic it is Dijkstra's algorithm.

<a id="solver-weighted-a-star"></a>**weighted-a-star** multiplies the heuristic by a **weight** from 1 to 10 (default
2). A higher weight usually visits less and accepts a worse route. With a safe heuristic, the route costs at most the
weight times the cheapest. It has no effect with `dijkstra`, the default heuristic.

<a id="solver-bidirectional-a-star"></a>**bidirectional-a-star** runs from both ends with balanced estimates and stops
only when no better meeting is possible. It can visit more cells than `a-star`.

<a id="solver-ida-star"></a>**ida-star** repeats depth-first searches with a rising cost limit. It needs little memory
but repeats a lot of work, and **gives up after 100,000 steps**, which large mazes with loops can easily reach.

<a id="solver-greedy-best-first"></a>**greedy-best-first** always goes to the cell that looks closest to the
destination, ignoring the cost so far.

<a id="solver-beam-search"></a>**beam-search** is a layered search that keeps only the 16 most promising cells of each
layer, so it can miss a path that exists.

### Methods that fill or walk

<a id="solver-dead-end-filling"></a>**dead-end-filling** fills dead ends until none are left, then searches what
remains. The animation shows the cells being filled.

<a id="solver-wall-follower"></a>**wall-follower** walks with the right hand on a wall and drops the loops from its
route. It always arrives in a maze without loops; with loops the destination may be on a separate "island", and it then
gives up.

<a id="solver-left-wall-follower"></a>**left-wall-follower** is the same with the left hand, so the two can race.

<a id="solver-random-mouse"></a>**random-mouse** takes a random way at every cell and turns back only at dead ends.
The same ends always give the same walk. It **gives up after 100,000 moves**, which large mazes easily exceed.

<a id="solver-pledge"></a>**pledge** heads the way the destination lay at the start, follows a wall with its right
hand when that way is shut, and adds up its turns, using the angles between cells, to know when to leave the wall.
The method is made for getting out of a maze, so it can walk past a destination inside one, above all across open
ground. It gives up when it repeats itself, or after 100,000 moves.

<a id="solver-chain"></a>**chain** follows a straight line to the destination and, where a wall is in the way, searches
for the nearest cell further along the line. It finds a path whenever one exists. Its steps are its moves; the searching
around walls is not shown or counted.

<a id="solver-cul-de-sac-filling"></a>**cul-de-sac-filling** fills dead ends, and also corridors that leave a junction and
come straight back to it, until neither is left. No cell of any route is filled, and the shortest route is returned.

<a id="solver-blind-alley-filling"></a>**blind-alley-filling** fills every cell that is on no route between the two ends,
leaving exactly the cells of all routes that do not repeat a cell. It returns the shortest.

<a id="solver-flood-all-shortest"></a>**flood-all-shortest** floods from the destination until it reaches the source.
The app marks the cells of **every** shortest route (in steps); one of them is the returned path.

<a id="solver-fringe-search"></a>**fringe-search** works through a list of cells depth first up to a limit on the
estimated total cost, then raises the limit for those it put off. Unlike `ida-star` it remembers costs, and with a safe
heuristic it finds the cheapest route.

<a id="solver-dijkstra"></a>**dijkstra** is `a-star` with the `dijkstra` heuristic, whatever heuristic is chosen, so it
can race `a-star` under its own name and finds a cheapest route over terrain.

<a id="solver-lee"></a>**lee** is Lee's wave method: it marks every cell with its distance one wave at a time until the
wave reaches the destination, then walks back from the destination through cells one wave nearer. The route is a
shortest one in steps.

<a id="solver-iterative-deepening"></a>**iterative-deepening** repeats depth-first searches with a rising depth limit,
so the first route found is a shortest one in steps, using little memory. It repeats a lot of work and **gives up after
100,000 steps**.

<a id="solver-jump-search"></a>**jump-search** is `a-star` over the cells where something happens: the two ends and
every cell with other than two open neighbours. From each it jumps along every corridor to the next such cell, adding up
the costs on the way, so long corridors cost one step. With a safe heuristic it finds a cheapest route and usually
visits far fewer cells than `a-star`. It is named for jump point search but uses corridors, not straight lines, so it
works on every shape.

<a id="solver-swarm"></a>**swarm** searches from both ends at once, each side always going on from the cell the
heuristic thinks nearest to the other end, and stops when the two meet. The route is a path, not always a short one.

<a id="solver-ant-colony"></a>**ant-colony** sends ants out from the source in rounds; they prefer cells that earlier
ants used on short trips. The shortest trip found, with its loops cut, is the route. It gives up when no ant arrives,
which large mazes with loops can easily cause. The same ends always give the same run.

<a id="solver-tremaux"></a>**tremaux** walks, marks where it has been and backtracks from dead ends. It finds a path
whenever one exists.

<a id="solver-flood-fill"></a>**flood-fill** is the micromouse method. It sees only the neighbouring cells, assumes the
rest is open, and updates its distances each time it finds a wall. It is slow on very large mazes.

`tremaux`, `flood-fill`, `random-mouse`, `pledge`, `chain`, `ant-colony` and the wall followers move one cell at a time, including
back the way they came, so their step counts in a race are not directly comparable with the searches. The fillers take
one step for each cell they fill.

`flood-fill`, `tremaux`, both wall followers and `random-mouse` are also ways to explore on the app's
[Mouse tab](gui.md#mouse), where the mouse sees only the walls beside and ahead of it, then goes back and runs the best
route it found.

## Heuristics

A heuristic estimates the distance left to the destination. It is **safe** when it never overestimates, which the
"cheapest" and "within the weight" promises above depend on.

| Name | Alias | Estimate | Safe on |
|---|---|---|---|
| `auto` (default for solvers) | `a` | The strongest safe estimate for the shape: exact steps on an open grid for every repeating shape, a ring and turning bound on `circular`, and `geometric` on `voronoi`, `penrose` and `ammann-beenker` | Every shape |
| `landmarks` | `l` | The cheapest costs from up to 8 far-apart cells, walls and terrain included, or `auto` where larger | Every shape |
| `geometric` | `g` | Straight line between cell centres, over the longest step between two neighbours' centres | Every shape |
| `dijkstra` (default for generators) | `d` | Always zero | Every shape |
| `manhattan` | `m` | Row difference plus column difference | `square` |
| `euclidean` | `e` | Straight line | `square` |
| `chebyshev` | `c` | The larger of the two differences | `triangle`, `square`, `rhombus`, `hexagon`, `brick`, `cairo`, `elongated-triangular`, `trihexagonal`, `snub-square`, `floret-pentagonal`, `deltoidal`, `tetrakis-square`, `prismatic-pentagonal`, `kisrhombille` |
| `octile` | `o` | Diagonal-move distance | `square` |
| `hex` | `x` | Steps on a hexagon grid | `square`, `rhombus`, `hexagon`, `brick`, `cairo`, `elongated-triangular`, `tetrakis-square` |

The safe shapes are checked by a test on open grids of several sizes: walls only lengthen routes and terrain costs at
least one step, so a heuristic safe on the open grid is safe in every maze of that shape. On a shape the heuristic is
not safe on, it may overestimate; it still guides `weighted-a-star` and greedy searches, but a cheapest route is no
longer promised. On `octagon-square`, `herringbone`, `rhombitrihexagonal`, `snub-hexagonal`,
`truncated-trihexagonal`, `pythagorean`, `basketweave`, `circular`, `voronoi`, `penrose` and `ammann-beenker` only `dijkstra`,
`geometric`, `auto` and `landmarks` are safe.

On a wrapped grid `manhattan` and `euclidean` measure the shorter way round each joined edge, so they stay safe on
`square`; `auto` is `manhattan` there, exact on an open grid. `chebyshev`, `octile` and `hex` measure on the flat plane
and are not safe across a joined edge. On wrapped hexagon and triangle grids, and on any grid with tunnels or stairs,
only `dijkstra`, `geometric`, `auto` and `landmarks` are safe, and `auto` and `geometric` count steps. Generators
always measure on the flat plane, so a seed keeps its maze.

`geometric` is safe because no step moves further than the longest step between neighbours' centres. Of the
heuristics that do not look at the walls, `auto` is at least as close to the true distance as any that is safe on the
shape, so it does least work:

- On square grids it is `manhattan`, and on hexagon and brick grids `hex`, both exact on an open grid.
- On the other repeating shapes it counts the steps between the two cells on a larger open grid of the same shape,
  worked out once per shape and size (a few milliseconds) and reused. The maze's grid sits inside that grid with the
  same neighbours, so no route in the maze is shorter; on an open grid it is exact.
- On `circular` a route either passes the centre, crossing every ring from both ends, or stays out at some least
  ring, where no step turns further than one cell of that ring. The smaller of these bounds is the estimate.
- On `voronoi`, `penrose` and `ammann-beenker`, which do not repeat, it is `geometric`.

`landmarks` sees the walls. Before a solve it picks up to 8 open cells far apart: the first open cell, on the maze's edge, then
each the costliest to reach from those already picked, and works out the cheapest cost from each to every cell. Going from a landmark to the goal costs
no more than going there by way of the current cell, so how much nearer the goal is to a landmark bounds the cost left
from below; it is safe in every maze, terrain included, and in perfect mazes often close to exact. The tables cost one
search per landmark: breadth-first without terrain, and with one bucket per cost with it. They are made the first time a maze is solved with `landmarks` and kept while its
cells, terrain, shape, joined edges, tunnels and stairs stay the same, so a race, Statistics and the overlay share them; the last few mazes are
kept. Making them is not part of the search's steps; Statistics and `report` show how long it took. A watched run in the app
can replay it first (**Show landmarks getting ready**, off by default): each landmark in the order picked, and the cells it reaches in up to 30 bands of cost, nearest first.

On the sample mazes A* visits 50–75% fewer cells with `landmarks` than with `auto`. Making the tables costs more than
one search saves, but only once per maze: on a 101×101 perfect square maze making them takes about 1.7 ms, and A*
then takes about 0.2 ms with `landmarks` against 0.37 ms with `dijkstra` or `auto`.

How close each heuristic comes to the true distance, on average, on an open grid (1.00 is exact):

| Shape | Strongest safe heuristic | Strength |
|---|---|---|
| `square` | `manhattan` (= `auto`) | 1.00 |
| `hexagon`, `brick` | `hex` (= `auto`) | 1.00 |
| Every other repeating shape | `auto` | 1.00 (`chebyshev` 0.56–0.83, `hex` 0.68–0.95 where safe) |
| `circular` | `auto` | 0.71 |
| `penrose` | `auto` (`geometric`) | 0.81 |
| `voronoi` | `auto` (`geometric`) | 0.66 |

Walls are not in these numbers: in a perfect maze the route is often many times the straight distance, which only
`landmarks` sees.

Generators cannot use `geometric`, `auto` or `landmarks`: a maze made from a seed must not depend on
floating-point layout, on what `auto` picks, or on the maze it is carving.

Heuristics are used by the `a-star` and `beam-search` generators and by the solvers marked in the table above.

## Comparing solvers

- **Results** on the Solve tab, and from `amazeing solve`, show the route length, the shortest length, the
  cells visited, the time taken and, with [terrain](terrain.md), the cost.
- **Compare another** runs two to nine solvers side by side; see the [app guide](gui.md#compare-solvers).
- **Heatmap** colours cells by visit order or by distance from the source.
- **Show every path** lists all simple paths, up to a limit (default 100) and a fixed amount of work. It says when it
  stopped early, and always includes a shortest path.

`bfs` and `dfs` take time and memory in proportion to the cells they explore; the priority-queue searches add a
logarithmic factor. An animated run also spends time and memory building the displayed path at each step.
