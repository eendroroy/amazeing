# Themes

A theme colours the maze and the window around it. Amazeing has 30 built-in themes in five groups: 12 Night, 9
Single Hue, 4 High Contrast, 3 E Ink and 2 Light. The default is `twilight-aurora`. Each theme is a TOML file in `assets/theme/`; the
same file format loads custom themes.

## Choosing a theme

- **In the app:** the view panel's **Theme** section shows each theme as a named strip of colours, in groups (Night, Single Hue, High Contrast, E Ink, Light) that open one at a time, with names in the language chosen; **Colours…** below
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

### Night

Dark backgrounds with light marks: 12 themes.

| | |
| --- | --- |
| ![twilight_aurora](images/themes/twilight_aurora.svg) | ![ocean_night](images/themes/ocean_night.svg) |
| ![ember_night](images/themes/ember_night.svg) | ![parchment_night](images/themes/parchment_night.svg) |
| ![sage_night](images/themes/sage_night.svg) | ![mocha_pastel](images/themes/mocha_pastel.svg) |
| ![rose_dusk](images/themes/rose_dusk.svg) | ![wave_ink](images/themes/wave_ink.svg) |
| ![city_night](images/themes/city_night.svg) | ![evergreen_night](images/themes/evergreen_night.svg) |
| ![fjord](images/themes/fjord.svg) | ![safe_night](images/themes/safe_night.svg) |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `twilight-aurora` | `#010306` | `#101d2a` | `#7e95ad` | `#ffb964` | `#93e195` → `#146a7b` |
| `ocean-night` | `#000404` | `#051f20` | `#729b9d` | `#ff987d` | `#5be8c8` → `#decc60` |
| `ember-night` | `#020300` | `#1c1d0b` | `#929576` | `#e7cb60` | `#9ee18f` → `#eeadfe` |
| `parchment-night` | `#030201` | `#201b12` | `#9c9383` | `#a8de8f` | `#c7c5ff` → `#fbc36f` |
| `sage-night` | `#020301` | `#171d12` | `#8c9683` | `#98d2fd` | `#65e1e1` → `#edc775` |
| `mocha-pastel` | `#020206` | `#171b2b` | `#8b92b0` | `#ffb98d` | `#a4dca0` → `#ffb6b8` |
| `rose-dusk` | `#020204` | `#1b1b22` | `#91919e` | `#f9bf6d` | `#5ddefd` → `#feb9bb` |
| `wave-ink` | `#030301` | `#1d1c13` | `#949482` | `#ffbb71` | `#b5db85` → `#feb9ba` |
| `city-night` | `#020207` | `#171a2c` | `#8b92b3` | `#feb554` | `#acdd78` → `#29e2fe` |
| `evergreen-night` | `#010302` | `#151e18` | `#86978c` | `#6be4d8` | `#96e3aa` → `#ffaeb5` |
| `fjord` | `#010206` | `#131b29` | `#8393ae` | `#ffaf97` | `#f3b4e9` → `#e9c57d` |
| `safe-night` | `#010305` | `#131d25` | `#8295a3` | `#6de5b5` | `#44e5dd` → `#decc61` |

- `safe-night` keeps the trail, path and ends apart for red-green colour blindness.
- `parchment-night` is warm brown with a green path; `sage-night` is soft green with a blue path.

### Single Hue

9 themes, each in shades of one hue only.

