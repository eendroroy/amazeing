# Browser version

[Back to the README](../README.md) · [App guide](gui.md)

The app also builds for the browser with [Trunk](https://trunkrs.dev):

```sh
rustup target add wasm32-unknown-unknown
```

```sh
trunk serve                    # try it locally
```

```sh
trunk build --release          # write web/dist
```

The GitHub Pages workflow publishes it under `/app/`.

## Differences from the desktop app

- **File ▸ Library…** lists the [built-in sample mazes](mazes.md), one or more of each size and most
  cell shapes. Drop your own `.maze` file on the page to open it.
- Saving a maze, SVG, PNG or GIF downloads the file. A recorded video downloads too, as MP4 where the browser can
  make one and WebM otherwise; `Ctrl`/`Cmd`+`R` reloads the page there, so `R` stops a recording instead.
- Presets, system file dialogs and mask paths are not available.
- The theme in use is kept in the browser's local storage.
- There are no background threads. Animated runs are worked out as they are shown, as on the desktop, but showing a
  solve at once and searching for all paths can pause the page on a large maze.
- There is no command line.

## Links to a maze

**Maze code ▸ Copy link** copies the page's address with the maze code after `#code=`, such as
`https://eendroroy.github.io/amazeing/app/#code=hexagon;41x61;dfs;seed=42`. Opening the link starts the app on that
maze. A code that does not read opens in the **Maze code** box with the reason. Changing only the part after `#` in an
open page does not reload it; reload the page to open the new maze. A link carries the maze only, not the theme,
the solver or effects.
