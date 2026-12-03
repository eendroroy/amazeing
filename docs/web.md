# Browser version

[Back to the README](../README.md) · [App guide](gui.md)

The app also builds for the browser with [Trunk](https://trunkrs.dev):

```sh
rustup target add wasm32-unknown-unknown
```

```sh
trunk serve web/index.html            # try it locally
```

```sh
trunk build --release web/index.html  # write web/dist
```

The GitHub Pages workflow publishes it under `/app/`.

## Differences from the desktop app

- The **Files** tab lists a few built-in sample mazes. Drop your own `.maze` file on the page to open it.
- Saving a maze, SVG, PNG or GIF downloads the file.
- Presets, remembered settings, system file dialogs and mask paths are not available.
- There are no background threads, so a run is computed in full before it is replayed. Large mazes can pause the page
  while this happens, and above 10,000 cells the animation highlights only the newest cell rather than the route to it.
- There is no command line.
