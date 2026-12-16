# Themes

A theme colours the maze and the window around it. Amazeing has 30 built-in themes: 12 dark ones, 9
single-hue, 4 high contrast, 3 e-ink and 2 light. The default is `twilight-aurora`. Each theme is a TOML file in `assets/theme/`; the
same file format loads custom themes.

## Choosing a theme

- **In the app:** the view panel's **Theme** section shows each theme as a named strip of colours, dark and light under their own headings; **Colours…** below
  it lists every colour of the chosen theme and what it paints. The choice is saved in `settings.toml`
  (in a browser, in local storage) and used next time. A saved theme that is no longer built in is ignored, and the default is used.
- **From the command line:** `--colors <FILE>` (`-C`) loads a scheme file. In the app it shows as the theme
  `custom`, and `export` draws with it:

  ```sh
  amazeing --colors assets/theme/parchment-night.toml assets/maze/demo-square-ring-5x5.maze
  ```

## Built-in themes

Each picture is a mock that shows every colour a theme sets, on the library maze `small-square-loops-31x31`:
the route found (**Solved**), a search stopped part way, with visited cells, the frontier and its newest cells
(**Searching**), and the heatmap's gradient, here by distance from the start (**Heatmap**). Mud and water are
scattered over the maze, the route too; where a mark lies on them, their colour shows through it, as in the app.
Below them every colour key is named with its value. The pictures come from `amazeing theme-preview` (`cargo themes` in the repository).

### Dark themes

Dark backgrounds with light marks: 19 themes, among them four high contrast and three e-ink.

| | |
| --- | --- |
| ![twilight-aurora](images/themes/twilight-aurora.svg) | ![ocean-night](images/themes/ocean-night.svg) |
| ![ember-night](images/themes/ember-night.svg) | ![parchment-night](images/themes/parchment-night.svg) |
| ![sage-night](images/themes/sage-night.svg) | ![mocha-pastel](images/themes/mocha-pastel.svg) |
| ![rose-dusk](images/themes/rose-dusk.svg) | ![wave-ink](images/themes/wave-ink.svg) |
| ![city-night](images/themes/city-night.svg) | ![evergreen-night](images/themes/evergreen-night.svg) |
| ![fjord](images/themes/fjord.svg) | ![safe-night](images/themes/safe-night.svg) |
| ![high-contrast](images/themes/high-contrast.svg) | ![contrast-ember](images/themes/contrast-ember.svg) |
| ![contrast-aurora](images/themes/contrast-aurora.svg) | ![contrast-neon](images/themes/contrast-neon.svg) |
| ![ink-night](images/themes/ink-night.svg) | ![slate-ink](images/themes/slate-ink.svg) |
| ![kaleido-night](images/themes/kaleido-night.svg) |  |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `twilight-aurora` | `#040508` | `#171d27` | `#7a96b4` | `#ffbf80` | `#81d083` → `#7adff7` |
| `ocean-night` | `#040606` | `#171e1e` | `#6d9b9d` | `#ffbcaa` | `#65e5c7` → `#cac258` |
| `ember-night` | `#060504` | `#1e1d12` | `#929670` | `#e5ce77` | `#a5e098` → `#c8b0f6` |
| `parchment-night` | `#070504` | `#201c16` | `#9a9284` | `#9ee493` | `#c2c0ff` → `#ffba72` |
| `sage-night` | `#040504` | `#181e18` | `#8c9684` | `#a2d0f9` | `#72dfdf` → `#ecc163` |
| `mocha-pastel` | `#05050d` | `#1c1c25` | `#8a92b2` | `#fbbd97` | `#9ad296` → `#ff699c` |
| `rose-dusk` | `#04030a` | `#1c192e` | `#929293` | `#f6c177` | `#236882` → `#ff6ba8` |
| `wave-ink` | `#010102` | `#191a1e` | `#929280` | `#ffb689` | `#b3d787` → `#ffa8b8` |
| `city-night` | `#08080c` | `#1a1d2f` | `#8c93b3` | `#ffb68b` | `#9ece6a` → `#78deff` |
| `evergreen-night` | `#020202` | `#191b1c` | `#86958b` | `#b2d8d3` | `#9dddad` → `#ffa4ac` |
| `fjord` | `#07080c` | `#1b1e27` | `#8595b2` | `#eac3b7` | `#eac1e3` → `#ddb96f` |
| `safe-night` | `#050609` | `#171e24` | `#8396a4` | `#7edfb6` | `#216c68` → `#d0c05e` |
| `high-contrast` | `#0b0b0d` | `#222226` | `#dddddd` | `#3667b9` | `#75ac55` → `#e1a03b` |
| `contrast-ember` | `#000000` | `#1c1c1c` | `#dddddd` | `#c2410c` | `#16a34a` → `#e3ac00` |
| `contrast-aurora` | `#000000` | `#1c1c1c` | `#d7dfe7` | `#783bb9` | `#15803d` → `#d97706` |
| `contrast-neon` | `#000000` | `#1c1c1c` | `#939393` | `#ffd60a` | `#80f472` → `#f982ef` |
| `ink-night` | `#040404` | `#1c1c1c` | `#939393` | `#f3c078` | `#a3d88d` → `#ffb6b5` |
| `slate-ink` | `#040405` | `#1a1c20` | `#8d939c` | `#78dfc8` | `#9fdbaa` → `#ffb091` |
| `kaleido-night` | `#080807` | `#1e1e1d` | `#959491` | `#ecc865` | `#a1dc9b` → `#ffb8bb` |