| | |
| --- | --- |
| ![grayscale](images/themes/grayscale.svg) | ![red_biased](images/themes/red_biased.svg) |
| ![green_biased](images/themes/green_biased.svg) | ![blue_biased](images/themes/blue_biased.svg) |
| ![yellow_biased](images/themes/yellow_biased.svg) | ![orange_biased](images/themes/orange_biased.svg) |
| ![cyan_biased](images/themes/cyan_biased.svg) | ![purple_biased](images/themes/purple_biased.svg) |
| ![pink_biased](images/themes/pink_biased.svg) |  |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `grayscale` | `#0b0b0b` | `#222222` | `#dcdcdc` | `#3c3c3c` | `#4c4c4c` → `#242424` |
| `red-biased` | `#100908` | `#2b1e1c` | `#f1d7d3` | `#3d3939` | `#ac5e53` → `#3f140f` |
| `green-biased` | `#080d08` | `#1c241b` | `#d1e2d0` | `#014506` | `#448c44` → `#012e03` |
| `blue-biased` | `#080b10` | `#1c222c` | `#d2dff2` | `#293b57` | `#5f7aa3` → `#12243f` |
| `yellow-biased` | `#0c0b06` | `#242216` | `#e2ddc7` | `#433a12` | `#877f5c` → `#2b2401` |
| `orange-biased` | `#0f0a06` | `#291f17` | `#eddacb` | `#593003` | `#644122` → `#321c07` |
| `cyan-biased` | `#060d0d` | `#152525` | `#c7e3e3` | `#004444` | `#738282` → `#032a2a` |
| `purple-biased` | `#0c0a0f` | `#241f2a` | `#e0d8ed` | `#570d8f` | `#9159ce` → `#2c1843` |
| `pink-biased` | `#0f090b` | `#2a1e22` | `#efd6df` | `#730e43` | `#aa5f7d` → `#3d1226` |

- `grayscale` uses only greys.
- `red-biased`, `green-biased`, `blue-biased`, `yellow-biased`, `orange-biased`, `cyan-biased`, `purple-biased` and
  `pink-biased` each use only shades of one hue.
