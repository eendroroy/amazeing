# Demo videos

[Documentation](../README.md) · [Worked examples](README.md) · [Record a video](../guide/09-export.md#record-a-watched-run) · [YouTube channel](https://www.youtube.com/@eendroroy)

Watch searches race, then see how solvers and generators differ, two at a time. Select a picture to play its video.

## Featured: four guesses, one maze

[![Four panels show A* on the same maze, two already at the goal and two still searching](https://img.youtube.com/vi/PFZzRdzuWtk/maxresdefault.jpg)](https://www.youtube.com/watch?v=PFZzRdzuWtk)

A* runs four times, each with another way to guess the distance left: `geometric`, `landmarks`, `dijkstra` and `auto`.
Pick a winner, then watch [the race](https://www.youtube.com/watch?v=PFZzRdzuWtk&t=15s) or skip to [the results](https://www.youtube.com/watch?v=PFZzRdzuWtk&t=45s).

Octagon-square cells · 0:51 · [how the guesses work](../reference/algorithms.md#heuristics)

## How a search finds the way

### Same maze, two searches: which wanders more?

| BFS spreads out | DFS dives in |
|:---:|:---:|
| [![BFS has searched a patch around the start of a square maze](https://img.youtube.com/vi/h8q5vi68fz0/mqdefault.jpg)](https://www.youtube.com/shorts/h8q5vi68fz0) | [![DFS has gone deep into the far side of the same maze](https://img.youtube.com/vi/9F8XRL7lnIU/mqdefault.jpg)](https://www.youtube.com/shorts/9F8XRL7lnIU) |
| Branches grow together, so much of the maze stays unsearched. | Runs to the far side first, then has to back all the way out. |
| Square · 0:41 · [how it works](../reference/algorithms.md#solver-bfs) | Square · 1:10 · [how it works](../reference/algorithms.md#solver-dfs) |

**Try it:** [open a similar maze](https://eendroroy.github.io/amazeing/app/#code=square;31x41;dfs;seed=42;start=0,0&solve=bfs). On **Solve**, click **+ Compare another**, pick **DFS**, then **Watch**.

### How far is the goal: straight, or in steps?

| A* with Euclidean | A* with Octile |
|:---:|:---:|
| [![A* with the euclidean guess halfway across a hexagon maze](https://img.youtube.com/vi/uwBSBczHJNg/mqdefault.jpg)](https://www.youtube.com/watch?v=uwBSBczHJNg) | [![A* with the octile guess halfway across a hexagon maze](https://img.youtube.com/vi/MRt7X6JGDuo/mqdefault.jpg)](https://www.youtube.com/watch?v=MRt7X6JGDuo) |
| Guesses the straight-line distance to the goal. | Guesses the steps, with diagonal moves allowed. |
| Hexagon · 0:22 · [how it works](../reference/algorithms.md#heuristics) | Hexagon · 0:53 · [how it works](../reference/algorithms.md#heuristics) |

**Try it:** [open a hexagon maze](https://eendroroy.github.io/amazeing/app/#code=hexagon;31x41;dfs;seed=42;start=0,0&solve=a-star). On **Solve**, change **Heuristic** and compare **Visited**.

### Ignore the walls, or learn them first?

| A* with Manhattan | A* with Landmarks |
|:---:|:---:|
| [![A* with the manhattan guess halfway across a square maze](https://img.youtube.com/vi/LkxyikxTX6Y/mqdefault.jpg)](https://www.youtube.com/watch?v=LkxyikxTX6Y) | [![A* with landmarks has reached the goal, the searched cells lit up](https://img.youtube.com/vi/2kg8dJSwa5A/mq3.jpg)](https://www.youtube.com/shorts/2kg8dJSwa5A) |
| Counts rows and columns to the goal, as if no wall stood there. | Measures the maze from far-apart cells, so its guess knows the walls. |
| Square · 0:22 · [how it works](../reference/algorithms.md#heuristics) | Hexagon · 0:15 · [how it works](../reference/algorithms.md#heuristics) |

**Try it:** [open a square maze](https://eendroroy.github.io/amazeing/app/#code=square;41x61;dfs;seed=42;start=0,0&solve=a-star). On **Solve**, set **Heuristic** to each in turn.

## How a maze grows

### Spread out, or follow one path?

| BFS | DFS |
|:---:|:---:|
| [![BFS has grown a round patch of maze from the middle](https://img.youtube.com/vi/st8RLTgAuuE/mqdefault.jpg)](https://www.youtube.com/watch?v=st8RLTgAuuE) | [![DFS has drawn one long winding path from the middle](https://img.youtube.com/vi/iyxUARc2T2g/mqdefault.jpg)](https://www.youtube.com/watch?v=iyxUARc2T2g) |
| Opens cells at random along its edge, so it spreads from the middle. | Follows one path until it is stuck, then backs up to fill the gaps. |
| Square · 2:02 · [how it works](../reference/algorithms.md#bfs) | Square · 0:54 · [how it works](../reference/algorithms.md#dfs) |

**Try it:** [open a BFS maze](https://eendroroy.github.io/amazeing/app/#code=square;31x41;bfs;seed=42). On **Build**, click **Watch**, then switch **Method** to **DFS**.

### What if there are more starts, or more sides?

| DFS from five starts | DFS on hexagons |
|:---:|:---:|
| [![Green paths grow from several places in one grid](https://img.youtube.com/vi/fL93bHyf6-M/mqdefault.jpg)](https://www.youtube.com/watch?v=fL93bHyf6-M) | [![A red path winds through a grid of hexagons](https://img.youtube.com/vi/twafvSeVQOs/mqdefault.jpg)](https://www.youtube.com/watch?v=twafvSeVQOs) |
| Five paths take turns and share out the grid. | The same walk, with six ways out of a cell. |
| Square · 1:38 · [how it works](../reference/algorithms.md#dfs) | Hexagon · 0:23 · [how it works](../reference/algorithms.md#dfs) |

**Try it:** [open a maze with five starts](https://eendroroy.github.io/amazeing/app/#code=square;41x61;dfs;seed=42;start=6,6/6,54/18,18/30,12/36,42). On **Build**, click **Watch**.

### Does a maze have to be a rectangle?

| Triangle | Circle |
|:---:|:---:|
| [![A path winds down from the top corner of a triangle](https://img.youtube.com/vi/0c4s49G1RAk/mqdefault.jpg)](https://www.youtube.com/watch?v=0c4s49G1RAk) | [![A round maze is finished at the rim, its middle still empty](https://img.youtube.com/vi/CZanPMEyYZE/mqdefault.jpg)](https://www.youtube.com/shorts/CZanPMEyYZE) |
| DFS starts at the top corner and works its way down. | A* fills the rim first, then closes in on the middle. |
| Hexagon · 0:30 · [how it works](../reference/algorithms.md#dfs) | Hexagon · 0:50 · [how it works](../reference/algorithms.md#a-star) |

**Try it:** [open a round maze](https://eendroroy.github.io/amazeing/app/#code=hexagon;41x41;dfs;seed=42;outline=circle). On **Build**, set **Outline** to **Heart** or **Star**.

## About these videos

All but the race and **A\* with Landmarks** are from 2025, so the app in them looks different. **Try it** links open the
browser app on a maze of the same kind, not the one filmed.
