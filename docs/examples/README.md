# Worked examples

[Documentation](../README.md) · [Feature guide](../guide.md) · [Built-in samples](mazes.md) · [Videos](demos.md)

Open either file in the desktop app or run the commands below from the repository root.
Coordinates count from zero in row, column order.

## Cross the water or go around?

Open [detour.maze](detour.maze). Set the start at `2,0` and goal at `2,4`.
Predict the route before comparing BFS and Dijkstra.

```sh
cargo run -q -- solve docs/examples/detour.maze --start 2,0 --goal 2,4 --solver bfs,dijkstra --watch --stats
```

BFS crosses the water in four moves costing 13. Dijkstra takes eight dry steps costing 8.
[Replace the water with mud](../guide/03-editor.md#build-a-terrain-experiment) to see when both routes cost the same.

## Can the goal get closer while you stand still?

Open [shift.maze](shift.maze). The initial route from `0,0` to `16,24` takes 44 moves.

```sh
cargo run -q -- solve docs/examples/shift.maze --start 0,0 --goal 16,24 --solver bfs
```

Choose **Play**, press **C** and watch **Steps left**. A passage swap can change the route while you wait.
Try [Snake on the same layout](../guide/07-play.md#snake-on-a-changing-maze) to see how it replans around a closed passage.
