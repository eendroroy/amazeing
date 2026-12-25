# Browser version

[Documentation](../README.md) · [App guide](../reference/gui.md)

The app also builds for the browser with [Trunk](https://trunkrs.dev):

```sh
rustup target add wasm32-unknown-unknown
```

```sh
cargo trunk serve              # try it locally
```

```sh
cargo web                      # write web/dist, as published
```

`cargo web` is `trunk build --release --cargo-profile web-release`. It and `cargo trunk` install Trunk the first
time, if it is missing.

The GitHub Pages workflow publishes it under `/app/`.

## Size and speed

The published build uses the `web-release` profile in `Cargo.toml` (`opt-level = "s"`, `lto`, one codegen unit),
and Trunk runs `wasm-opt -Oz` on any `--release` build (`data-wasm-opt` in `web/index.html`; Trunk downloads
`wasm-opt` the first time). Measured on 21 December 2026, on an Apple-silicon Mac in the desktop app's browser pane,
with a 500×500 square maze, its largest. Frame time is the median time of one frame while zooming with the mouse
wheel, over three runs of 4 seconds each.

| Build | `.wasm` | gzip | Brotli | First frame | Frame time (median, 90th percentile) |
|---|---|---|---|---|---|
| `release`, as before | 13.7 MB | 4.6 MB | 3.0 MB | 2.0 s | 5.6 ms, 12.3 ms |
| `web-release` (`"s"`) | 8.5 MB | 3.3 MB | 2.4 MB | 2.1 s | 5.5 ms, 12.3 ms |
| `"z"` instead | 7.5 MB | 2.9 MB | 2.2 MB | 1.5 s | 7.1 ms, 18.6 ms |

`"z"` downloads a little less but slows frames by a third, so the profile keeps `"s"`. First frame is measured from a
local server, so download time is left out. About 2.2 MB of the file is data, mostly the fonts.

Printable sheets, with the QR code library, added 52 kB to the `.wasm`, 20 kB with Brotli (24 December 2026).

## Differences from the desktop app

- **File ▸ Library…** lists the [built-in sample mazes](../examples/mazes.md), one or more of each size and most
  cell shapes. Open your own `.maze` file or [micromouse map](../reference/cli.md#micromouse-maps) with **File ▸ Open…**, or
  drop it on the page. On a phone the browser offers every file, since phones do not know these kinds.
- **Mouse** has no **Open map…** and no list of **Maps**: use **File ▸ Open…**, drop a map on the page, or make a contest
  maze with **New**.
- Saving a maze, SVG, PNG, GIF or printable sheet downloads the file. A recorded video downloads too, as MP4 where the browser can
  make one and WebM otherwise; `Ctrl`/`Cmd`+`R` reloads the page there, so `R` stops a recording instead.
- Presets and mask paths are not available.
- [Focus](../reference/gui.md#focus) asks for the full screen. The browser keeps `Esc` for leaving it and does not tell the
  page of the key, so the end of the full screen ends Focus. Where the browser has none to give, Focus works without.
- The browser's Back closes settings that lie over the maze. While they are open the page has one more entry in the
  browser's history.
- The theme you pick is kept in the browser's local storage; one that came with a [link](#links-to-a-maze) is not.
- There are no background threads. Animated runs are worked out as they are shown, as on the desktop, but showing a
  solve at once and searching for all paths can pause the page on a large maze. A printable sheet is written a maze or a
  page at a time between frames, so only a single large maze can pause it.
- There is no command line.

## Install it

A phone or desktop can keep the app beside its others and run it without the browser's bars: in Safari on an iPhone
**Share ▸ Add to Home Screen**, in Chrome **Install app** or **Add to Home screen**. It is the same page: it still needs
the network to start, and keeps no copy of itself.

## The page

`web/index.html` holds what shows before the app does, and what the app asks the browser for:

- **Loading**: the icon and a line that fills as the app downloads (`loading.js`, which Trunk calls). The app takes them
  away at its first frame. If the download fails, or the browser has neither WebGL 2 nor WebGPU, a sentence there says so.
- **Colours**: the page and `theme-color`, the colour of the browser's bars, follow the theme's background.
- **Notches and home bars**: the page reaches under them. `#safe-area` has their sizes as its padding, which the app reads
  each frame, since eframe 0.38 does not pass them on.
- **Installing**: `manifest.webmanifest` and three icons. Draw the icons again with
  `UPDATE_ICONS=1 cargo test --lib web_icons_are_up_to_date`.

## Links to a maze

**Maze code ▸ Copy link** copies the page's address with the maze code after `#code=`, such as
`https://eendroroy.github.io/amazeing/app/#code=hexagon;41x61;dfs;seed=42&solve=bfs&theme=fjord`. Opening
the link starts the app on that maze, with the solver picked and the theme shown. A code that does not read opens in
the **Maze code** box with the reason. Changing only the part after `#` in an open page does not reload it; reload the
page to open the new maze.

After the code, a link carries two optional parts:

| Part | Meaning |
|---|---|
| `&solve=` | The solver chosen on **Solve**, such as `&solve=bfs`; picked, not run |
| `&theme=` | The built-in theme shown, such as `&theme=fjord`; your own theme is back next time, unless you pick one |

A name the app does not know is ignored, and links without these parts work as before. A theme from a file, the
heuristic, compared solvers and effects are not carried.
