# Changelog

## 0.10.0

### Removed

- The `create`, `view` and `solve` window commands of 0.9, with their options, prompts and configuration files. The
  app replaces them; `solve` is now a command that needs no window and has different options.
- The macroquad renderer.

### Added

- A desktop app to create, solve, edit and save mazes.
- Seeded generation, and `generate` and `solve` commands that need no window.
- Solve statistics, single stepping and heatmaps.
- Race mode and play mode.
- SVG, PNG and GIF export.
- Maze outlines from PNG images.
- Mud and water terrain.
- A browser build.
- Native file dialogs, and remembered window size, folder and theme.
- Presets that carry their mask image and can be exported and imported.
