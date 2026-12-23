# Choose a generator

[Guide](../guide.md) · [Build settings](01-build.md) · [Solver reference](04-solvers.md)

**Build → Method** determines which passages exist. **Solve → Solver** searches those passages. A name such as `bfs` has a different role in each menu.

## Compare the same grid

Use a 31 × 41 square grid, seed 42, **Keep** on, one start and no optional loops or terrain. Watch `dfs`, `prim` and `kruskal` in turn. Compare corridor length, dead ends and junctions. Reuse the settings on several seeds before drawing a general conclusion.

## Pick a pattern

Use the [generator catalog](../reference/algorithms.md#generators) for each method's rules and supported grids. Try these comparisons with the same size and seed.

- **Deep paths or short branches** — switch from `dfs` to `prim`. Try `growing-tree` for a mix. Compare the longest corridors and the number of dead ends.
- **Separate regions joining** — watch `kruskal` and `growing-forest`. Slow the run until you can see two regions become connected.
- **A pull toward the goal** — mark two distant ends on the draft. Compare `beam-search` and `a-star`. Reverse **Weighting** on A-Star, then increase **Jumble** to see how the bias changes. Use the CLI `build` command for a generator that needs a goal.
- **Open spaces** — compare the irregular caves of `drunkards-walk` with the linked chambers of `bsp`. Turn on **Walls only** to inspect their outlines.

## Square rooms

Try a flat 31 × 41 square grid with a single start. Room layouts reserve cells for walls between rooms. Keep loops and braiding off for [changing mazes](07-play.md#keep-changing).

- Compare `sidewinder` and `binary-tree`. Look for long runs and directional bias along the edges.
- Compare `aldous-broder`, `wilson` and `houston` for unbiased trees. Watch how long each takes to reach the last few rooms.
- Choose `eller` to watch rows form in sequence and [export a room map](09-export.md#print-and-exchange).
- Compare `unicursal` with a branching maze. Predict whether a longer route will also require more decisions.

### Watch Origin shift

Compare `binary-tree` and `origin-shift` on the same square grid and seed. During the second build, look for the moment carving gives way to swaps. The generator makes ten shift attempts per room. Some moves follow an existing passage and leave the walls unchanged.

Generation stops after this mixing phase. To keep passages moving during a walk or while feeding the snake, enable [Keep changing](07-play.md#keep-changing) separately. Any compatible room tree can use this control, including a maze loaded from disk.

## Cellular patterns and labyrinths

- `cellular` — a square-grid automaton that creates loops. Test multiple routes on the result.
- `mazectric` — a related square-grid automaton with longer corridors.
- `classical` — follows a Cretan labyrinth toward the centre.
- `chartres` — winds through four quarters in the Chartres pattern.
- `roman` — makes a mosaic-like labyrinth one quarter at a time.

If a method refuses the current grid, read its reason before changing size or shape. Clear wrapping, outlines and extra starts first. For room methods, return to square. For guided methods, check the goal. Run `cargo run -q -- list generators` for the local catalog.