- `safe-night` keeps the trail, path and ends apart for red-green colour blindness.
- `high-contrast` has near-black walls and near-white passages, for a phone in sunlight or low vision.
- `parchment-night` is warm brown with a green path; `sage-night` is soft green with a blue path.
- **High contrast**: `contrast-ember` (orange route, teal search) and `contrast-aurora` (purple route, sky-blue
  search) draw near-white passages on black like `high-contrast`; `contrast-neon` draws grey passages with neon
  marks: a yellow route, a cyan search and white newest cells.
- **E-ink**: `ink-night` (neutral, sepia route), `slate-ink` (cool, aqua route) and `kaleido-night` (warm, with the
  muted colours of colour e-paper) are mostly grey with a few soft accents, calm for long sessions and e-paper
  monitors.

### Light themes

Near-white passages with dark walls and marks.

| | |
| --- | --- |
| ![paper-day](images/themes/paper-day.svg) | ![linen-day](images/themes/linen-day.svg) |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `paper-day` | `#cecdc3` | `#1c1b1a` | `#f2efe5` | `#bc5215` | `#66800b` → `#205ea6` |
| `linen-day` | `#c9d1db` | `#1c2330` | `#f7f9fc` | `#2452cc` | `#15803d` → `#784dd5` |

- `paper-day` (cream paper and ink-black walls) and `linen-day` (cool blue-grey paper, navy walls) draw
  dark walls and marks on near-white passages, for daylight and print.

### Single-hue themes

Each uses shades of one hue only, listed with the dark themes in the app.

| | |
| --- | --- |
| ![grayscale](images/themes/grayscale.svg) | ![red-biased](images/themes/red-biased.svg) |
| ![green-biased](images/themes/green-biased.svg) | ![blue-biased](images/themes/blue-biased.svg) |
| ![yellow-biased](images/themes/yellow-biased.svg) | ![orange-biased](images/themes/orange-biased.svg) |
| ![cyan-biased](images/themes/cyan-biased.svg) | ![purple-biased](images/themes/purple-biased.svg) |
| ![pink-biased](images/themes/pink-biased.svg) |  |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `grayscale` | `#0b0b0b` | `#212121` | `#dddddd` | `#3a3a3a` | `#848484` → `#2b2b2b` |
| `red-biased` | `#000000` | `#450000` | `#edd8d8` | `#3a3636` | `#b06161` → `#3a0f0f` |
| `green-biased` | `#030603` | `#0c250c` | `#cfe5cf` | `#0f8808` | `#6fb970` → `#0f3a0f` |
| `blue-biased` | `#020203` | `#0c1d37` | `#d4dfed` | `#2c3654` | `#8795c4` → `#0f1f3a` |
| `yellow-biased` | `#121005` | `#2a2408` | `#e3ddce` | `#493b14` | `#ab9b79` → `#3b300d` |
| `orange-biased` | `#060403` | `#2a1d12` | `#e9dbd0` | `#ae460a` | `#bf9676` → `#3a220f` |
| `cyan-biased` | `#030606` | `#0c2525` | `#c9e2e2` | `#054239` | `#8e9ea0` → `#0d3a3a` |
| `purple-biased` | `#040306` | `#241a31` | `#e4d8f1` | `#4e0f91` | `#9d68df` → `#240f3a` |
| `pink-biased` | `#030102` | `#360d20` | `#efd5e2` | `#6f0235` | `#c47a9f` → `#3a0f24` |

