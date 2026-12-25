# Amazeing feature guide

[Documentation](README.md) · [Worked examples](examples/README.md) · [App controls](reference/gui.md) · [CLI reference](reference/cli.md)

Build a maze, compare routes and try walking it as the passages change. Menu names follow the English interface.

## Start here

1. Run `cargo run -q` from the project root or open the [browser app](https://eendroroy.github.io/amazeing/app/). A deployed build may have different controls.
2. In **Build**, pick **Square**, set **Size** to 21 rows × 31 columns and choose **DFS**. Leave the ends unset. Click **Generate**.
3. In **Solve**, choose **BFS** and click **Watch**. Press **Space** to pause, **.** to advance one step, then **Space** to resume.
4. After the run, open **More statistics**. Compare **Path** with **Visited** to see how much of the search fell outside the final route.
5. Save the maze with **File → Save as…**. To reproduce the build, copy **Edit → Maze code…** before drawing on the maze.

## Choose a task

- [Build and shape a maze](guide/01-build.md) — grid types, seeds, wrapping, stairs, tunnels, outlines, symmetry and difficulty.
- [Pick a generator](guide/02-generators.md) — compare corridors, branching and room layouts. See [all generators](reference/algorithms.md#generators).
- [Edit cells and terrain](guide/03-editor.md) — drawing tools, coordinates and a worked example with water.
- [Choose a solver](guide/04-solvers.md) — test route length, cost and search strategies. See [all solvers](reference/algorithms.md#solvers).
- [Watch and compare](guide/05-comparison.md) — playback, races, overlays, statistics and a repeatable experiment.
- [Adjust the view](guide/06-view.md) — navigation, themes, wall styles, heatmaps and ten effects.
- [Play, Snake and Mouse](guide/07-play.md) — walk or feed a snake in a changing maze, or run a micromouse contest.
- [Save and share](guide/08-files.md) — files, codes, links, presets, samples and browser differences.
- [Export and record](guide/09-export.md) — still images, GIFs, video, maps and printable worksheets.
- [Use the command line](guide/10-cli.md) — copyable commands, JSON reports, previews and batch output.

## Practice with a known result

[Compare route length and terrain cost](examples/README.md#cross-the-water-or-go-around) or
[walk a changing maze](examples/README.md#can-the-goal-get-closer-while-you-stand-still).
Both exercises include a ready-to-open maze and a command to launch it.

## Find a blocked control

- **No tools or settings visible** — expand **Settings** on a phone, or open the arrow beside the tool shown. **More** (three dots), or **Menu** on a phone or tablet held upright, holds what the top bar has no room for, the shortcuts, and **Language** to switch between English, Bangla, Chittagonian and Sylheti.
- **Generate unavailable** — check the reason beside the method, finish the run or reset it. Try a single flat square grid with defaults to isolate incompatible options.
- **Solve or Play unavailable** — select two distinct open cells on a completed maze. Check connectivity with BFS.
- **Keep changing unavailable** — use a connected, loop-free square room maze. [Check the layout](guide/07-play.md#check-the-layout) or open [shift.maze](examples/shift.maze).
- **View locked** — finish the recording. Press **0** to fit the maze again.
- **Save unavailable** — finish the draft or watched run. Save before replacing a maze with unsaved edits.
- **Generation GIF unavailable** — use the original build or recreate it from its code. Opening a saved grid alone loses the generation history.
