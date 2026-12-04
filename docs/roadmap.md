# Feature plan

[Back to the README](../README.md) · [App guide](gui.md) · [Command line guide](cli.md)

What to build after the move to the egui app. The order and scope are open to change; finished items are marked
**Done**.

## Goal

Make amazeing a good place to **watch, compare and share** how maze algorithms behave. More algorithms matter less than
making the existing ones repeatable and measurable.

## Overview

| Phase | Theme | Features | Size |
|---|---|---|---|
| 1 | Repeatable | Seeds, headless generate and solve | Small to medium |
| 2 | Insight | Statistics, single step, heatmap | Medium |
| 3 | Compare and share | Race mode, GIF and PNG export | Medium to large |
| 4 | Play and shape | Play mode, mazes from image masks | Medium |
| 5 | Further out | Weighted terrain, browser version | Large |

Sizes are rough estimates. Each numbered item below is meant to be one reviewable change.

## Phase 1: Repeatable

### 1.1 Seeds

**Done.**

The same shape, size, settings, sources and seed give the same maze. Everything later benefits: bug reports, tests,
fair races and sharing.

- Pass one seeded generator through `maze/generator.rs` and `maze/cycles.rs`, replacing the `rand::rng()` calls.
- Use an algorithm that is stable across `rand` releases (for example ChaCha), not `StdRng`.
- App: a **Seed** box on Create, filled with the seed used, plus a button for a new one. Presets keep it.
- Done when a test generates twice per generator and gets identical mazes, in both instant and animated runs. Check
  that no generator depends on `HashMap` or `HashSet` iteration order.

### 1.2 Headless generate and solve

**Done.**

- `amazeing generate --shape --rows --cols --generator --seed --source --output`
- `amazeing solve --maze --solver --start --end`, printing path length and cells visited; optional SVG output.
- Reuse `engine::generate_maze` and the solve dispatch. `export --start --end` gains `--solver`.
- This brings back part of the removed command line, without any window or animation.
- Done when a script can generate, solve and export with no display, and the completions and
  [command line guide](cli.md) are updated.

## Phase 2: Insight

### 2.1 Statistics

**Done.**

- For a solve: cells visited, path length, path length compared with the shortest, time taken.
- For a maze: open cells, dead ends, junctions.
- Count from the solver traces in the engine, so the app and `solve` report the same numbers.
- App: a small panel under the Solve controls.

### 2.2 Single step

**Done** (stepping backwards is not).

- A **Step** button and a key while paused, advancing one trace event.
- Stepping backwards is a separate, later item: it needs the history of cell changes to be kept.

### 2.3 Heatmap

**Done.**

- Colour cells by visit order after a solve, or by distance from the source.
- Add two colours to the theme as optional values, so existing scheme files still load.
- Include the heatmap in SVG export.

## Phase 3: Compare and share

### 3.1 Race mode

**Done.**

- Two to four solvers on the same maze and ends, side by side, advanced the same number of steps per frame.
- Final table with the statistics from 2.1.
- Main work: the canvas and `engine::Solving` must support several independent instances in one window.
- Measure frame time on a 300×500 maze with four views before adding effects to this mode.

### 3.2 Export a solve

**Done.** The rasterizer is a small one of our own rather than `tiny-skia`.

- GIF of an animated generation or solve, with a size and frame limit.
- PNG without opening a window: `export --output maze.png`. This needs a rasterizer; `tiny-skia` is a candidate.
- Done when output for a fixed seed can be reproduced.

## Phase 4: Play and shape

### 4.1 Play mode

**Done** (pointer and arrow keys).

Move through the maze with the pointer or keys, then compare your route and step count with a solver's. Neighbour rules
differ per shape, so pointer movement should come first.

### 4.2 Mazes from image masks

**Done.** PNG only; the largest connected part is kept.

Load a black and white image; cells outside the dark area become outside the maze (`-1`). The format already supports
this. Generators need a source in every disconnected region, so the app must warn about or fill unreachable parts.

## Phase 5: Further out

### 5.1 Weighted terrain

**Done**; see the [design](terrain.md).

Cells such as mud or water that cost more to cross, showing where Dijkstra and A* differ from breadth-first search.
This changes the maze file format, the solvers, the editor and every colour scheme. Write a short design first, and
keep today's files loading unchanged.

### 5.2 Browser version

**Builds, not yet tried in a browser**; see [browser version](web.md). Instead of the interface described below, runs
are computed in full and then replayed.

Run the app on GitHub Pages. Needed first:

- Replace `thread::spawn` in `engine/worker.rs` and `engine/dispatch.rs`, probably with a step-by-step algorithm
  interface that also replaces the paired plain and `_stream` functions. That would make 2.2 and 3.1 simpler too, so
  reconsider doing it before phase 2.
- Replace `std::time::Instant` and file system access with browser equivalents.
- Build and publish from the Pages workflow.

## Smaller items

**All done.**

- Remember the window size, last folder and theme between runs.
- Open and save through native file dialogs.
- Image masks, seeds and presets shareable as one small file.
- Release housekeeping: raise the version (still 0.9.1 although commands were removed) and write release notes that
  list the removed commands.

## Next: algorithms

The existing algorithms can now be compared, so new ones have their own [plan](algorithm-plan.md). What is built is described in
[algorithms](algorithms.md).

## Not planned

- A different rendering library or custom GPU drawing, unless measurements show the current one is too slow.
- 3D mazes.

## Left to do

- Try the browser version in real browsers.
- Step backwards through a run (2.2).
- A step-by-step algorithm interface in place of the paired plain and `_stream` functions (5.2).
