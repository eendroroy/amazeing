# Effects redesign plan

A plan to rework **View ▸ Effects**: make the effects correct on every shape, keep them the same size relative to the
canvas whatever the maze's cell count, cut the six toggles down to three clear controls, add effects that follow the
run, tie them to what the run is doing, and keep them fast on large mazes.

## Summary

| Phase | What | Outcome |
|---|---|---|
| 1 | Sizes from the canvas | Effects measured in screen points and sized from the canvas's shorter side, the same on every shape and at any cell count; only cells in reach are redrawn |
| 2 | Three controls | Light (torch, glow), Lens (magnify), Ripple (colour, shape) and a Strength slider replace six toggles; `gravity-well` is removed, old names stay as aliases |
| 3 | New effects | Trail, Pop, Reveal, Flow, Frontier and Backtrack, in an **Along the run** group |
| 4 | Respond to the run | Ripples on each step, a burst when the goal is found, a sweep when a maze is finished; pausing freezes effects |
| 5 | Polish | Fades in and out, light on thin walls, a light per lane when comparing, a **Calm** option |
| 6 | GIF export | Light, Ripple, Trail, Reveal and Flow in exported GIFs, timed by steps |

Suggested defaults: Light ▸ glow and Trail on. Nothing here is implemented yet.

## Where things stand

The effects live in `src/gui/lighting.rs` (options, `deform`, `light_cell`) and `src/gui/effects.rs` (the falloff and
wave formulas). The canvas applies them in `build_mesh` and `build_walls` around one focus cell, the newest cell of a
running generation or solve.

Problems:

- **Distance is counted in rows and columns.** Effects stretch on triangle, octagon-square and herringbone grids,
  and are meaningless on circular, voronoi and penrose grids.
- **Sizes depend on the cell count.** A radius of 15 cells covers most of a 20×20 maze and a speck of a 300×300 one.
- **Every frame redraws every cell**, although an effect reaches only part of the maze, so large mazes slow down.
- **Six toggles that overlap.** `fish-eye` and `gravity-well` cancel each other out; `shockwave-pulse` and
  `chromatic-wave` share the same wave settings and differ only in moving shapes or colours.
- **Torch multiplies colours by 0.62**, which crushes the dark themes to near-black.
- **Effects ignore the theme accent and the run.** Ripples run on the wall clock, keep going while paused, and do
  not react to steps, a found route or a finished maze.
- **Not in exports.** GIFs never show effects.

## Phase 1: sizes come from the canvas

- Measure every distance in screen points, from the focus cell's centre on screen.
- Base every radius on the canvas's shorter side `S`, the maze area the central panel gives the canvas:

  | Effect | Radius |
  |---|---|
  | Torch | about 0.30·S |
  | Glow | about 0.08·S |
  | Lens | about 0.12·S |
  | Ripple | about 0.25·S, wavelength about 0.06·S |

- Zooming or panning does not change the effect's size on screen; more or fewer cells fall inside it.
- Ripples travel at about 0.4·S per second, so they cross any window in the same time.
- One **Strength** setting scales every radius and amount together.

### Limits that still depend on cell size

- **Ripple push** is in screen points (about 0.01·S) but capped at 0.35 of a cell's size on screen. On a huge maze
  the ripple then reads as a wave of brightness instead of cells crashing into each other.
- **Lens** scales cells by a factor (about ±12%), so the gaps between cells survive at any cell count.
- **Glow** is never smaller than about 1.5 cells, so a coarse maze still shows it.

### Speed

- Redraw only the cells inside the largest active radius, found with the canvas's spatial index
  (`src/gui/hit_grid.rs`); keep the cached drawing for the rest.
- With more than about 20 000 cells in reach, keep the colour effects and skip the shape-changing ones (lens and
  ripple shape), and say so in the menu's hover text.

## Phase 2: three controls instead of six

**View ▸ Effects** and the CLI's `--effects` offer:

| Control | Choices | Replaces |
|---|---|---|
| **Light** | off, torch, glow | `torch`, `glow` |
| **Lens** | off, magnify | `fish-eye` |
| **Ripple** | off, colour, shape | `chromatic-wave`, `shockwave-pulse` |

plus the **Strength** slider.

What changes among the existing effects:

