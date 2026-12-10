# Weighted terrain: design

[Back to the README](../README.md)

Some open cells cost more to cross, which shows where Dijkstra and A* differ from breadth-first search.

## Model

| Terrain | Cost to enter | In a maze file |
|---|---|---|
| Plain | 1 | `1` |
| Mud | 5 | `2` |
| Water | 10 | `3` |

- Terrain is a layer beside the cell data. A mud or water cell is still open (`data` holds `1`), so generators,
  neighbour checks and the other solvers need no changes.
- Blocking a cell, or taking it out of the maze, removes its terrain.
- Files without `2` or `3` load and save exactly as before. Older versions of amazeing reject files that use them.
- The sample `assets/maze/included/medium-square-terrain-71x71.maze` has loops and terrain: from `1,1` to `69,69`,
  `bfs` takes a route costing 367 and `dijkstra` one costing 327.

## Drawing

Mud and water take the theme's `color_mud` and `color_water`. A visited cell, the frontier, the route or the heatmap
drawn on them mixes in about a third of the ground's colour, so the terrain stays visible under a run, in the app,
in videos and in exported pictures and GIFs. The start and goal keep their own colours.

## Solvers

- `a-star`, `dijkstra`, `weighted-a-star`, `bidirectional-a-star`, `ida-star`, `fringe-search` and `jump-search` add the cost of each cell they enter. With the
  `dijkstra` heuristic `a-star` is Dijkstra's algorithm and finds a cheapest route. A heuristic that never
  overestimates the steps left also never overestimates the cost, because every cell costs at least 1; see
  [heuristics](algorithms.md#heuristics) for which are safe on which shape.
- The other solvers ignore terrain. Their routes are still valid, only not necessarily cheap.
- Statistics report the cost of the route and of a cheapest one when the maze has terrain.

## Not covered

Generators themselves do not place terrain. **Terrain** under Build's **More options** turns a share of the open
cells into mud or water once the maze is made, and the editor's **Mud** and **Water** tools paint it by hand. The
distance heatmap counts steps, not cost.
