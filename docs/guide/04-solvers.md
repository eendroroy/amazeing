# Choose a solver

[Guide](../guide.md) · [Compare solvers](05-comparison.md) · [Run a report](10-cli.md)

Select the objective first. Use **BFS** for fewest moves, **Dijkstra** for lowest terrain cost and **A-Star** with **Auto** to guide a cost-aware search. On plain ground each move costs one, so both objectives agree.

## Pick a search by the question

Use the [solver catalog](../reference/algorithms.md#solvers) to check each method's guarantees. Keep the same grid and endpoints for each experiment.

- **Which route has the fewest moves?** Run `bfs` and `bidirectional-bfs`. Compare path length and visited cells. Try `flood-all-shortest` to reveal all ties.
- **Is a detour cheaper?** Open [the water puzzle](../examples/README.md#cross-the-water-or-go-around) and compare `bfs`, `dijkstra` and `a-star` with Auto. Look at **Cost** alongside **Path**.
- **What does stronger guidance cost?** Compare `a-star` with `weighted-a-star`. Raise **Weight** and track visited cells and route cost. With a safe heuristic, the weighted result costs at most the weight times the cheapest cost. A zero estimate makes the weight ineffective.
- **Which branches get ruled out?** Compare `dead-end-filling` with `dfs` on a maze with many dead ends. Watch the difference between eliminating branches and walking back out of them.
- **Can a walker get stuck?** Add loops on Build. Compare `wall-follower` with `left-wall-follower`. If either misses the goal, retry with BFS before changing the drawing.
- **Which search finds a route with limited exploration?** Race `greedy-best-first` and `beam-search` against BFS on a maze with a large barrier. Compare extra steps and visited cells. Beam search can discard the only viable branch.

## Choose a heuristic

A safe heuristic never overestimates the remaining cost. Pick a solver that exposes **Heuristic** to change it.

- **Auto** chooses a safe estimate for the grid. Start here when changing shapes.
- **Dijkstra** uses zero remaining cost. With A-Star this isolates the effect of search guidance.
- **Manhattan** sums row and column differences. Try an ordinary four-way square maze.
- **Hex** accounts for offset hexagon rows. Try an ordinary hexagon maze.
- **Euclidean**, **Chebyshev** and **Octile** use straight-line, maximum-axis and diagonal-aware grid distances respectively. Watch for overestimate warnings on unfamiliar tilings.
- **Geometric** uses distances between cell centres. Check any warning when extra links shorten the trip.
- **Landmarks** measures travel costs from selected reference cells, including walls and terrain. Turn on **Show landmarks getting ready** to watch preparation. Include preparation time in one-off comparisons.

A seam, tunnel or staircase can turn two distant coordinates into close neighbours. When a warning appears, switch to Auto or verify the result against Dijkstra.

## Show alternatives

**Show every path** explores alternatives after a single solve. Set a small **Path limit** first on a maze with loops. A stopped-early message means the displayed count is a lower bound. Use `flood-all-shortest` when only ties for minimum length matter. To create more choices in the maze itself, return to [Build](01-build.md#tune-the-route).