- All nine pass the [contrast rules](#contrast-rules) the built-in themes follow.

### High Contrast

Near-white passages or bright marks on black: 4 themes.

| | |
| --- | --- |
| ![high_contrast](images/themes/high_contrast.svg) | ![contrast_ember](images/themes/contrast_ember.svg) |
| ![contrast_aurora](images/themes/contrast_aurora.svg) | ![contrast_neon](images/themes/contrast_neon.svg) |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `high-contrast` | `#0b0b0b` | `#222222` | `#dcdcdc` | `#3165be` | `#61a039` → `#db940d` |
| `contrast-ember` | `#0b0b0b` | `#222222` | `#dcdcdc` | `#ba2f0f` | `#05aa4b` → `#cd9c0e` |
| `contrast-aurora` | `#0a0b0d` | `#1f2226` | `#d6dde4` | `#7e46bd` | `#04a84e` → `#f87e09` |
| `contrast-neon` | `#020202` | `#1b1b1b` | `#929292` | `#fdd406` | `#82ef75` → `#ff8af5` |

- `high-contrast` has near-black walls and near-white passages, for a phone in sunlight or low vision.
- `contrast-ember` (orange route, teal search) and `contrast-aurora` (purple route, sky-blue
  search) draw near-white passages on black like `high-contrast`; `contrast-neon` draws grey passages with neon
  marks: a yellow route, a cyan search and white newest cells.

### E Ink

Mostly grey with a few soft accents: 3 themes.

| | |
| --- | --- |
| ![ink_night](images/themes/ink_night.svg) | ![slate_ink](images/themes/slate_ink.svg) |
| ![kaleido_night](images/themes/kaleido_night.svg) |  |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `ink-night` | `#020202` | `#1b1b1b` | `#929292` | `#ebca9c` | `#b9d9ac` → `#855151` |
| `slate-ink` | `#020204` | `#181b20` | `#8d939c` | `#9edfcf` | `#aedbb6` → `#845442` |
| `kaleido-night` | `#030202` | `#1b1b19` | `#93928f` | `#e5cc89` | `#b4dea4` → `#feb4c8` |

- `ink-night` (neutral, sepia route), `slate-ink` (cool, aqua route) and `kaleido-night` (warm, with the
  muted colours of colour e-paper) are mostly grey with a few soft accents, calm for long sessions and e-paper
  monitors.

### Light

Near-white passages with dark walls and marks: 2 themes.

| | |
| --- | --- |
| ![paper_day](images/themes/paper_day.svg) | ![linen_day](images/themes/linen_day.svg) |

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `paper-day` | `#d2d1cd` | `#23221d` | `#f8f5ec` | `#ad4600` | `#38830f` → `#1b6ec8` |
| `linen-day` | `#cfd1d4` | `#1f2226` | `#f0f6fd` | `#305ac2` | `#038824` → `#7555c6` |

- `paper-day` (cream paper and ink-black walls) and `linen-day` (cool blue-grey paper, navy walls) draw
  dark walls and marks on near-white passages, for daylight and print.

## Name and category

A scheme file has two sections: `[metadata]` with its name and category, both keys in snake case, and `[colors]` with its [colour keys](#colour-keys):

```toml
[metadata]
name = "twilight_aurora"
category = "night"

[colors]
color_bg = 0x010306
color_block = 0x101d2a
```

`[colors]` is required and `[metadata]` optional. A key outside both sections, or in the wrong one, is refused.

- `name` is the theme's name key. The app shows its text from `[theme_names]` in the language files
  (`twilight_aurora` → Twilight Aurora); a key no language file lists shows as written. Without `name`, the file's name is used. The theme's id, which settings and `list` use,
  stays the file name (`twilight-aurora`).
- `category` is its group key: `night`, `single_hue`, `high_contrast`, `e_ink` or `light`, shown with its text from
  `[theme_categories]`. Without it, a dark scheme is `night` and a light one `light`. Any other value, `custom` included, is refused, and the error lists the valid keys.
  The `--colors` scheme always shows in its own **Custom** group.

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
| `color_snake_head` | The snake's head on the Snake tab | no (`0x3cd895`) |
| `color_snake_body` | The snake just behind its head; the body fades from it to the tail colour | no (`0xeaecba`) |
| `color_snake_tail` | The end of the snake's tail | no (`0xeb8f13`) |
| `color_food` | Food dropped for the snake; faded when out of reach | no (`0xebaafa`) |

This is `parchment-night.toml`:

```toml
[metadata]
name = "parchment_night"
category = "night"

[colors]
color_bg = 0x030201
color_block = 0x201b12
color_open = 0x9c9383
color_visiting = 0x55e0d7
color_visiting_peak = 0xffffff
color_path = 0xa8de8f
color_source = 0xc7c5ff
color_destination = 0xfbc36f
color_traversed = 0x51493b
color_perimeter = 0x82796a
color_mud = 0x9c6235
color_water = 0x3578a4
color_heat_low = 0x985247
color_heat_high = 0xe5d187
color_snake_head = 0xdf9bfc
color_snake_body = 0xdbe6fe
color_snake_tail = 0x07d2fe
color_food = 0xffc48a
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
| Snake head, body, tail, food / passages | 2:1 or 0.2 apart |
| Snake head, body, tail, food / walls | 2:1 |
| Snake head, body, tail, food / path | 0.1 apart |
| Snake head / body, snake head / tail, food / head, body and tail | 0.1 apart |

Past these rules, every bundled theme's colours come from one formula, worked out in the OKLCH colour space by
`scripts/theme-colours.py` (run it with `--write` to rebuild the theme files):

- Large areas (background, walls, passages, visited cells, edge) are near-neutral, tinted with the theme's own hue,
  so the coloured marks on them stand out.
- The marks of a family of themes share one lightness and one chroma and differ by hue, so they read as one set.
  Each theme keeps the hues it is known by: its path, its start and goal, its search, mud and water.
- The snake and the food take the two hues furthest from the path, the search and the passages, across the wheel from
  each other. The body is pale and fades into a vivid tail a turn further round the wheel; the head stands apart
  from both. Grayscale and a few single-hue themes have no lightness left for the fade, so body and tail match there.
- Single-hue themes keep their one hue and tell marks apart by lightness, and grayscale stays grey.
- Each colour is placed in turn as near its target as the rules above allow.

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
