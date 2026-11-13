# amazeing

Amazeing is a maze generator/solver application with simulation/visualization.

![title_animation_1.gif](assets/image/title_animation_1.gif)
![title_animation_2.gif](assets/image/title_animation_2.gif)
![title_animation_3.gif](assets/image/title_animation_3.gif)

## Installation

Clone the repository and build the project:

```sh
git clone https://github.com/eendroroy/amazeing.git
cd amazeing
make install # this will install shell-completions
amzeing --help
```

### Key/Mouse events

| Input | Action | Available in |
|---|---|---|
| `Q` or `Escape` | Quit the current view | All interactive modes |
| `Ctrl`+`I` | Save the current screen as a PNG in the current directory | All interactive modes |
| `Ctrl`+`S` | Save the maze | Non-simulation create with a `--maze` path; view update mode |
| `Space` | Start generation or a solve simulation; pause/resume a running simulation | Create; solve simulation (`--verbose`/`-v`) |
| `R` | Reset the simulation and clear selections | Create and solve simulations |
| Left click | Toggle a source in create; select a source in solve | Create and solve |
| `Shift`+left click | Select the destination | Create and solve |
| Left click / `Shift`+left click | Open / block a cell | View update mode (`--update`/`-u`) |

Select sources and the destination before starting generation. A destination is required for `a-star` and
`bidirectional-a-start` generation. Non-simulation solve runs automatically once a source and destination are selected.

## Color schemes

The default palette is **Twilight Aurora**, with dark blue maze tones, a reddish visiting trail, and a pale
yellow visiting peak. Select another scheme with the global `--colors` (`-C`) option:

```sh
amazeing --colors assets/scheme/parchment.toml view --maze assets/maze/001_005_005_square.maze
```

The collection contains nine soft dark themes: `twilight-aurora`, `ocean-night`, `ember-night`, `violet-night`, `forest-night`,
`parchment`, `mist-blue`, `rose-day`, and `sage-day`. Each file is in `assets/scheme/` with a `.toml` extension.
Their base colors increase in relative luminance from background to block, traversed, open, and visiting; the
visiting peak is lighter still, with at least 2:1 base-color contrast against every other semantic color and
4:1 against open cells. Visiting uses a distinct color with at least 2:1 contrast against open cells.
Simulation effects modify the displayed colors and can reduce their contrast.
The former numbered and color-named example files have been replaced, so update any scripts using their paths.
Custom TOML schemes using the existing ten color fields remain supported.

The offline [color scheme generator](assets/scheme-generator.html) previews all palette colors in an animated
hexagonal maze and produces TOML that can be copied into a scheme file. Random palettes follow the same darkness,
lightness-order and contrast rules as the bundled themes, using analogous maze colors with complementary and
contrasting accents. Visiting colors are also checked for perceptual separation from open cells, the path,
endpoints, and perimeter. The generator suggests a name for each palette and marks it as modified after manual
edits. Optionally select a color affinity to guide the maze's base hue before randomizing. Manual color choices
remain unrestricted, with a warning when they violate those rules. These checks do not restrict custom schemes
loaded by the application.

## Generate Maze

| Algorithm          | Maze Shape | Unit Shape |                                                                                                  |
|--------------------|------------|------------|--------------------------------------------------------------------------------------------------|
| Dfs                | Rectangle  | Hexagon    | [![](https://img.youtube.com/vi/twafvSeVQOs/0.jpg)](https://www.youtube.com/watch?v=twafvSeVQOs) |
| Dfs (Multi Source) | Rectangle  | Square     | [![](https://img.youtube.com/vi/fL93bHyf6-M/0.jpg)](https://www.youtube.com/watch?v=fL93bHyf6-M) |
| Dfs                | Rectangle  | Square     | [![](https://img.youtube.com/vi/iyxUARc2T2g/0.jpg)](https://www.youtube.com/watch?v=iyxUARc2T2g) |
| Bfs                | Rectangle  | Square     | [![](https://img.youtube.com/vi/st8RLTgAuuE/0.jpg)](https://www.youtube.com/watch?v=st8RLTgAuuE) |
| Dfs                | Triangle   | Hexagon    | [![](https://img.youtube.com/vi/0c4s49G1RAk/0.jpg)](https://www.youtube.com/watch?v=0c4s49G1RAk) |
| A* (Manhattan)     | Circle     | Hexagon    | [![](https://img.youtube.com/vi/CZanPMEyYZE/0.jpg)](https://www.youtube.com/shorts/CZanPMEyYZE)  |

## Solve Maze

| Algorithm      | Maze Shape | Unit Shape |                                                                                                  |
|----------------|------------|------------|--------------------------------------------------------------------------------------------------|
| A* (Octile)    | Rectangle  | Hexagon    | [![](https://img.youtube.com/vi/MRt7X6JGDuo/0.jpg)](https://www.youtube.com/watch?v=MRt7X6JGDuo) |
| A* (Manhattan) | Rectangle  | Square     | [![](https://img.youtube.com/vi/LkxyikxTX6Y/0.jpg)](https://www.youtube.com/watch?v=LkxyikxTX6Y) |
| DFS            | Rectangle  | Square     | [![](https://img.youtube.com/vi/9F8XRL7lnIU/0.jpg)](https://www.youtube.com/shorts/9F8XRL7lnIU)  |
| BFS            | Rectangle  | Square     | [![](https://img.youtube.com/vi/h8q5vi68fz0/0.jpg)](https://www.youtube.com/shorts/h8q5vi68fz0)  |

## License

This project is licensed under the [GNU AGPL-3.0 License](https://www.gnu.org/licenses/agpl-3.0.html).
See the [LICENSE](./LICENSE) file for more details.