| Effect | Fate | Why |
|---|---|---|
| `torch` | Kept as Light ▸ torch, fading toward the background | Multiplying darkened dark themes too far |
| `glow` | Kept as Light ▸ glow, in the accent | The visiting colour clashed with some themes |
| `fish-eye` | Kept as Lens ▸ magnify | Shows the newest cells larger, which helps |
| `gravity-well` | **Removed**; the name falls back to no lens | Shrinks the very cells being watched and cancels magnify |
| `chromatic-wave` | Kept as Ripple ▸ colour, the default ripple | Reads clearly at every cell count |
| `shockwave-pulse` | Kept as Ripple ▸ shape | Push capped per cell so cells never overlap |

- Torch fades cells toward the theme background instead of multiplying them, so dark themes keep their contrast.
- Glow tints toward the theme accent, the colour halfway between start and goal.
- The old effect names stay as aliases, so saved presets and scripts keep working.

## Phase 3: new effects

Effects that follow the run rather than one cell. They sit in a second group of the Effects menu, **Along the run**,
each a checkbox; the three controls above form the first group, **Around the newest cell**.

| Effect | What it shows | How |
|---|---|---|
| **Trail** | The newest cells keep a fading glow in the accent, like a comet's tail | Each cell remembers the step it changed; glow fades over the last ~0.6 s of steps |
| **Pop** | A newly carved or visited cell grows from 60% to full size | Scale eases out over ~150 ms of run time, from the cell's centre |
| **Reveal** | Cells the run has not reached yet sit dimmed toward the background, as under fog | Generation: cells not yet carved; solve: cells not yet visited. Lifts when the run ends |
| **Flow** | A bright band travels along the found route from start to goal, again and again | Band about 0.1·S long, moving at about 0.5·S per second, drawn over the route cells |
| **Frontier** | Every cell a generator or solver may grow from next glows softly, not only the newest one | Reads the frontier the run already holds (Prim, growing-tree, BFS and A* keep many); one soft halo per cell |
| **Backtrack** | Cells a search leaves behind cool to a muted shade, so its dead ends stand out from the live branch | A cell turns muted when the run steps back past it; DFS-like generators and solvers show it best |

- Trail and Pop use the steps the run already records, so they cost nothing when off.
- Reveal needs no extra state: it reads the marks the canvas already keeps.
- Frontier and Backtrack need the engine to report its frontier and its step-backs; for runs that keep neither,
  the option shows as unavailable with a hover note.
- Flow keeps running after a solve while the route is shown, until the maze or route changes.
- All of them take their sizes and speeds from the canvas, as in phase 1, and their colours from the theme.

Ideas considered and left out: sparkle (noisy at large cell counts), screen shake (tiring), 3D tilt (hides cells and
breaks clicking), colour cycling (fights the theme), blur or bloom shaders (egui meshes have no post-processing, and
faking it doubles the vertex count).

### Suggested defaults

- New users: Light ▸ glow and Trail on, everything else off.
- **Calm** (phase 5) keeps Light, Trail, Reveal and Backtrack, which do not move cells.

## Phase 4: respond to the run

- Each newly carved or visited cell starts a small ripple, with a short trail of glow fading behind the newest cells.
- When a solve reaches the goal, a burst runs from the goal along the route. When a generation finishes, one sweep
  crosses the maze.
- Effect time follows the run: pausing freezes the effects, and stepping moves them one step.

## Phase 5: polish

- Effects fade in and out over about 200 ms as a run starts and ends.
- Thin walls take the light as well as the cells.
- When comparing solvers, each lane gets its own light instead of none.
- A **Calm** option keeps the light and turns off all movement.

## Phase 6: GIF export

- `export` to `.gif` can include Light, Ripple, Trail, Reveal and Flow, with sizes from the picture's shorter side.
- Ripple timing follows steps, not the clock, so the same maze always gives the same GIF.

## Tests

- An effect covers the same share of the canvas at 10×10 and 200×200, and on every shape.
- Zooming in or out leaves the effect's size on screen unchanged.
- Ripple push never exceeds 0.35 of a cell; lens scale stays within its bounds.
- Cells outside every radius are never redrawn while an effect runs.
- Old effect names still parse and load from presets; `gravity-well` loads as no lens.
- Trail fades to nothing within its time, Pop ends at full size, Reveal leaves no dimmed cell after a run, and Flow
  stays on the route.
- Frontier lights exactly the cells the engine reports, and Backtrack mutes only cells the run has stepped back past.
- Effects are frozen while paused, and the same steps give the same GIF frames.

## Docs to update

- `docs/gui.md`: the Effects entry under View.
- `docs/cli.md`: `--effects` choices and aliases.
- `CHANGELOG.md`: the new controls, the renamed effects and their aliases.
