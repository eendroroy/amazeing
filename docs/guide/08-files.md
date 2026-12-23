# Save, reproduce and share

[Guide](../guide.md) · [Editing](03-editor.md) · [Exports](09-export.md) · [File format](../reference/cli.md#maze-files)

## Choose what to keep

- **Exact cells after edits** — save a `.maze` file.
- **Repeatable generation** — copy the maze code while the generated recipe is available.
- **A browser challenge** — copy a link with the code, chosen solver and theme.
- **Reusable controls** — save a preset for Build, Solve and View.
- **A micromouse wall layout** — use a compatible `.txt` map. Keep the `.maze` original as well.
- **What the audience sees** — export a picture, animation or printed sheet.

## Open and save

On desktop, **File → Open…** loads a file. You can also drop a maze on the window. **File → Library…** lists maze files and offers **Samples**. Enter a folder and press **Enter** to refresh the list.

1. Complete the build or stop the run. **File → Save as…** creates a separate copy. Use `.maze` for normal work.
2. Use **Ctrl/Cmd+S** to save again. Check the title for the unsaved marker. If prompted to discard work, cancel and save before replacing it.
3. Reopen the copy and check the grid, terrain and special connections. Keep a note of the endpoint coordinates and solver for a reproducible comparison.

In the browser, file writes become downloads. Keep downloaded files somewhere you can reopen them. The browser does not offer the desktop **File → Open…** command. Use a shared link, a maze code or bundled samples when available.

### Inspect a maze file

[detour.maze](../examples/detour.maze) is a small editable example. The first line names the shape and can carry `name=value` settings. Following rows contain space-separated cell values. Preserve the header, including connection data for stairs or crossings.

- `-1` lies outside the grid's usable area.
- `0` is blocked. `1` is a plain open cell.
- `2` is mud and `3` is water. These file values encode terrain types. Their travel costs are 5 and 10.

For a square grid, keep row widths consistent. If loading fails, use the reported line and check the shape name, header settings, row width and cell values. Use a copy for manual edits.

## What survives a changing run

**Keep changing** in Play and Snake works on a temporary copy. Saving preserves the original grid. A generated maze keeps its original code and unsaved status. A seed or shared link reproduces the starting layout only.

For example, reopen [shift.maze](../examples/shift.maze) after a changing session and solve from `0,0` to `16,24` with BFS. The original path still has 45 cells. To keep a particular sequence of changes, [record Snake](09-export.md#record-a-watched-run).

## Maze codes and links

Open **Edit → Maze code…**. A generated maze can be described by shape, rows × columns, method and settings separated by semicolons. For example, paste the following line into the code field.

```text
hexagon;49x50;dfs;seed=1392627385;start=24,25;goal=3,7;braid=10
```

- Choose **Update** to generate the maze from the text. Save the current maze first if needed.
- **Copy** keeps the code for another session. Keep the full line, including any optional settings.
- Select a solver and theme, then use **Copy link** for a browser URL. The link describes the displayed maze. Apply changes before copying.
- If a code is unavailable after loading or painting, share the `.maze` file. A link longer than 2,000 characters also needs a file-based alternative.
- If the code is rejected, check the first three fields, use `x` between dimensions and keep one `key=value` setting per field. Remove incompatible wrapping, floors or outlines.

## Presets

Use **File → Presets…** to name and save the current Build, Solve and View settings. Use letters, digits, spaces, hyphens and underscores. Reusing a name replaces the earlier preset.

Try saving `Lecture DFS` with a fixed seed and low speed, then `Race High Contrast` with comparison settings. Use **Export…** and **Import…** where available to move preset TOML files. A stored picture mask can travel with a preset. Use **Remove** in the outline controls to stop using it.

Keep a maze file alongside the preset for hand-painted layouts. A preset restores controls. It cannot reconstruct arbitrary brush strokes.
