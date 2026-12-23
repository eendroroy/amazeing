# Watch and compare

[Guide](../guide.md) · [Solver reference](04-solvers.md) · [Heatmaps and effects](06-view.md)

## Control a watched run

**Generate** and **Solve** show the result directly. **Watch** runs the steps on screen. Lower **Steps per second** before starting if you want to follow individual decisions.

- **Space** starts watching on Build or Solve. During a run it pauses or resumes.
- For a paused single run, **.** advances one step and **,** steps back. A step can update multiple cells. Some effects keep moving or finish while paused.
- **R** resets the run and clears its traces. During a race it stops the race and returns to comparison.
- The playback clock excludes pauses. It measures viewing time. **Time (ms)** in statistics measures solver work.

## Experiment: the cost of water

1. Open [detour.maze](../examples/detour.maze), choose **Solve**, then place the start at `2,0` and goal at `2,4`.
2. Select **BFS**. Choose **+ Compare another** twice to add **Dijkstra** and **A-Star**. Give A-Star the **Auto** heuristic.
3. Check the comparison for the completed results. Click **Watch** to race the same three configurations. Races support two to nine lanes.
4. After the race, use **Overlay** to compare visited cells between the first solver and another. Read the legend for cells unique to each and cells reached by both. Choose **Off** to clear it.
5. Open **More statistics**. Compare the following values with your results.

| Solver | Path cells | Moves | Cost | Cheapest cost |
| --- | ---: | ---: | ---: | ---: |
| BFS | 5 | 4 | 13 | 8 |
| Dijkstra | 9 | 8 | 8 | 8 |
| A-Star with Auto | 9 | 8 | 8 | 8 |

BFS saves four moves. Dijkstra and A-Star save five cost units. [Change the water to mud](03-editor.md#build-a-terrain-experiment) to create a tie on cost.

## Read the results

- **Place** ranks the step on which each lane finishes. Lanes finishing on the same step share a place. A lane can finish first with an expensive route.
- **Path** counts cells including both ends. Subtract one for moves. **Shortest** is the minimum cell count for the selected endpoints.
- **Visited** measures cells reached during search. **Share of maze visited** relates that count to open cells. **Path per visited cell** compares the chosen route with the search footprint.
- **Cost** measures the ground entered along a route. **Cheapest cost** is the minimum available. Compare cost separately from length when terrain varies.
- **Turns** and **Branches passed** describe the walk. A long straight corridor can contribute many cells with few decisions.
- **Time (ms)** varies with machine load. **Making the heuristic (ms)** shows preparation where applicable. Repeat measurements on the same build before attributing a small difference to the algorithm.

## Read the maze

Under **About this maze**, compare open cells, dead ends, junctions, loops and corridor length. A dead end has one open neighbour. Loops count independent extra links. Route share describes how much of the open maze a route covers.

Try the same endpoints with a guided search using **Dijkstra**, **Auto** and **Landmarks** as heuristics. Record cost, visited cells, preparation time and search time. Repeat on a second grid with loops. Use a single solve for heatmaps or all-path exploration, since race lanes disable both.
