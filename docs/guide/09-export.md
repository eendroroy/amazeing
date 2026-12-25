# Export and record

[Guide](../guide.md) · [View settings](06-view.md) · [CLI examples](10-cli.md#export-files)

## Choose an output

- **PNG of the view** captures the visible result. Adjust zoom and position first. Use **File → Export** or **Ctrl/Cmd+I**.
- **SVG drawing** scales cleanly for a slide, diagram or print layout. Finish the maze first. Check thin lines at the size readers will see.
- **GIF** replays generation, a search or a race. The available choices depend on the maze and selection.
- **Video** records a watched run with on-screen motion. Choose this for cell fades, moving effects and a controlled lead-in or ending.
- **Printable sheet…** lays out puzzles and optional solution pages as a PDF, for one maze or a set.
- **Micromouse map** stores room walls as text for compatible simulators. Use **Save as…** with `.txt` or CLI export.

## Make a GIF

1. Set a theme and wall style. Finish the active run and open **File → Export**.
2. Choose **GIF of the generation** while the app still has the recipe. If you intend to edit cells, export this version first.
3. For **GIF of the solve**, select a solver and two connected, open endpoints on the finished maze. Remove comparison lanes if the menu shows a race instead.
4. For **GIF of the race**, add the comparison solvers and confirm the lanes before exporting. Keep the lane count low enough that the resulting cells remain readable.
5. Wait for writing to finish. Check the result for a visible goal, readable walls and a clear final route.

The command-line GIF animates BFS between required endpoints and caps the output at 200 frames. It supports Torch, Ripple as colour, Trail, Reveal, Flow, Frontier, Backtrack and Beacon. **Calm** restricts movement. Standalone GIFs omit Pop and Cell transitions. Record video to preserve those effects.

If an export is too large, reduce grid size or zoom. If the picture is empty, zoom in. GIF dimensions are limited to 65,535 pixels per side.

## Record a watched run

1. Prepare the theme, effects, zoom and speed. Use **Fit** before starting. For a larger picture, enter [Focus](06-view.md#frame-the-maze) first. For a race, check every lane.
2. Enable **File → Export → Record watched runs**. Open **Video settings** from the recorder control or settings panel.
3. Choose **Size**, **Quality** and **Frame** for the intended display. Start at 30 fps. Use 60 fps when the machine can keep up.
4. Pick **Maze** for a close crop or **Canvas** to keep the surrounding area. A race always records the whole canvas. Use **Margin** from 0–20% to leave space around the content.
5. Set **Lead-in pause** to hold the starting position. Give **End pause** enough time for the last wave or fade. A warning appears if the ending would cut effects short.
6. Start **Watch** on Build or Solve, or **Start** on Snake or Mouse. The recorder begins with the run. Pan, zoom and view settings lock during capture.
7. Let the run finish or use **Stop** (**Ctrl+R**) to save early. **Abort** (**Esc**) discards the recording after confirmation. Wait for finalization before starting another.
8. Check the saved MP4 on desktop or the downloaded MP4/WebM in a supported browser. Turn recording off before the next unrecorded Watch.

### Capture a changing Snake run

Open [shift.maze](../examples/shift.maze), select **Snake** and enable **Show next path**. Set a distant food target. Set **Changes a second** to 2 with **Keep changing** on. Press **C** to hold the layout while framing the shot.

Enable recording and press **Start**. After the lead-in, press **C** to resume changes. Use **Stop** on Snake to end feeding and let the snake finish its remaining route. The recorder ends when the run finishes. Wall changes can continue after recording ends. [Reset Snake](07-play.md#snake-on-a-changing-maze) to restore the maze.

### Fix a recording

- **Soft picture** — enlarge the window or reduce output size. Upscaling a small captured area makes the maze blurry.
- **Repeated frames** — lower resolution or switch from 60 to 30 fps, particularly at 4K. Try fewer moving effects.
- **No recording** — verify the recorder was enabled before a watched run. Instant Generate and Solve skip the playback sequence.
- **Browser cannot record** — use the desktop recorder or export a GIF when its effects are sufficient.

## Print and exchange

1. Set the shape, size and method on **Build**. To print a maze you drew or opened, show it instead.
2. Open **File → Export → Printable sheet…**. Leave **Mazes** at 1 for the maze shown, or raise it for a set of new ones.
3. Choose A4 or Letter. **A page** takes columns × rows, the reverse of maze dimensions.
4. Tick **Solution pages** to add the answers after the puzzles, then press **Save PDF**.

Print a single page first to check line weight and room for a pencil. Scan the QR code under a new maze to read its [maze code](../reference/gui.md#maze-code), which makes the same maze again. For scripts use [the PDF commands](10-cli.md#print-a-puzzle-pack).

To exchange a micromouse map, generate a flat square room maze with Wilson or Eller. Save as `.txt` and reopen in **Mouse**. Check the contest indicators separately. A map carries wall geometry only. Use `.maze` to preserve terrain and other maze data.
