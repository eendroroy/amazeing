# Themes

[Documentation](../README.md)

A theme colours the maze and the window around it. Amazeing has 21 built-in themes in five groups: 6 Night, 8
Single Hue, 3 High Contrast, 2 E Ink and 2 Light. The default is `twilight-aurora`. Each theme is a TOML file in `assets/theme/`; the
same file format loads custom themes.

## Choosing a theme

- **In the app:** **View ▸ Theme** shows each theme as a named card with a small maze in its colours, in groups (Night, Single Hue, High Contrast, E Ink, Light) that open one at a time, with names in the language chosen; **Colours…** below
  it lists every colour of the chosen theme and what it paints. The choice is saved in `settings.toml`
  (in a browser, in local storage) and used next time. A theme that came with a
  [link](../development/web.md#links-to-a-maze) shows for that visit only, unless you pick one. A saved theme that is no longer built in is ignored, and the default is used.
- **From the command line:** `--colors <FILE>` (`-C`) loads a scheme file. In the app it shows as the theme
  `custom`, and `export` draws with it:

  ```sh
  amazeing --colors assets/theme/parchment-night.toml assets/maze/demo-square-ring-5x5.maze
  ```

## Built-in themes

Each picture is a mock that shows every colour a theme sets, on the library maze `small-square-loops-31x31`:
the route found, with a mouse on it (**Solved**), a search stopped part way, with visited cells, the frontier and its newest cells
(**Searching**), the heatmap's gradient, here by distance from the start (**Heatmap**), and a snake on its way
along the route to food, with two more pieces out of its reach (**Snake**), drawn as the app draws a moving snake.
Mud and water are scattered over the maze, the route too; where a mark lies on them, their colour shows through it,
as in the app. No two themes look alike in any of the four.
Below them every colour key is named with its value. The pictures come from `amazeing theme-preview` (`cargo themes` in the repository).

### Night

Dark backgrounds with light marks: 6 themes.

![twilight_aurora](../assets/themes/twilight_aurora.svg)

![ocean_night](../assets/themes/ocean_night.svg)

![ember_night](../assets/themes/ember_night.svg)

![parchment_night](../assets/themes/parchment_night.svg)

![fjord](../assets/themes/fjord.svg)

![safe_night](../assets/themes/safe_night.svg)

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `twilight-aurora` | `#010206` | `#0f1c29` | `#7d94ac` | `#ffb864` | `#93e195` → `#02617b` |
| `ocean-night` | `#000203` | `#051e20` | `#6f999b` | `#ffa685` | `#006650` → `#f8c964` |
| `ember-night` | `#020200` | `#1b1c06` | `#919474` | `#d2ec87` | `#77e4ab` → `#e6b1ff` |
| `parchment-night` | `#010000` | `#1e1911` | `#989080` | `#73e2b7` | `#bdc1ff` → `#7d4f02` |
| `fjord` | `#000003` | `#111a29` | `#8192ad` | `#ffadc5` | `#7d4676` → `#eac57d` |
| `safe-night` | `#010204` | `#121c23` | `#8194a2` | `#4fe4cc` | `#00685a` → `#decc60` |

- `safe-night` keeps the trail, path and ends apart for red-green colour blindness.
- `parchment-night` is warm brown with a green path.

### Single Hue

8 themes, each in shades of one hue only.

![grayscale](../assets/themes/grayscale.svg)

![red_biased](../assets/themes/red_biased.svg)

![green_biased](../assets/themes/green_biased.svg)

![blue_biased](../assets/themes/blue_biased.svg)

![yellow_biased](../assets/themes/yellow_biased.svg)

![cyan_biased](../assets/themes/cyan_biased.svg)

![purple_biased](../assets/themes/purple_biased.svg)

![pink_biased](../assets/themes/pink_biased.svg)

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `grayscale` | `#0b0b0b` | `#202020` | `#dddddd` | `#393939` | `#1f1f1f` → `#010101` |
| `red-biased` | `#100908` | `#2b1e1b` | `#f1d7d1` | `#731502` | `#ab928c` → `#3f150d` |
| `green-biased` | `#080d08` | `#1c241b` | `#d2e3d1` | `#004508` | `#747d73` → `#012703` |
| `blue-biased` | `#080b10` | `#1b222c` | `#d2dff2` | `#01377c` | `#6e809a` → `#12243f` |
| `yellow-biased` | `#0d0b06` | `#252216` | `#e4dec8` | `#453a03` | `#898263` → `#27210b` |
| `cyan-biased` | `#060d0d` | `#152525` | `#c7e4e4` | `#024244` | `#818282` → `#042525` |
| `purple-biased` | `#0c0a0f` | `#231f29` | `#e1d9ee` | `#4e2278` | `#8a7b9f` → `#2c1843` |
| `pink-biased` | `#0f090c` | `#291d23` | `#edd6e2` | `#6c0f4e` | `#807f7f` → `#3b132c` |

- `grayscale` uses only greys.
- `red-biased`, `green-biased`, `blue-biased`, `yellow-biased`, `cyan-biased`, `purple-biased` and
  `pink-biased` each use only shades of one hue.
- All eight pass the [contrast rules](#contrast-rules) the built-in themes follow.

### High Contrast

Near-white passages or bright marks on black: 3 themes.

![high_contrast](../assets/themes/high_contrast.svg)

![contrast_ember](../assets/themes/contrast_ember.svg)

![contrast_neon](../assets/themes/contrast_neon.svg)

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `high-contrast` | `#0b0b0b` | `#222222` | `#dddddd` | `#3267bf` | `#5f9c35` → `#d59f02` |
| `contrast-ember` | `#0b0b0b` | `#212121` | `#dddddd` | `#bc2b02` | `#01a984` → `#ad7507` |
| `contrast-neon` | `#020202` | `#1b1b1b` | `#929292` | `#f0e210` | `#bfc503` → `#ff8bf6` |

- `high-contrast` has near-black walls and near-white passages, for a phone in sunlight or low vision.
- `contrast-ember` (orange route, green search) draws near-white passages on black like `high-contrast`; `contrast-neon` draws grey passages with neon
  marks: a yellow route, a green search and white newest cells.

### E Ink

Mostly grey with a few soft accents: 2 themes.

![ink_night](../assets/themes/ink_night.svg)

![slate_ink](../assets/themes/slate_ink.svg)

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `ink-night` | `#020202` | `#1b1b1b` | `#929292` | `#d8cd7f` | `#416a2f` → `#feb9b9` |
| `slate-ink` | `#000001` | `#161a1f` | `#8b919a` | `#72e5ff` | `#2c6c3d` → `#76341a` |

- `ink-night` (neutral, sepia route) and `slate-ink` (cool, aqua route) are mostly grey with a few soft
  accents, calm for long sessions and e-paper monitors.

### Light

Near-white passages with dark walls and marks: 2 themes.

![paper_day](../assets/themes/paper_day.svg)

![linen_day](../assets/themes/linen_day.svg)

| Theme | Background | Walls | Passages | Path | Start → goal |
| --- | --- | --- | --- | --- | --- |
| `paper-day` | `#d2d1ce` | `#23221d` | `#f8f5ec` | `#6951bb` | `#37820e` → `#1a71cb` |
| `linen-day` | `#ced1d4` | `#1f2225` | `#eff6fd` | `#017c1f` | `#37a643` → `#7555c7` |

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

Values are RGB numbers written as hex, for example `0xc3bbaa`. A scheme file needs the first ten keys; the others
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
| `color_snake_head` | The snake's head on the Snake tab | no (`0x20e8b7`) |
| `color_snake_body` | The snake just behind its head; the body fades from it to the tail colour | no (`0xc0f9ff`) |
| `color_snake_tail` | The end of the snake's tail | no (`0x94d7fe`) |
| `color_food` | Food dropped for the snake; faded when out of reach | no (`0xff8c82`) |
| `color_mouse_coat` | The mouse's body and ears on the Mouse tab | no (`color_snake_head`) |
| `color_mouse_accent` | The insides of the mouse's ears, and its nose | no (`color_snake_body`) |
| `color_mouse_tail` | The mouse's tail, and the **Trail** effect behind it | no (`color_snake_body`) |

This is `parchment-night.toml`:

```toml
[metadata]
name = "parchment_night"
category = "night"

[colors]
color_bg = 0x010000
color_block = 0x1e1911
color_open = 0x989080
color_visiting = 0xcfd271
color_visiting_peak = 0xffffff
color_path = 0x73e2b7
color_source = 0xbdc1ff
color_destination = 0x7d4f02
color_traversed = 0x4d4d20
color_perimeter = 0x81796a
color_mud = 0x9c6235
color_water = 0x3678a4
color_heat_low = 0x64712b
color_heat_high = 0xffc09e
color_snake_head = 0xd59dfe
color_snake_body = 0xd5efff
color_snake_tail = 0x0cd3ff
color_food = 0xfebd91
color_mouse_coat = 0xddf9fe
color_mouse_accent = 0x8c6ebd
color_mouse_tail = 0xa689da
```

## How the window follows the theme

A scheme is light when its background's relative luminance is at least 0.4, as `paper-day` and `linen-day` are;
otherwise it is dark. The window switches to egui's light or dark style with it. Every panel, field and menu colour
takes the hue of `color_bg` at a chroma of at most 0.02, so the window is tinted by the theme but not coloured, and
its lightness is searched in OKLab until it stands a set contrast from the panel (`src/gui/look.rs`). The same
targets hold in every theme: a fixed blend toward white would barely change the contrast near black.

| Surface | Used for | Dark schemes | Light schemes | Contrast |
| --- | --- | --- | --- | --- |
| Bar | The bars at the top and bottom | the background | the background | |
| Panel | Side panel | background L + 0.03, held to 0.19–0.25 | background L + 0.02, held to 0.84–0.88 | |
| Sunken | Text fields | darker than panel | lighter than panel | 1.1:1 to panel |
| Surface | Buttons, pickers | lighter than panel | lighter than panel | 1.3:1 to panel |
| Hover | A widget under the pointer | lighter than surface | darker than surface | 1.1:1 to surface |
| Pressed | A widget being pressed | lighter than surface | darker than surface | 1.2:1 to surface |
| Elevated | Menus, pop-ups, windows | lighter than panel | lighter than panel | 1.15:1 to panel |
| Border | Panel edges, resting outlines | lighter than panel | darker than panel | 1.8:1 to panel, 1.7:1 to bar |
| Border strong | Windows, open widgets | lighter than panel | darker than panel | 3:1 to panel |
| Text | Body text | L 0.88 | L 0.22 | 9:1 on bar, panel, fields, buttons, menus; 7:1 on hover, pressed and tint |
| Muted | Hints | L 0.66 | L 0.42 | 4.5:1 to bar and panel |

The accent takes the hue halfway between `color_source` and `color_destination`, at a chroma of at most 0.17, made
lighter (in a light theme, darker) until it stands 3:1 against the bars, the panel and the buttons. Text on it is
black or white, whichever stands further, at least 4.5:1. It marks selections, the text cursor, links, slider fills
and the outline of a hovered or pressed widget; the hover outline is the accent at 70%, or at full strength where 70%
would fall under 3:1 on the panel. It fills each tab's main button; the chosen tab, tool and mode take a tint, a
quarter of the way from the panel to the accent, and an outline in it. A disabled main button rests like the others.

Widgets have 8 pt corners, buttons 11 pt, and menus and windows 12 pt. Body text and buttons are 13.5 pt,
headings 18 pt and small text 11 pt.

## Contrast rules

Every built-in theme passes these rules. They live in [`assets/rule/theme.toml`](../../assets/rule/theme.toml),
which you can edit by hand; the tests and `cargo colours` both read it, so a change there is enough.
`bundled_schemes_pass_the_contrast_rules` in `src/gui/themes.rs` checks them, and
`cargo test -q theme_report -- --ignored --nocapture` prints every measurement, failures marked, while you make a
theme. Ratios are WCAG contrast ratios; distances are in OKLab colour space, where 0.1 is a plainly visible
difference.

| Pair | Minimum |
| --- | --- |
| Passages / walls | 5.5:1, and at most 15:1 |
| Passages / background, walls / background (dark themes) | 1.2:1 |
| Perimeter / background | 3:1 |
| Visited cells / walls, visited cells / passages, frontier / visited cells | 1.5:1 |
| Frontier / passages | 1.9:1 and 0.1 apart |
| Frontier / walls | 3:1 |
| Frontier / path, start, goal | 0.1 apart |
| Newest frontier / passages | 3:1 |
| Newest frontier / visited cells | 2:1 |
| Newest frontier / frontier | 1.6:1 and 0.15 apart |
| Newest frontier / path | 0.15 apart |
| Newest frontier / walls | 2:1 or 0.25 apart |
| Newest frontier / start, goal | 1.5:1 or 0.2 apart |
| Path / passages | 2.5:1 or 0.2 apart |
| Path / visited cells | 2.2:1 |
| Start / passages, goal / passages | 2.2:1 or 0.2 apart |
| Start / path, goal / path | 0.1 apart |
| Start / goal | 0.15 apart |
| Mud / passages, water / passages | 1.4:1 and 0.1 apart |
| Mud / walls, water / walls | 3:1 |
| Mud / water | 0.15 apart |
| Heatmap low end / walls | 3:1 |
| Heatmap high end / low end, high end / walls | 3:1 |
| Snake head, body, tail, food / passages | 2:1 or 0.2 apart |
| Snake head, body, tail, food / walls | 2:1 |
| Snake head, body, tail, food / path | 0.1 apart |
| Snake head / body, snake head / tail, snake body / tail, food / head, body and tail | 0.1 apart |
| Mouse coat, tail / passages, path, visited cells | 0.1 apart |
| Mouse coat / its ears and nose | 0.15 apart |

A theme without room for one of the contrast ratios or distances says so with `waive` in its
[input](../../assets/rule/theme-input.toml), and the tests let it off. Only `grayscale` does, for the snake's tail
against its body: it has greys enough for the head, the body and the food, but not for a fourth.

The colours alone do not have to carry the snake, the mouse and the food: the app draws each inside an outline that
stands out from everything it crosses. `the_snake_the_mouse_and_the_food_stand_out_on_any_ground` in
`src/gui/sight.rs` draws them in six themes, with and without effects, and checks that at least 90% of every edge
stands at 3:1 from what is around it, with no longer gap than a tenth, and that the eyes stand at 4.5:1.

`cargo colours` also has wishes, in `[generator.prefer]`, and names each one a theme misses, and by how much:

- **Snake, mouse and food:** 3:1 against passages, or as near it as a colour can get there; the mouse's coat also against
  the path, visited cells and its ears. Night themes with mid-grey passages reach it only with near-white.
- **Colour blindness:** start and goal, the search against the path, start and goal, and the food against the path
  stay at least 0.06 apart as protanopia, deuteranopia and tritanopia each see them (Machado, Oliveira and
  Fernandes, 2009). The snake's head and body and the mouse's coat stay 0.1 from the path that way, and the food 0.1
  from the snake. These pairs differ mainly by hue, so they are the ones colour blindness
  can merge; the pairs told apart by lightness keep their contrast for every eye.
- **Even heatmap:** along the heatmap from its low end to its high end, as the app blends it, no step is more than
  1.8 times another, and lightness runs one way, so equal changes in heat look equal.
- **Snake body and tail:** 0.12 apart where the theme has room.

Past these rules, every bundled theme's colours come from one formula, worked out in the OKLCH colour space by
`cargo colours` (`tools/xtask/src/bin/theme-colours.rs`). Add `--write` to rebuild the theme files, then run
`cargo themes` to redraw the pictures:

- Large areas (background, walls, passages, visited cells, edge) are near-neutral, tinted with the theme's own hue,
  so the coloured marks on them stand out.
- The marks of a family of themes share one lightness and one chroma and differ by hue, so they read as one set.
  Each theme keeps the hues it is known by: its path, its start and goal, its search, mud and water, its snake,
  mouse and food. [`assets/rule/theme-input.toml`](../../assets/rule/theme-input.toml) holds them, and the theme files
  are only ever written from it, so the same input always gives the same colours.
- The snake's body is paler than its head, except in grayscale, and fades into the tail. In grayscale the two share one grey, so only its narrowing shows the tail.
- Single-hue themes keep their one hue and tell marks apart by lightness, and grayscale stays grey.
- A theme's colours are chosen together, so one gives way where that leaves the others more room. The palette nearest to
  the look asked for wins; keeping the ground and the path counts three times as much as the other colours, and a wish
  counts by its weight. Nothing is written unless every theme has a palette that meets the rules; the rules in the way
  are named. `cargo colours --check` fails when the theme files are not what the inputs give.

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

Copy a scheme from `assets/theme/` and change its colours. **View ▸ Theme ▸ Colours…** shows what each colour
paints, and [Colour keys](#colour-keys) lists every field.

Load a scheme file with `--colors`:

```sh
amazeing --colors my.toml
amazeing --colors assets/theme/yellow-biased.toml assets/maze/demo-square-ring-5x5.maze
```

Preview a scheme as SVG, in the same form as the previews above, with `amazeing theme-preview my.toml --here`. Run
`amazeing theme-preview` from the repository to redraw every built-in preview in `docs/assets/themes/`. See
[`theme-preview`](cli.md#theme-preview).

Custom schemes loaded with `--colors` are not checked against the rules. To add a built-in theme, see
[Adding a theme](../development/README.md#adding-a-theme).
