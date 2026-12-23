# Command-line workflows

[Guide](../guide.md) · [Example maze](../examples/detour.maze) · [Export choices](09-export.md) · [CLI reference](../reference/cli.md)

Run these shell examples from the project root with Cargo available. The `cargo run -q --` prefix selects this checkout. If your installed `amazeing` matches it, substitute `amazeing` for that prefix. For command-specific help, append `--help` after the command name.

## Prepare a workspace

Run this once and keep the same shell open. A fresh temporary directory keeps output separate from your source files.

```sh
out=$(mktemp -d)
maze=docs/examples/detour.maze
echo "$out"
```

## Launch a window

```sh
cargo run -q -- "$maze"
cargo run -q -- build --shape square --rows 21 --cols 31 --generator dfs \
  --seed 42 --start 1,1 --goal 19,29 --watch
cargo run -q -- solve "$maze" --start 2,0 --goal 2,4 \
  --solver bfs,dijkstra,a-star --heuristic auto --watch --stats
```

Each command opens its own session. Close that window before the next command. **Build** with dimensions and both ends generates immediately. Without ends it opens the configured grid for editing. **Solve** accepts up to nine comma-separated solvers. Heuristics correspond by position, with the final value repeated as needed. Unguided solvers ignore their entries.

## Generate without a window

```sh
cargo run -q -- generate --rows 21 --cols 31 --shape square \
  --generator wilson --seed 42 -o "$out/rooms.maze"
cargo run -q -- generate --rows 41 --cols 61 --shape hexagon \
  --outline heart --generator dfs --seed 42 -o "$out/heart.maze"
```

Keep the reported seed to repeat a maze. The application's `--quiet` suppresses notes and generated seeds. Cargo's `-q` suppresses build chatter.

See [generation options](../reference/cli.md#generate) for difficulty, wrapping, stairs, masks and symmetry. Check [grid restrictions](01-build.md#change-how-cells-connect) before combining them. For a generator that needs an explicit goal, use [build](../reference/cli.md#build) with both endpoints.

### Recreate the changing-maze example

```sh
cargo run -q -- generate --shape square --rows 17 --cols 25 \
  --generator origin-shift --seed 42 -o "$out/shift.maze"
cargo run -q -- report "$out/shift.maze" --start 0,0 --goal 16,24 --solver bfs --json
cargo run -q -- solve "$out/shift.maze" --start 0,0 --goal 16,24 --solver bfs
```

The report for [shift.maze](../examples/shift.maze) gives 233 open cells, zero loops and a shortest path of 45 cells. The last command opens the window. Choose **Play** or switch to **Snake**, then press **C** to [keep changing the passages](07-play.md#keep-changing). The generated file contains the initial layout.

## Measure one maze

```sh
for solver in bfs dijkstra a-star
do
  cargo run -q -- report "$maze" --start 2,0 --goal 2,4 \
    --solver "$solver" --json > "$out/$solver.json"
done
cargo run -q -- report "$maze" --start 2,0 --goal 2,4 \
  --solver a-star --heuristic landmarks --json
```

Leave off `--json` for a human-readable report. Each successful JSON report is one object. With `jq` installed, compare the saved results.

```sh
jq -s 'map({solver, path_cells, shortest, route_cost, cheapest_cost, cells_visited})' \
  "$out/bfs.json" "$out/dijkstra.json" "$out/a-star.json"
```

- `path_cells` includes both endpoints. `shortest` is the minimum cell count. On the sample expect 5 cells for BFS and 9 for Dijkstra and A-Star with Auto.
- `route_cost` and `cheapest_cost` appear when cost data is available. The sample returns 13 versus 8 for BFS and 8 versus 8 for Dijkstra and A-Star.
- `cells_visited` and `time_ms` describe the search. Guided searches can include `heuristic` and `preparing_ms`. Compare preparation separately.
- `open_cells`, `dead_ends`, `junctions`, `loops` and `corridor` describe the maze. `solution_share`, `solution_turns`, `branches` and optional `difficulty` provide route context.
- Check command success before parsing redirected output. A failed search can leave an empty file. Confirm zero-based `row,column` addresses and retry with BFS.

## Export files

Generate `rooms.maze` above before running the two room exports.

```sh
cargo run -q -- export "$out/rooms.maze" --thin-walls --wall-width 2 -o "$out/rooms.svg"
cargo run -q -- export "$out/rooms.maze" -o "$out/rooms.txt"
cargo run -q -- export "$maze" --start 2,0 --goal 2,4 -o "$out/route.png"
cargo run -q -- export "$maze" --start 2,0 --goal 2,4 \
  --effects torch,reveal,frontier,beacon --strength 1.2 -o "$out/search.gif"
```

The destination extension selects the format. Keep the output path distinct from the input. The PNG and GIF above use BFS, so both show the short route through water. For a different solver, generation or race use [the window](09-export.md#make-a-gif).

See [export options](../reference/cli.md#export) for wall styles, GIF effects and the flags each format accepts.

## Print a puzzle pack

```sh
cargo run -q -- generate --rows 21 --cols 31 --generator wilson --seed 42 \
  --count 6 --paper a4 --per-page 2x3 --solution -o "$out/pack.pdf"
cargo run -q -- export "$maze" --start 2,0 --goal 2,4 \
  --solution -o "$out/detour.pdf"
```

The first command makes six puzzles from seeds 42–47. Expect two pages, one with two columns and three rows of puzzles, followed by their solutions. The second makes a single puzzle and answer from an existing file.

Use `--paper letter` for Letter. Each `--per-page` dimension accepts 1–6. Counts range from 1–500. More than one maze requires PDF. When exporting an existing maze with `--solution`, supply both ends. Leave out `--walls-only` for PDF.

## Catalogs and previews

```sh
cargo run -q -- list shapes
cargo run -q -- list generators
cargo run -q -- list solvers
cargo run -q -- list themes --json
cargo run -q -- shape-preview hexagon --output "$out/hexagon.svg"
cargo run -q -- maze-preview "$maze" --output "$out/detour.svg"
cargo run -q -- theme-preview --output "$out/themes"
```

Each **list** command accepts `--json` and returns an array. The first three catalogs use `name` for command identifiers. Themes use `id` and include `category` and `tone`.

Supply one shape, maze or theme file for one preview SVG. Leave the input out to render the corresponding collection to a folder. Use explicit output paths to keep generated previews out of the project documentation. For a custom palette, pass `--colors path/to/Colors.toml` to a window or drawing command with your own scheme file.
