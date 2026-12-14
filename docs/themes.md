# Themes

A theme colours the maze and the window around it. Amazeing has 21 built-in themes: 12 dark ones, 4 high
contrast, 3 e-ink and 2 light. The default is `twilight-aurora`. Each theme is a TOML file in `assets/scheme/`; the
same file format loads custom themes.

## Choosing a theme

- **In the app:** the view panel's **Theme** section shows each theme as a named strip of colours, dark and light under their own headings; **Colours…** below
  it lists every colour of the chosen theme and what it paints. The choice is saved in `settings.toml`
  (in a browser, in local storage) and used next time. A saved theme that is no longer built in is ignored, and the default is used.
- **From the command line:** `--colors <FILE>` (`-C`) loads a scheme file. In the app it shows as the theme
  `custom`, and `export` draws with it:

  ```sh
  amazeing --colors assets/scheme/parchment-night.toml assets/maze/included/demo-square-ring-5x5.maze
  ```

## Built-in themes

Each picture is a mock that shows every colour a theme sets, on the library maze `small-square-loops-31x31`:
the route found (**Solved**), a search stopped part way, with visited cells, the frontier and its newest cells
(**Searching**), and the heatmap's gradient, here by distance from the start (**Heatmap**). Mud and water are
scattered over the maze, the route too; where a mark lies on them, their colour shows through it, as in the app.
Below them every colour key is named with its value. The pictures come from `cargo themes`.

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
| `twilight-aurora` | `#0b0e12` | `#1b222c` | `#728ba6` | `#ffbf80` | `#6eb470` → `#64c9e1` |
| `ocean-night` | `#0c1112` | `#182526` | `#649193` | `#ffbcaa` | `#46b79d` → `#c5bf67` |
| `ember-night` | `#11100c` | `#252419` | `#898d67` | `#e2cb74` | `#7cb370` → `#c8b0f6` |
| `parchment-night` | `#14110d` | `#2b241b` | `#938b7d` | `#9ee493` | `#a5a3e9` → `#efa464` |
| `sage-night` | `#0d110d` | `#1d261e` | `#848e7b` | `#9ecbf4` | `#4ababa` → `#d8af53` |
| `mocha-pastel` | `#11111b` | `#252534` | `#888da3` | `#fbbd97` | `#95cc91` → `#f38ba8` |
| `rose-dusk` | `#12101a` | `#26233a` | `#8e8ba1` | `#f6c177` | `#31748f` → `#ef8ca8` |
| `wave-ink` | `#111117` | `#23232c` | `#8b8b84` | `#ffb689` | `#98bb6c` → `#ea8b96` |
| `city-night` | `#111118` | `#1f2335` | `#8289ac` | `#ffb68b` | `#9ece6a` → `#7dcfff` |
| `evergreen-night` | `#0c0f10` | `#1e2427` | `#859289` | `#acd3ce` | `#83c092` → `#ea9394` |
| `fjord` | `#0f1115` | `#21242d` | `#7f8ca4` | `#e6bfb3` | `#be9db8` → `#ebcb8b` |
| `safe-night` | `#0f1217` | `#1d262e` | `#7c8e9b` | `#7ddeb5` | `#17bab3` → `#c6b654` |
| `high-contrast` | `#0b0b0d` | `#222226` | `#efeee6` | `#3667b9` | `#8bc26b` → `#f8be6c` |
| `contrast-ember` | `#000000` | `#1c1c1c` | `#f2f2f2` | `#c2410c` | `#16a34a` → `#eab308` |
| `contrast-aurora` | `#000000` | `#1c1c1c` | `#e8f0f8` | `#7e22ce` | `#15803d` → `#d97706` |
| `contrast-neon` | `#000000` | `#1c1c1c` | `#8f8f8f` | `#ffd60a` | `#39ff14` → `#ff7af5` |
| `ink-night` | `#0e0e0e` | `#222222` | `#8a8a8a` | `#f3c078` | `#85b76f` → `#df9797` |
| `slate-ink` | `#0c0e10` | `#1f2226` | `#868c95` | `#77dec7` | `#7db788` → `#e3987c` |
| `kaleido-night` | `#121110` | `#25231f` | `#8d8981` | `#ecc865` | `#83b77e` → `#e19699` |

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
| `paper-day` | `#cecdc3` | `#1c1b1a` | `#fffcf0` | `#bc5215` | `#66800b` → `#205ea6` |
| `linen-day` | `#c9d1db` | `#1b2230` | `#f7f9fc` | `#1d4ed8` | `#15803d` → `#7c3aed` |

- `paper-day` (cream paper and ink-black walls) and `linen-day` (cool blue-grey paper, navy walls) draw
  dark walls and marks on near-white passages, for daylight and print.

### Single-hue custom examples

These are not built-in themes; they are custom scheme files in `assets/scheme/` that can be loaded with `--colors`.