- `grayscale` uses only greys.
- `red-biased`, `green-biased`, `blue-biased`, `yellow-biased`, `orange-biased`, `cyan-biased`, `purple-biased` and
  `pink-biased` each use only shades of one hue.
- All nine pass the [contrast rules](#contrast-rules) the built-in themes follow.

## Colour keys

Values are RGB numbers written as hex, for example `0xc3bbaa`. A scheme file needs the first ten keys; the last seven
are optional.

| Key | Colours | Required |
| --- | --- | --- |
| `color_bg` | The canvas behind the maze, and the base of the window's colours | yes |
| `color_block` | Walls, including thin walls | yes |
| `color_open` | Passages | yes |
| `color_visiting` | The search frontier while a generator or solver runs | yes |
| `color_visiting_peak` | The newest frontier cells | yes |
| `color_path` | The solved path | yes |
| `color_source` | The start cell | yes |
| `color_destination` | The goal cell | yes |
| `color_traversed` | Cells the search has already visited | yes |
| `color_perimeter` | The outline around the maze | yes |
| `color_mud` | Mud cells, and a little of every mark on them | no (`0x8a6a3f`) |
| `color_water` | Water cells, and a little of every mark on them | no (`0x2f6fb0`) |
| `color_heat_low` | Low end of the heatmap gradient | no (`0x4b2e83`) |
| `color_heat_high` | High end of the heatmap gradient | no (`0x4fd1a5`) |
| `color_snake_head` | The snake's head on the Snake tab | no (`0xec5a63`) |
| `color_snake_body` | The rest of the snake | no (`0x3d9028`) |
| `color_food` | Food dropped for the snake; faded when out of reach | no (`0x8e48bb`) |

This is `parchment-night.toml`:

```toml
color_bg = 0x14110d
color_block = 0x2b241b
color_open = 0x938b7d
color_visiting = 0x7fd6cf
color_visiting_peak = 0xfff8eb
color_path = 0x9ee493
color_source = 0xa5a3e9
color_destination = 0xefa464
color_traversed = 0x4c4133
color_perimeter = 0x8a6f55
color_mud = 0x8f6648
color_water = 0x8bc2e9
color_heat_low = 0xa34a3d
color_heat_high = 0xe0cb7e
```

## How the window follows the theme

A scheme is light when its background's relative luminance is at least 0.4, as `paper-day` and `linen-day` are;
otherwise it is dark. The window switches to egui's light or dark style with it. Every panel, field and menu colour
takes the hue of `color_bg` at a chroma of at most 0.02, so the window is tinted by the theme but not coloured, and
its lightness is searched in OKLab until it stands a set contrast from the panel (`src/gui/look.rs`). The same
targets hold in every theme: a fixed blend toward white would barely change the contrast near black.

| Surface | Used for | Dark schemes | Light schemes | Contrast |
| --- | --- | --- | --- | --- |
| Panel | Side panel, menu bar, status bar | background L + 0.03, held to 0.19–0.25 | background L + 0.02, held to 0.84–0.88 | |
| Sunken | Text fields | darker than panel | lighter than panel | 1.1:1 to panel |
| Surface | Buttons, pickers | lighter than panel | lighter than panel | 1.3:1 to panel |
| Hover | A widget under the pointer | lighter than surface | darker than surface | 1.1:1 to surface |
| Pressed | A widget being pressed | lighter than surface | darker than surface | 1.2:1 to surface |
| Elevated | Menus, pop-ups, windows | lighter than panel | lighter than panel | 1.15:1 to panel |
| Border | Panel edges, resting outlines | lighter than panel | darker than panel | 1.8:1 to panel |
| Border strong | Windows, open widgets | lighter than panel | darker than panel | 3:1 to panel |
| Text | Body text | L 0.88 | L 0.22 | 9:1 on panel, fields, buttons, menus; 7:1 on hover and pressed |
| Muted | Hints | L 0.66 | L 0.42 | 4.5:1 to panel |

The accent takes the hue halfway between `color_source` and `color_destination`, at a chroma of at most 0.17, made
lighter (in a light theme, darker) until it stands 3:1 against the panel and the buttons. Text on it is black or
white, whichever stands further, at least 4.5:1. It marks selections, the text cursor, links, slider fills and the
outline of a hovered or pressed widget; the hover outline is the accent at 70%, or at full strength where 70% would
fall under 3:1 on the panel. The tools and the side panel's buttons
are raised on a soft shadow; the chosen tool, the chosen tab and each tab's main button are filled with the accent.
A disabled main button rests like the others.

Widgets have 8 pt corners, raised buttons 11 pt, and menus and windows 12 pt. Body text and buttons are 13.5 pt,
headings 18 pt and small text 11 pt.

## Contrast rules

Every built-in theme passes these rules.
`bundled_schemes_pass_the_contrast_rules` in `src/gui/themes.rs` checks them, and
`cargo test -q theme_report -- --ignored --nocapture` prints every measurement, failures marked, while you make a
theme. Ratios are WCAG contrast ratios; distances are in OKLab colour space, where 0.1 is a plainly visible
difference.

| Pair | Minimum |
| --- | --- |
| Passages / walls | 5.5:1, and at most 15:1 |
| Passages / background, walls / background (dark themes) | 1.2:1 |
| Perimeter / background | 3:1 |
| Visited cells / walls, visited cells / passages | 1.5:1 |
| Frontier / passages | 1.8:1 and 0.1 apart |
| Frontier / walls | 3:1 |
| Frontier / path, start, goal | 0.1 apart |
| Newest frontier / passages | 3:1 |
| Newest frontier / visited cells | 2:1 |
| Newest frontier / frontier | 1.6:1 and 0.15 apart |
| Newest frontier / path | 0.15 apart |
| Newest frontier / walls | 2:1 or 0.25 apart |
| Newest frontier / start, goal | 1.5:1 or 0.2 apart |
| Path / passages | 2.5:1 or 0.2 apart |
| Path / visited cells | 2:1 |
| Start / passages, goal / passages | 2:1 or 0.2 apart |
| Start / goal | 0.15 apart |
| Mud / passages, water / passages | 1.25:1 and 0.1 apart |
| Mud / walls, water / walls | 3:1 |
| Mud / water | 0.15 apart |
| Heatmap low end / walls | 2.5:1 |
| Heatmap high end / low end | 3:1 |
| Snake head, snake body, food / passages | 2:1 or 0.2 apart |
| Snake head, snake body, food / walls | 2:1 |
| Snake head, snake body, food / path | 0.1 apart |
| Snake head / snake body, food / snake head, food / snake body | 0.1 apart |

Dark themes also need a background with a relative luminance of at most 0.006 and walls of at most 0.02. Light
themes need passages of at least 0.75 and walls of at most 0.15.

Comfort limits bound contrast from above, so themes stay readable without glare. They hold for the high-contrast
themes too, which sit near the 15:1 ceiling while the others sit nearer the floor.

| Limit | Value |
| --- | --- |
| Lightest large area (background, passages, walls, visited cells, perimeter) in a dark theme | OKLab L ≤ 0.90 |
| Darkest large area in a light theme | OKLab L ≥ 0.20 |
| Chroma of large areas | ≤ 0.12 |
| Chroma of marks (path, start, goal, frontier, mud, water, heatmap, snake, food) | ≤ 0.20 |

Small marks may be lighter than 0.90: a search stays bright against the passages.

## Making a theme

Copy a scheme from `assets/theme/` and change its colours. **Colours…** in the view panel shows what each colour
paints, and [Colour keys](#colour-keys) lists every field.

Load a scheme file with `--colors`:

```sh
amazeing --colors my.toml
amazeing --colors assets/theme/yellow-biased.toml assets/maze/demo-square-ring-5x5.maze
```

Preview a scheme as SVG, in the same form as the previews above, with `amazeing theme-preview my.toml --here`. Run
`amazeing theme-preview` from the repository to redraw every built-in preview in `docs/images/themes/`. See
[`theme-preview`](cli.md#theme-preview).

Custom schemes loaded with `--colors` are not checked against the rules. To add a built-in theme, see
[Adding a theme](development.md#adding-a-theme).
