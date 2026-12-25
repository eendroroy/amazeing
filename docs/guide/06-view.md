# View, colour and motion

[Guide](../guide.md) · [Comparison](05-comparison.md) · [Theme gallery](../reference/themes.md#built-in-themes) · [Export and recording](09-export.md)

## Frame the maze

Open **View** with **V**. Scroll over the maze to zoom, right-drag to pan and press **0** or **Fit** to recover the full grid. Do this before recording, while framing controls are available.

Press **Shift+B** or the two arrows in the top bar for **Focus**: only the maze and one bar stay. **Esc** brings the rest back.

- **Floors** shows all floors or a selected floor with the one below faintly visible. Use **Page Up** and **Page Down** to trace stairs between layers.
- **Perimeter** controls the outside boundary. **Seam marks** pairs connected exits across wrapped edges by colour.
- **Walls only** uses passage colours for walls against the background. **Thin walls** draws passages as cells separated by lines. Adjust **Thickness** for legibility at the intended output size.
- **App icon** can stay fixed or follow the maze in the Dock, taskbar or browser tab.

## Pick a palette

Choose a **Theme** and open **Colours…** to identify each colour's purpose. Compare a dark theme with **High Contrast** at the final zoom. Check that the route stands apart from visited cells, the two endpoints remain visible, and mud and water are distinguishable.

Use `cargo run -q -- list themes --json` to inspect all 21 built-in themes by identifier, name, category and tone. A desktop launch can also take a [custom colour file](10-cli.md#catalogs-and-previews).

## Read a heatmap

After solving, use **Heatmap → Order** to colour cells by when the solver reached them. Switch to **Distance** to see steps from the start, independent of the chosen search. Distance counts steps, so water does not make a cell farther away in this view. Return to **Off** for the plain route.

Try BFS and DFS with the same endpoints. Order should reflect each search's choices. Distance gives the same reference for both. Remove comparison lanes to inspect a single heatmap.

## Configure effects

Use **View → Effects** before **Watch**. The active tab determines which switches appear. **None** disables effects. **Calm** leaves out Ripple, Pop and Flow. **All** enables the set. Use **Custom** to pick individual effects. A static solver comparison does not animate the search.

- **Torch** keeps the cells around the newest one bright and dims distant cells. Useful for following one active tip.
- **Reveal** dims unreached cells until the run reaches them or ends. Combine with Torch to emphasize the explored region. On Mouse it lights each wall and opening as the mouse first sees it.
- **Trail** leaves a fading accent on newly reached cells. It shows where the search just came from, and gets shorter as the search speeds up.
- **Cell transitions** fades a cell into its new colour. At strength 1 and 100 steps per second the fade lasts 150 ms. A 16-fold speed increase halves the duration, within base limits of 50–400 ms. Strength scales the result. In a watched build the colour enters each cell from the side it is carved from.
- **Ripple** emits a travelling ring of light and gently displaces cells. On Snake the ring starts from the food the snake is going for. A successful watched solve sends a burst back down the route.
- **Pop** grows newly carved or visited cells to full size. Reduce motion if small cells become hard to track.
- **Flow** sends a bright band from start to goal on a solved route, after the burst if Ripple is on. After generation a wave spreads from the start.
- **Frontier** marks cells the search went past that still border unreached passages. A notch in the frame points at each way left open. DFS often leaves more of these openings visible than BFS.
- **Backtrack** mutes cells the run retreats past. Look for branches that fade as the search reverses.
- **Beacon** highlights the start and goal so they remain easy to locate. The goal's halo is brightest further out.

**Strength** changes reach and intensity. Reach scales with the canvas. With many small cells in range, movement can pause to keep the display responsive. Try reducing strength, zooming in or turning off Ripple and Pop.

## Two settings to try

1. **Carving close-up** — select High Contrast, switch to Build, choose Custom and enable Torch and Cell transitions. Watch DFS. Reduce steps per second until turns are easy to follow.
2. **Search demonstration** — on Solve, use High Contrast with Torch, Reveal, Frontier and Beacon. Watch DFS first, then BFS. Turn off Torch if the dimmed background hides too many branches.

For exact on-screen fades and movement, [record a video](09-export.md#record-a-watched-run). A standalone GIF implements a smaller set of effects.