| | |
| --- | --- |
| ![grayscale](images/themes/grayscale.svg) | ![red-biased](images/themes/red-biased.svg) |
| ![green-biased](images/themes/green-biased.svg) | ![blue-biased](images/themes/blue-biased.svg) |
| ![yellow-biased](images/themes/yellow-biased.svg) | ![orange-biased](images/themes/orange-biased.svg) |
| ![cyan-biased](images/themes/cyan-biased.svg) | ![purple-biased](images/themes/purple-biased.svg) |
| ![pink-biased](images/themes/pink-biased.svg) |  |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `grayscale` | `#0b0b0b` | `#212121` | `#f0f0f0` | `#2f2f2f` | `#b3b3b3` → `#2a2a2a` |
| `red-biased` | `#000000` | `#450000` | `#f2dada` | `#2a0a0a` | `#b06161` → `#3a0f0f` |
| `green-biased` | `#030603` | `#0c250c` | `#d8f2d8` | `#0f8808` | `#7ac47a` → `#0f3a0f` |
| `blue-biased` | `#020203` | `#0c1d37` | `#d8e4f2` | `#222c4c` | `#8795c4` → `#0f1f3a` |
| `yellow-biased` | `#121005` | `#2a2408` | `#f2ebd8` | `#322a15` | `#c4ad7a` → `#3a300f` |
| `orange-biased` | `#060403` | `#2a1d12` | `#f2e4d8` | `#ae460a` | `#c49b7a` → `#3a220f` |
| `cyan-biased` | `#030606` | `#0c2525` | `#d8f2f2` | `#094943` | `#8ecbd3` → `#0f3a3a` |
| `purple-biased` | `#040306` | `#241a31` | `#e5d8f2` | `#480888` | `#9d68df` → `#240f3a` |
| `pink-biased` | `#030102` | `#360d20` | `#f2d8e5` | `#510727` | `#c47a9f` → `#3a0f24` |

- `grayscale` uses only greys.
- `red-biased`, `green-biased`, `blue-biased`, `yellow-biased`, `orange-biased`, `cyan-biased`, `purple-biased` and
  `pink-biased` each use only shades of one hue.
- All nine pass the [contrast rules](#contrast-rules) the built-in themes follow.

## Colour keys

Values are RGB numbers written as hex, for example `0xc3bbaa`. A scheme file needs the first ten keys; the last four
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
otherwise it is dark. The window switches
to egui's light or dark style with it, and every panel, field and menu colour is a fixed blend of `color_bg`
toward white or black (`src/gui/look.rs`).

| Surface | Used for | Dark schemes | Light schemes |
| --- | --- | --- | --- |
| Sunken | Text fields | 30% toward black | 90% toward white |
| Panel | Side panel, menu bar, status bar | 3.5% toward white | 35% toward white |
| Surface | Buttons, pickers | 8.5% toward white | 72% toward white |
| Hover | A widget under the pointer | 13% toward white | Surface + 5% black |
| Pressed | A widget being pressed | 17% toward white | Surface + 10% black |
| Elevated | Menus, pop-ups, windows | 7% toward white | 85% toward white |
| Border | Panel edges, resting outlines | 11% toward white | 12% toward black |
| Text | Body text | 90% toward white | 88% toward black |
| Muted | Hints | 55% toward white | 55% toward black |

The accent is the colour halfway between `color_source` and `color_destination`. It marks selections, the text
cursor, links, slider fills and the outline of a hovered or pressed widget. The tools and the side panel's buttons
are raised on a soft shadow; the chosen tool, the chosen tab and each tab's main button are filled with the accent.
A disabled main button rests like the others.

Widgets have 8 pt corners, raised buttons 11 pt, and menus and windows 12 pt. Body text and buttons are 13.5 pt,
headings 18 pt and small text 11 pt.

## Contrast rules

Every built-in theme passes these rules. `bundled_schemes_pass_the_contrast_rules` in `src/gui/themes.rs` checks
them. Ratios are WCAG contrast
ratios; distances are in OKLab colour space, where 0.1 is a plainly visible difference.

| Pair | Minimum |
| --- | --- |
| Passages / walls | 4.5:1 |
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
| Path / passages, path / visited cells | 2:1 |
| Start / passages, goal / passages | 1.4:1 |
| Start / goal | 0.15 apart |
| Mud / passages, water / passages | 1.25:1 and 0.1 apart |
| Mud / walls, water / walls | 3:1 |
| Mud / water | 0.15 apart |
| Heatmap low end / walls | 2.5:1 |
| Heatmap high end / low end | 3:1 |

Dark themes also need a background with a relative luminance of at most 0.006 and walls of at most 0.02. Light
themes need passages of at least 0.75 and walls of at most 0.15.

## Making a theme

Copy a scheme from `assets/scheme/` and change its colours. **Colours…** in the view panel shows what each colour
paints, and [Colour keys](#colour-keys) lists every field.

`assets/scheme/` also includes nine single-hue custom examples, listed in
[Single-hue custom examples](#single-hue-custom-examples).

Load one with `--colors`, as with any custom scheme:

```sh
amazeing --colors assets/scheme/grayscale.toml
amazeing --colors assets/scheme/yellow-biased.toml assets/maze/included/demo-square-ring-5x5.maze
```

Custom schemes loaded with `--colors` are not checked against the rules. To add a built-in theme, see
[Adding a theme](development.md#adding-a-theme).
