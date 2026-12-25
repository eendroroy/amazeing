# UI specification

[Specs index](README.md) · [Requirements](requirements.md) · [User journeys and stories](user-stories.md)

This document says how the app's window is laid out, how each part looks and behaves, and how that changes between a
desktop, a tablet and a phone. It describes the app as of version 0.16.0 in the
[changelog](../../CHANGELOG.md). The [app guide](../reference/gui.md) tells a user what each setting does; this document
gives the rules a change to the interface must keep. Rules have IDs (`UI-…`) so tests, reviews and requirements can
point at them.

Sizes are in points (logical pixels). "Accent", "panel" and the other colour names are the tokens in
[section 3](#3-design-tokens).

## 1. Principles

| ID | Rule |
|---|---|
| UI-P1 | **The maze comes first.** Every layout gives the canvas the most room it can; settings fold, float or scroll before the canvas shrinks. |
| UI-P2 | **One look from the maze.** Every surface colour is drawn from the theme's background, and the one highlight colour (the accent) from its start and goal colours, so the chrome always matches the maze. |
| UI-P2a | **Settings lie on top, bars lie in the canvas.** The bars share the maze's background, parted from the canvas by a hairline; only the settings and what pops up have a surface of their own. |
| UI-P3 | **Nothing moves under a recording.** While a video records, no panel changes size and nothing is drawn over the recorded area. |
| UI-P4 | **Same features everywhere.** A phone reaches every feature a desktop has; only the way in changes (a menu, a sheet, a panel that slides over). |
| UI-P5 | **Draw what the fonts lack.** Labels use only characters the bundled fonts draw; symbols (play, pause, step, menu arrows) are painted as shapes ([NFR-6](requirements.md)). |
| UI-P6 | **Quiet until chosen.** Resting widgets are flat and faint; the chosen tool, tab and mode take a tint of the accent and an outline in it. Only the next thing to do, one button at a time, is filled with the accent. |

## 2. Layouts

### 2.1 Choosing a layout

The layout is chosen every frame from the window's size in points (`Layout::of`). How large controls are does not
depend on it: see [UI-T4](#73-touch).

| Layout | When | Used by |
|---|---|---|
| **Desktop** | width ≥ 840 and not Low | desktop windows, tablets on their side, laptops |
| **Portrait** | width < 840 and not Low | phones and tablets held upright, narrow desktop windows |
| **Low** | height < 480 and width ≥ 560 | phones on their side, low desktop windows |

| ID | Rule |
|---|---|
| UI-L1 | A window of 1200 × 800 (the test size) is Desktop; 390 × 844 and 768 × 1024 are Portrait; 844 × 390, 568 × 320 and 1200 × 450 are Low. |
| UI-L2 | Changing layout keeps every setting, the maze, the view and any run; only placement changes. |
| UI-L3 | A tablet uses Portrait upright (768 × 1024) and Desktop on its side (1024 × 768). Its touch rules are those of [section 7.3](#73-touch). |

### 2.2 Desktop

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ ◧ File Edit │ maze • [Build|Solve|…]  [●Start ●Goal][●Open …] Code View Fit ⋯│  top bar
├──────────────┬────────────────────────────────────────────────┬──────────────┤
│ settings     │                                                │ view, from   │
│ panel: the   │                  canvas                        │ 1600 wide    │
│ tab's, the   │                                                │ (theme,      │
│ view's or    │                                                │  effects,    │
│ the video's  │                                                │  walls,      │
│ (scrolls)    │                                                │  heatmap)    │
├──────────────┴────────────────────────────────────────────────┴──────────────┤
│ [Generate][Watch] │ ⏸ ⏮ ⏭ ⟲ ──●── 100 │ Hexagon 43 × 59 · … +3   12,4 31% │ ●│  bottom bar
└──────────────────────────────────────────────────────────────────────────────┘
```

| ID | Rule |
|---|---|
| UI-D1 | One top bar across the window, of one height on every tab. Left: **Settings** (◧, pressed while the settings panel shows), **File**, **Edit**, a separator, the maze's name and the Build, Solve, Snake and Mouse tabs as a segmented control. Right, from the edge inward: **More** (⋯: Shortcuts, Language), **Focus** (⤢, [section 2.5](#25-focus)), **Fit** with a ▼ in one frame (Fit the maze to the window; Fill the canvas, off with its reason where it cannot help), **View** (pressed while the view's settings show), **Maze code**, then the tool groups (ends, then drawing tools on Build). The name (`Untitled` or the file's) has a place 72 to 180 wide, cut to fit, with a dot while unsaved; hovering it shows it whole, with the full path. |
| UI-D2 | Where the bar lacks room its parts stand 4 apart instead of 6 if that shows more, and it folds one step at a time, in this order, until everything fits: the name shortens; the drawing tools fold behind one ▼ button; Maze code moves to More; File and Edit become one **Menu**; Menu, View and Fit become icons, and the name moves into Menu; Start and Goal join the ▼; Fit and its list move to More; Focus and then View follow them; the tabs become one button that lists them, and Menu joins More. The step is the same on every tab, so only the tools change from tab to tab. On Snake the food buttons stand in the tools' place ([5.2a](#52a-snake-tab)); on Mouse it is empty. |
| UI-D3 | One settings panel at the left, 220 wide to start, scrolling. It shows one page at a time: the open tab's settings, the view's ([5.3](#53-view-settings)) or, while the recorder is on, the video's. **Settings** or `B` closes it, whatever it shows, and opens it at the tab's page. **View** or `V` opens the view's page, and then goes back to the tab's; so does choosing a tab, which leaves a closed panel closed. Dragging its edge resizes or closes it. It is open at first launch, and the app remembers whether it was open, and at the tab's or the view's page. |
| UI-D4 | From 1600 wide the view's settings have a panel of their own at the right, 240 wide, which **View**, `V` or dragging its edge opens and closes, apart from the one at the left. It starts closed and is remembered. A view page open at the left moves there when the window grows to 1600. |
| UI-D5 | One bottom bar across the window under every panel, as tall as the top bar whatever it holds: the tab's main buttons, as wide together on every tab as the tab that needs most (at most 204), playback, the status, then the recorder at the right end, with a hairline between each two. |
| UI-D6 | The canvas takes everything left. |
| UI-D7 | Where the bar lacks room the status gives way first, down to 170 wide, or 120 while recording, and what the main buttons leave of 204. After that, one step at a time: the speed slider shortens from 100 to 60; Stop and Abort of a recording keep only their symbols; the slider loses its value; the main buttons and playback share one place. That place holds playback during a run, and otherwise the main buttons with **Reset**. Last, the slider goes. |

### 2.3 Portrait (phone or tablet upright)

```
┌─────────────────────────────┐
│ ☰      [●Start ●Goal][▼]  ⛶ │  top bar
├─────────────────────────────┤
│                             │
│           canvas            │  the maze, whole above the settings
│                             │
├────────────  ━━  ───────────┤
│ [Build settings|View]     ✕ │  settings: 45% of the canvas, or 90%
│ (scrolls)                   │
├─────────────────────────────┤
│ Hexagon 53 × 29 · … +4  31% │  bottom bar: status
│ [Build|Solve|Snake|Mouse]   │  tabs
│ ⚙ [ Generate ][ Watch ] ⟲ ● │  buttons, or during a run:
│ ⚙  ⏸  ⏮  ⏭  ⟲  ──●── 100  ● │  playback
└─────────────────────────────┘
```

| ID | Rule |
|---|---|
| UI-M1 | Top bar: **Menu**, the tools, **Fit** and **Focus**, at the height and in the folding order of [UI-D1 and UI-D2](#22-desktop). Menu holds the title, File, Edit, View settings, Shortcuts and Language, and Fit's list once it folds. |
| UI-M2 | Folded drawing tools show the one in hand, or the last used, beside a painted ▼ button listing the others in a pop-up. |
| UI-M3 | The bottom bar's last row has **Settings** at its left end, as a symbol where its name does not fit, and the record dot at its right end. Between them are the tab's main buttons and playback where both fit, as on a tablet. Otherwise they are the main buttons with **Reset**, or during a run playback with the speed. While recording, Pause, Stop, Abort and the time take playback's place. The rows and what stands at their ends never move, so a run changes no size. |
| UI-M4 | The status has a row of its own, 24 tall, at the top of the bottom bar. |
| UI-M5 | The Build, Solve, Snake and Mouse tabs fill a row of their own. From 600 wide they share the row of the buttons, where all that a tab puts there fits. |
| UI-M6 | Settings start closed, and open over the canvas from the bottom, half open each time: 45% of its height, or 240 where that is more (at most 55%), so that Build's four main settings show at 360 × 640; with no veil. A fitted maze is fitted into the canvas above them, and can be picked, drawn on and watched there; one that was moved or zoomed stays where it is. The canvas itself keeps its size, for **Fill** and for recordings. |
| UI-M7 | The maze has at least 80% of the window at 390 × 844 and 75% at 360 × 640 while the settings are closed. |
| UI-M8 | The head of the settings has a grip, their pages as one segmented control (the tab's settings, **View** and, while the recorder is on, **Video**) and ✕. A tap on the grip changes between half and 90% of the canvas; a pull anywhere on the head, of 24 or more, goes on to the next height that way, or closes them. At 90% a veil of up to 90-alpha black lies over the rest. |
| UI-M9 | ✕, **Settings**, `B`, `Esc`, the browser's Back, a pull down, a tap on the veil, and starting a run, the snake or the mouse close them. Back then stays on the page, and closing them another way leaves nothing behind in the browser's history. |
| UI-M10 | The contents of the settings are at most 520 wide, in the middle. |

### 2.4 Low (phone on its side)

```
┌──────────────────────────────────────────────────────────────┐
│ ◧ ☰ [Build|Solve|…]            [●Start ●Goal][●Wall ▼] 👁 ⛶ ⋯│  top bar
├──────────────────┬───────────────────────────────────────────┤
│ settings (over   ┊                                           │
│ the canvas,      ┊              canvas                       │
│ scrolls)         ┊                                           │
├──────────────────┴───────────────────────────────────────────┤
│ [Generate][Watch] │ ⏸ ⏮ ⏭ ⟲ ──●── │ Hexagon 23 × 47 … +4 │ ● │  bottom bar
└──────────────────────────────────────────────────────────────┘
```

| ID | Rule |
|---|---|
| UI-L4 | The two bars are Desktop's and give way in the same order ([UI-D2 and UI-D7](#22-desktop)). |
| UI-L5 | The settings panel, with Desktop's pages, buttons and keys, slides over the canvas from the left, between the bars: 280 wide, and at most 70% of the window. It starts closed, and the canvas keeps its size. The maze beside it keeps its colours, so a theme shows true as it is picked. A click or drag on that maze closes the panel and does nothing else; so do `Esc`, and starting a run, the snake or the mouse. |
| UI-L6 | At 844 × 390 the maze has at least 75% of the window while the settings are closed. |

### 2.5 Focus

| ID | Rule |
|---|---|
| UI-F1 | **Focus** hides the top bar, every settings panel and, in Portrait, the tabs and **Settings**. The bottom bar stays, one row high (in Portrait with the status above it), and ends with a button that leaves Focus. It keeps the main buttons, playback, the status and the recorder. |
| UI-F2 | `Shift+B` and the button enter and leave Focus in every layout, also while playing. `Esc` leaves it when nothing else takes the key: the list of statistics, a game and a snake's food come first. |
| UI-F3 | Leaving brings back the same panels, zoom and pan. `B` and `V` leave Focus with the settings they name open. |
| UI-F4 | Focus can be neither entered nor left while recording. A recording started in Focus has its larger canvas, and turning the recorder on there opens nothing. |
| UI-F5 | In a browser, entering Focus asks for the full screen, and leaving gives it back. Leaving the full screen leaves Focus, except while recording. A browser that has none to give, or refuses, changes nothing else. |
| UI-F6 | The maze has at least 95% of a window of 1200 × 800, 91% at 390 × 844 and 88% at 844 × 390. |

## 3. Design tokens

### 3.1 Colour

All colours come from the theme (`ColorScheme`). `bg` is the maze background. Every token but accent and ink
takes the hue of `bg` at chroma ≤ 0.02; L is OKLab lightness, ratios are WCAG contrast (`src/gui/look.rs`).

| Token | Dark theme | Light theme | Used for |
|---|---|---|---|
| accent | hue of start and goal mixed, chroma ≤ 0.17, lightened until 3:1 on bar, panel and surface | same, darkened | the next thing to do, outlines of chosen widgets, selection, links, cursor, hover outline |
| ink | black or white, whichever stands further from the accent (≥ 4.5:1) | same | text on accent fills |
| tint | panel a quarter of the way to accent | same | chosen tab, tool, mode and toggle |
| bar | bg | bg | bars |
| panel | bg L + 0.03, held to L 0.19–0.25 | bg L + 0.02, held to L 0.84–0.88 | settings |
| sunken | 1.1:1 darker than panel | 1.1:1 lighter than panel | text fields, segment frames |
| surface | 1.3:1 lighter than panel | 1.3:1 lighter than panel | buttons, pickers at rest |
| hover | 1.1:1 lighter than surface | 1.1:1 darker than surface | widget under the pointer |
| pressed | 1.2:1 lighter than surface | 1.2:1 darker than surface | widget being pressed |
| elevated | 1.15:1 lighter than panel | 1.15:1 lighter than panel | menus, pop-ups, windows |
| border | 1.8:1 lighter than panel | 1.8:1 darker than panel | panel edges, separators, resting outlines |
| border strong | 3:1 lighter than panel | 3:1 darker than panel | windows, open widgets |
| text | L 0.88 | L 0.22 | widget text |
| muted | L 0.66 | L 0.42 | hints, small names, disabled icons |
| label | text 40% toward muted | same | plain labels |

| ID | Rule |
|---|---|
| UI-C1 | A light theme (`is_light`) switches egui to its light visuals and the light column above. |
| UI-C2 | In every shipped scheme, text keeps 9:1 on bar, panel, sunken, surface and elevated and 7:1 on hover, pressed and tint; muted text 4.5:1 on bar and panel; the accent 3:1 on bar, panel and surface; the border 1.7:1 on the bar. |
| UI-C3 | Hovered widgets get a 1-point outline in accent at 70%, or full accent where 70% falls under 3:1 on the panel; pressed ones 1.5 points of accent. |
| UI-C4 | The recording border is drawn from the theme so it shows on the panel; dim while armed, solid while recording. |

### 3.2 Type

| Style | Size | Use |
|---|---|---|
| Small | 11 | sub-headings (`Around the newest cell`), mode summaries |
| Heading of a group | 12, strong | `Theme`, `Routes and loops` and what has changed there |
| Body, Button | 13.5 | everything else |
| Monospace | 12.5 | maze code, numbers in tables, statistics and boxes |
| Heading | 18 | window titles |

### 3.3 Spacing and size

Two sets of sizes, for a mouse and for fingers ([UI-T4](#73-touch)).

| Token | Mouse | Touch |
|---|---|---|
| top bar and bottom bar, tall | 40 | 46 |
| item spacing | 6 × 4 | 8 × 8 |
| button padding | 8 × 3 | 10 × 5 |
| room on each side of a tab's name | 7 | 8 |
| room on each side of a tool's dot and name | 6 | 6 |
| control height: buttons, fields, tools, segmented choices, phone playback row | 24 | 36 |
| main (action) buttons, tall | 32, in the bottom bar 30 | 44, in the bottom bar 42 |
| other buttons of the side panel, tall | 28 | 36 |
| icon buttons | 30 × 24 | 36 × 36 |
| checkbox | 14 | 24 |
| slider handle, across | 19 | 29 |
| the chosen theme's strip in a closed heading, tall | 12 | 24 |
| start-grid cell, at least | – | 12 |
| window margin | 8 | 12 |

| Token | Value |
|---|---|
| rounding: widgets / buttons / pop-ups and windows | 8 / 11 / 12 |
| between groups of settings | 8 |
| settings slide in and out, and to another height | 0.15 s; at once with reduced motion, while they are pulled, and for a recording or a picture |
| menu margin | 6 |
| slider rail | 6, circular handle |
| window shadow | offset 0,10, blur 28, black at 140 (dark) or 40 (light) alpha |
| pop-up shadow | offset 0,6, blur 18, same colour |
| tool buttons | colour dot radius 4.5 |
| segmented control | choices up to 76 wide, 2 apart, 2 padding; equally wide only while the longest name keeps 8 more |
| main (action) buttons | 6 apart; equal shares of the row, or, where a name needs more, each its name's width and an equal share of what is left |
| bar buttons | at least 24 wide |
| Portrait's status row | 24 tall |
| icon buttons | icon in a square 0.64 × height across |

## 4. Components

| ID | Component | Look and behaviour |
|---|---|---|
| UI-K1 | **Bar button** | Button in the top bar at global style, at least 24 wide: its name, or an icon with the name as tooltip where the bar is short; pressed state for toggles (View). |
| UI-K2 | **Bar menu** | A bar button that opens a pop-up menu 4 below it; hovering another bar menu while one is open switches to it. |
| UI-K3 | **Button** | One of three ranks. Plain: surface. Chosen (tabs, tools, modes, View, Settings, the settings button, recording on): tint, a 1-point accent outline and text at its strongest. Main (Generate, Solve, Start, and Stop while playing): filled with accent, ink text, one on screen at a time. Disabled ones rest like the plain ones, never as a faded chosen one. |
| UI-K4 | **Segmented control** | Choices in a sunken frame; the chosen one tinted. Equal widths up to 76 when all names fit with room to spare, otherwise each as wide as its name, sharing what is left, never wider than the space. A choice that cannot be taken now has a flat grey plate and faded text, with the reason as tooltip. Used for tabs, effect modes, heatmap, app icon, and a video's area and frame rate. |
| UI-K6 | **Tool button** | Colour dot (theme colour of what it picks or paints; an empty ring for Erase) then the name. Chosen: tinted. Tooltip gives the key. Tools group in segment frames: ends, drawing. |
| UI-K7 | **Folded tools** | One tool button plus a ▼ button painted as a triangle; the pop-up lists every tool folded into it; picking one makes it the shown tool. |
| UI-K8 | **Icon button** | Painted icon (Play, Pause, Back, Step, Reset, More, and Menu, View and Fit in a short top bar) in the widget's text colour, muted when disabled. |
| UI-K9 | **Record button** | A red dot in a toggle: grey when off, red when on, pulsing (radius 3.5–5, every 0.6 s) while recording. Desktop: dot then `Record`; phones: the dot centred in a square icon button. |
| UI-K10 | **Video chip** (Desktop, Low) | Selectable button naming size and frame (`1080p · Area`); chosen while the video page shows; hidden while recording. |
| UI-K11 | **Checkbox** | Standard; a tri-state **All** shows a dash when some but not all it controls are on. |
| UI-K12 | **Slider** | Trailing fill in accent, filling its column up to its value box at the right; the boxes of a page are as wide as `100%`. |
| UI-K13 | **Picker** | Combo box filling its column, its value cut short where it must be and then whole in the tooltip; long lists grouped under small headings, impossible choices greyed with the reason as tooltip; shape lists show a 28-point picture per choice; lists scroll at 400 tall. |
| UI-K14 | **Collapsing section** | Header without a frame and no indent line. Build's groups each start with a hairline, an arrow and the title, then what is not as usual in them and applies to the grid, as in `Routes and loops · Extra loops 5, Braid 20%`, cut short to fit. A changed group starts open, the others closed; once clicked, or changed inside, it stays as left. Open and changed, it ends with a small **Defaults** link at the right. |
| UI-K14a | **Setting** (Build, Solve, Snake, Mouse, View, Play) | Its name at the left, its control in one column from 42% of the page's width, at most 130 in, to the right edge. Where a control needs more, its row's column starts further left, as far as the name lets it; where that is not enough, the name goes above. |
| UI-K15 | **Theme card** | Per theme: a small hexagon maze part way through a search, painted by the canvas in the theme's colours, its picture 8 by 5 with corners rounded by 6; below it the name, small. As many in a row as fit at 92 wide or more: two in a docked panel, three on a phone. The chosen card has a 2-point outline in accent and a strong name. Cards sit in category groups (Custom, Night, Single Hue, High Contrast, E Ink, Light; empty ones hidden), headed "Group · count", one open at a time or none; they scroll with the page. The chosen theme's group opens with the section and on a theme change. A closed group holding the chosen theme, and the closed section, show its open, wall, start, goal, route and visited colours in a strip 64 wide, and its name. Names and group headings come from the language files. |
| UI-K16 | **Settings overlay** (Portrait) | Area over the lower part of the canvas, panel fill, border outline, upper corners rounded by 12, 8 margin at the sides, scroll under its head; grip 36 × 4 in a strip 16 tall. Never shows while the view is locked. |
| UI-K17 | **Window** | Floating, titled, closable, not collapsible; 340 wide (Colours 480); resizable unless it fits its content. Library, Save, Presets, Statistics, Shortcuts, Colours. |
| UI-K18 | **Modal** | Dims the window; used for discard changes, maze code and abort recording. `Esc` or a click outside answers the safe way. |
| UI-K19 | **Status piece** | `name value`, weak name; pieces separated by ` · `, the maze zone from the run zone by a wider separator, the pointer zone at the right end. Each has a hover text saying what it is. |

## 5. Regions

### 5.1 Build tab

Shapes, generators, solvers and heuristics show as titles: the id's words capitalised and spaced, acronyms upper case
(`a-star` → **A Star**, `bidirectional-bfs` → **Bidirectional BFS**, `octagon-square` → **Octagon Square**); a solver with a heuristic reads
**A Star (Manhattan)**. Maze codes, presets and file names keep the ids.

On top, without a heading: **Shape** (picker with pictures, grouped as Regular, Bricks and weaves, Tilings, Pentagons and duals, Round and
irregular; under it Layout seed for `voronoi`) · **Size**, rows × columns, then **Fill** · **Method** (grouped picker: Carving, Guided, Walks, Rooms: square, Cellular: square, Labyrinths; under it, when the method takes them, Heuristic, Jumble, Weighting and its mix) · **Difficulty**: Any, Easy, Medium, Hard, Expert, off while Keep is ticked. These four show without scrolling at 1200 × 800 and in half-open settings.

Then the groups, folded until something in them has changed: **Wrap, floors, symmetry** (**Wrap**: None, Cylinder, Torus, enabled for square, hexagon and triangle · **Floors** 1–8, enabled for flat square and hexagon grids, and **Stairs per floor** 1–20 when more than one · **Symmetry**: None, Mirrored, Half turn, enabled for whole, flat grids of one floor without weave; what the shape cannot do is greyed with the reason) · **Seed** (the number, with **Keep**; it counts as changed while kept) · **Routes and loops** (Alternate routes, Extra loops, Braid, Sparse, Weave, enabled for flat square and hexagon grids) · **Ground** (Terrain,
Outline: picker Picture, Heart, Star, Circle, Text, with a letters field under Text; for Picture, **Choose…** opens a PNG file dialog, then **Remove** and the file name, cut short to fit) · a note on where the maze will start and end.
Main buttons: **Generate**, **Watch**.

### 5.2 Solve tab

Solver (grouped picker), Heuristic and Weight when the solver takes them · each compared solver, as **Solver 2** and on, with ✕ beside it and its Heuristic below · **+ Compare another** (up to nine solvers)
· **Paths** (Show every path, Path limit) · results table (Path, Visited, time, a column per compared solver,
`…` while a watched run has not ended) · **More statistics** · Overlay picker when comparing. Main buttons:
**Solve**, **Watch**, **Play**, one row of equal thirds. While playing, a play panel (Time, Moves, Shortest, Hints,
Score, Best, Fog, Keep changing with its rate) stands in for the form and the row is **Hint**, **Again**, **Stop**. Either way the row is one line,
so the maze keeps its size from tab to tab.

### 5.2a Snake tab

Solver (grouped picker), Heuristic under it when the solver takes one · **Show the next path**, **Show all
paths** · **Longest** (3–200) · **Keep dropping food**, with **Seconds** and **Up to** · **Keep changing** with its rate, as in
Play · Food, Eaten, Steps, Length,
and how many foods are out of reach. Main buttons: **Start**, **Stop**, half each; Start is off while the snake runs,
Stop until it does. The top bar holds **Clear food** and **Random food** in place of the tools; Random
food is off after Stop. View offers no Cell transitions, Pop, Flow or heatmap here. On the canvas the snake is one rounded body
that glides between cells, its head a little wider with eyes and in its own colour, the body fading and thinning evenly
from the body colour behind the head to the tail colour at the tip; food is round pieces with a shine. All of it lies
inside an outline of one or two lines, chosen per theme so that the edge keeps 3:1 against every ground of the tab. A
head whose way is not known shows a dot in place of eyes. By the physical pixels a cell takes: from 24 every detail,
from 12 larger eyes, from 6 a head with an open mouth and no shine, below that a ring with a point where the head is
and a line for the body.

### 5.2b Mouse tab

What the mouse does, in a sentence · the maze's size in rooms, or why the mouse cannot run it · in one row,
wrapping: a contest maze's size (16 × 16 or 32 × 32), **New** to make one, **Open map…** (not in a browser) · **Explore with**, a list of six: **Auto**
first and chosen at the start, then five named as on Solve, each with a tooltip · what the mouse is doing, or how it
ended · rooms visited, and moves and turns of Exploring, Going back and Speed run, with **Shortest** below once it has
finished · **Maze** | **Text**, segmented, off while recording · **Only what the mouse knows**, **Best route so far** · **Contest rules**: how many the maze keeps; folded,
each with a tick · **Maps** (not in a browser): **Folder**, a button with the folder's name that opens a folder picker,
**Filter by name**, a list that scrolls.

Main buttons: **Start**, **Stop**, half each, enabled as on Snake. The tools' place in the top bar is empty, a click on the maze
does nothing, and View offers what it does on Snake. The tab opens whatever the maze, except while a build is
watched; until there is a maze the mouse can run, the canvas is blank, and **Fit** and **PNG of the view** are off. The start and goal rooms are coloured in place of the pins. The mouse is drawn from above in its coat, accent
and tail colours, a little larger than a cell, gliding through the openings and turning on the spot. Its outline and the
sizes follow the snake's rules, on the map's text too: below 12 pixels a cell it loses eyes, nose and ear insets, and
below 6 it is a ring with a point the way it looks.

In **Text**, each cell holds its piece of the map in the monospace font, a character half a cell wide, on the background
colour. The text takes the colour of walls or of passages, whichever stands out more from the background. Start, goal and
route keep their colours; rooms visited and sides not seen are tinted. Text is not drawn on sides not seen. Below 4
points a character, walls are lines a point thick. **Perimeter**, **Thin walls**, **Walls only** and the thickness are
off, saying why.

| Ending | Text |
|---|---|
| After the speed run | Finished |
| Every room it can reach is seen, no goal among them | No way to the goal |
| A wall follower is back where it was, facing the same way | Going round in circles |
| `random-mouse` is out of patience | Gave up after N moves |
| **Stop** | Stopped |

### 5.3 View settings

Theme · Effects · Floors (on a maze of floors: All floors or Floor 1…N; `Page Up`/`Page Down`) · Walls (Perimeter, Thin walls, Walls only, then Seam marks on its own row, enabled only on a wrapped grid, then Thickness) · Heatmap (Off, Order, Distance) · App icon (Follows the maze, Fixed; not on Wayland). Thin walls and Walls only exclude each other. A blank grid in Walls only shows faint unit outlines until it is generated or edited.

Effects, top to bottom:

1. Mode: **None · Calm · All · Custom** (segmented).
2. The mode's one-line summary, small and muted.
3. **Strength** slider (0.5–2.0), disabled in None. For Cell transitions it scales the fade time set by playback speed.
4. One grid, two per row: a tri-state **All**, then the effects the tab lists. Solve: Torch, Ripple, Trail,
   Cell transitions, Pop, Reveal, Flow, Frontier, Backtrack, Beacon (six rows). Build: Torch, Ripple, Trail,
   Cell transitions, Pop, Flow, Backtrack (four rows). Snake: Torch, Ripple, Trail (two rows). Mouse: Torch, Ripple, Trail, Reveal (three rows). A disabled toggle's tooltip says why.

| ID | Rule |
|---|---|
| UI-E1 | Every effect control the tab lists shows; the mode only enables or disables it. A disabled control is off. The Build tab omits Reveal, Frontier and Beacon, which keep their state. While race lanes show, Frontier and Flow are greyed out. Mouse's Reveal is a setting of its own. |
| UI-E2 | None disables all. Calm enables Torch, Trail, Cell transitions, Reveal, Frontier, Backtrack and Beacon (held still) and turns them on. All enables every control and turns each on. Custom enables every control and keeps it as it was. |
| UI-E3 | Changing any effect control by hand in None, Calm or All switches to Custom, keeping the controls as they are. Strength does not. |
| UI-E4 | **All**, first in the grid, switches only the enabled ones the tab lists; its tick and dash count only those; it is disabled when none are. |
| UI-E5 | A preset opens in Calm if saved in Calm, None with nothing on, All when it matches All, Custom otherwise. Effects are off at each launch; the mode starts at Calm, still all off, where the browser asks for reduced motion. |

### 5.4 Canvas

| ID | Rule |
|---|---|
| UI-V1 | With no maze, the canvas is the theme's background with `No maze yet.` centred. |
| UI-V2 | Start and goal show as pins; a newly placed one rings out once. |
| UI-V3 | A race shows lanes in a grid shaped to make each maze largest, each titled 24 tall; an overlay shows one maze with a legend. |
| UI-V4 | While the recorder is on, Fit leaves the video's margin, and a border marks the recorded area. |
| UI-V5 | Effects run as in [FR-PLY-2 to FR-PLY-9](requirements.md); they come in over 0.2 s and fade out over 1 s. |
| UI-V6 | On a wrapped grid, each passage across a joined edge shows a short bar across the edge on both sides, half in and half out, in a colour of its own; hues are spread so neighbouring passages differ. The snake crosses over them. Hidden with **Seam marks** off. |

### 5.5 Playback and status

| ID | Rule |
|---|---|
| UI-B1 | Playback: Pause/Resume, Back, Step and Reset as icons, then the speed slider with its value (1–20,000 steps per second, logarithmic). A race has only Pause and Reset. |
| UI-B2 | The recorder: a record dot, which stays put as the rest comes and goes; except in Portrait a video chip while it is on; while recording Stop, Abort and the time. |
| UI-B3 | Every playback button's tooltip names its key. Disabled ones say why. |
| UI-B4 | The status says one thing at a time: an error, in the error colour; then, for 4 s, why `F` did nothing or how to fill the canvas, the latter once per run of the app, when the settings close on a canvas more than 15% empty where **Fill** is on; then, unless the pointer is on a cell, a notice, why a tapped control is off (touch), a run's new message for 8 s, or a new hint for 4 s; otherwise its pieces. A message's time stands still while something else shows. |
| UI-B5 | Once a made maze has both ends, the status shows **difficulty** as level and score, such as `Hard 55`. |
| UI-B6 | The pieces give way by rank, the least useful first, and a count such as `+4` says how many are left out. The size stays to the last. |
| UI-B7 | The status is a button. A click, a tap or `Enter` opens a list just above it: what is being said and the hint, whole, then every piece with its name, by maze, run and pointer. It follows a run, its values can be selected and copied, and it scrolls in a window too low for it. `Esc`, a second click or a click elsewhere closes it; that `Esc` does nothing else. |

## 6. Windows, menus and pop-ups

| ID | Rule |
|---|---|
| UI-W1 | File: Open… (desktop app only), Library…, Save, Save as…, Export ▸ (SVG, PNG, GIF of the solve or race, GIF of the generation, Printable sheet…, Record watched runs), Presets…. Edit: Undo, Redo, Maze code…, Clear start and goal. The maze code box has **Copy**, **Copy link** (the maze with the chosen solver and theme) and **Close**, and **Update** while the code is edited. |
| UI-W2 | Disabled controls and menu items say why on hover; on a phone, a tap on one shows the reason in the status for a few seconds. |
| UI-W3 | Shortcuts lists the keys of [the guide](../reference/gui.md#shortcuts). |
| UI-W4 | Only one window shows at a time; a modal blocks the rest of the window. |
| UI-W5 | Pop-ups (pickers, menus) draw above every panel and the settings overlay. |
| UI-W6 | Printable sheet: **Mazes**, with a line saying whether the shown maze or new ones print; **Paper**; **A page**; **Solution pages**, greyed out for a shown maze without ends; the number of pages; **Save PDF**, greyed out with the reason while nothing can print or a PDF is being written. |

Planned for phones (not built): windows as bottom sheets with **Done**, the menu as one list, pickers as sheets of
44-point rows, and a gestures page in place of Shortcuts. (Reasons for off controls show on a tap instead of a long-press
tooltip; see UI-W2.) See the plan kept outside the repository.

## 7. Interaction

### 7.1 Pointer

| ID | Rule |
|---|---|
| UI-I1 | Click picks or paints a cell; a click in a gap picks the nearest cell. |
| UI-I2 | With Start or Goal, a drag pans; with a drawing tool, a drag paints and the right or middle button pans. Strokes sample every 3 points so fast drags leave no gaps. |
| UI-I3 | Scroll or pinch zooms about the pointer; Fit or `0` fits again and the view follows the window until moved. **Fill the canvas** or `F` on Build changes the maze's rows and columns instead (FR-GEN-1); on one that fills already it only fits. The zoom shown is 100% when a typical cell is 14.8 points across, for every shape. |

### 7.2 Keyboard

Keys as in [the guide](../reference/gui.md#shortcuts). Shortcuts are ignored while a text box has focus. While playing, the
arrows, `W` `A` `S` `D`, `H`, `F`, `C`, `N` and `Esc` belong to the game and every other shortcut waits; a click or tap on
the canvas steps instead of using the tool. In a browser
`Ctrl`/`Cmd`+`R` reloads the page, so `R` stops a recording there. On Snake, `F` drops random food, `Esc` clears
food and `C` turns **Keep changing** on and off; `Space`, `.`, `,` and `R` work the snake, and on Mouse the mouse;
there `T` switches between **Maze** and **Text**.

### 7.3 Touch

| ID | Rule |
|---|---|
| UI-T1 | One finger acts as the pointer: tap picks, drag paints or pans as the tool says. |
| UI-T2 | Two fingers pan and pinch about their centre, whatever the tool, and never paint or pick. |
| UI-T3 | A stroke that becomes a pinch when the second finger lands is taken back, leaving nothing to undo. |
| UI-T4 | Controls take the touch sizes of [section 3.3](#33-spacing-and-size) in any layout: from the start in a browser whose main pointer is a finger, else from the first touch. They keep them until the app closes. |
| UI-T5 | The change waits for the finger to lift, so nothing moves under it, and for a recording to end. |
| UI-T6 | On a touch screen everything to tap is at least 24 × 24, and buttons, fields and sliders at least 36 tall. Only the edges that resize a panel are narrower, and Portrait's status, which holds nothing a run needs, is 24 tall. |
| UI-T7 | In a browser the window reaches under a notch and a home bar. There it has only the bars' colour, or that of the settings that slide in from the left, and its layout goes by the size that is left. |

## 8. States

| State | What changes |
|---|---|
| Running | Pause enabled; Step and Back disabled; settings over the canvas close on start. On Build, a watched build disables the form, **Generate**, presets and the drawing tools, and the status reads "Locked while the build is watched: press Reset or let it finish". |
| Paused | Build stays locked as when running. Step and Back enabled (only here, in every mode, Snake and Mouse included); the run and trail hold. Ripples, Pop and fades finish; for 12 s the newest cell keeps pulsing (a ripple and a pop every 1 s, the torch breathing), then settles; Flow and Beacon go on. Frames stop once nothing moves. |
| Finished | Effects fade over 1 s; a build's colours cross-fade to the maze's; Flow runs start to goal at the run's speed while the route shows, after Ripple's burst from the goal. |
| Recorder armed | Border dim, under any settings over the canvas; the chip shows, except in Portrait and Focus; except in Low and Focus the settings open at the video's page. |
| Lead-in | `Starting in N`; Pause and Step disabled; run held. |
| Recording | Border solid, dot pulsing; Stop, Abort and `REC m:ss` shown; Fit, View, the settings panel and its size locked. Portrait's row drops Back, Step, Reset and speed. |
| Finishing | `Finishing the video…`; recorder settings and toggle disabled. |
| Race | Lanes; Pause and Reset; speed. |

## 9. Recording

| ID | Rule |
|---|---|
| UI-R1 | Turning the recorder on opens the settings at the video's page. In Low, where they would hide much of the maze, and in Focus, nothing opens. Over the canvas they leave its size alone. |
| UI-R2 | The canvas rectangle while recording equals the one just before Watch: the bars never change height, and from the click on the settings panel keeps its width. The first picture frames the maze as every later one does. |
| UI-R3 | While recording, the settings panel stays open or closed as it was, and its buttons and keys are off, saying why. Nothing opens over the canvas: the settings and the list of statistics are locked, and close as the recording starts. |
| UI-R4 | A bottom bar's row is always as tall as a main button, so swapping what it holds never moves the canvas. |
| UI-R5 | A chip beside the record button names the video's size and frame, such as `1080p · 9:16`, while the recorder is on and not at work. It opens and closes the video's page, which has **Done** at the top right. In Portrait there is no chip: the video's page is one of the settings' pages ([UI-M8](#23-portrait-phone-or-tablet-upright)). Nor is there one in Focus. |
| UI-R6 | **PNG of the view** leaves out whatever lies over the canvas: the list of statistics closes, and the settings hide for the frames in which the picture is taken, then show again. |

## 10. Accessibility

| ID | Rule |
|---|---|
| UI-A1 | Text and muted text keep their contrast on every bundled theme, light and dark. |
| UI-A2 | `safe-night` keeps route and ends apart for red-green colour blindness ([NFR-5](requirements.md)). |
| UI-A3 | Every control has a tooltip; disabled ones say why. |
| UI-A4 | Labels use only glyphs the bundled fonts draw; a test checks the phone labels. |

## 11. Persistence

Kept between launches: window size, library folder, theme, whether the settings panel is open and at which page, whether the view's own panel and the Theme section are open,
whether the app's icon follows the maze, and the video settings. Not kept: effects and Focus (off at launch), settings open over the canvas (closed at launch), the
tool in hand, a theme that came with a link.

## 12. Checks

| Rule | Check |
|---|---|
| UI-P1, UI-P4 | `frames/room.rs`: at thirteen window sizes from 568 × 320 to 1920 × 1080, with a mouse or a finger, with the settings open and closed and in Focus, on every tab and in every language, the maze keeps its share of the window and no control is cut off |
| UI-D1, UI-D2, UI-M1, UI-L4 | `frames/bars.rs`: from 340 to 1600 wide, with a mouse or a finger, in every language, the top bar is one row of one height on every tab, nothing in it overlaps and only the tools change; its parts fold in order; what folds is under **More**; the name moves no tab |
| UI-L1, UI-M5 | `frames/phone.rs`: a phone's settings start closed and leave the canvas its size, and its tabs fill a row |
| UI-M7, UI-F6 | `frames/room.rs`: the least share of each window |
| UI-M6, UI-M8, UI-M9 | `frames/sheet.rs`: a tap and a pull change the height or close the settings, also from their pages; `Esc`, ✕ and the veil close them; half open, the maze and a race are whole above them, take taps and show a theme undimmed; a moved maze stays, and **Fill** uses the whole canvas. `back.rs`: what the browser's Back does. Manual: Back in a browser |
| UI-D3, UI-D4, UI-L5, UI-R1, UI-R3, UI-R5, UI-R6 | `frames/panel.rs`: keys, buttons and tabs open, swap and close the panel; its state is remembered, and older settings files open it; there are two panels from 1600 wide; every page opens from the controls of eleven window sizes; a click beside a panel over the maze only closes it; a run closes it, a recording holds it and a picture leaves it out |
| UI-F1–F5 | `frames/focus.rs`: at eight window sizes the key, the button and `Esc` bring back the same panels, zoom and pan; `Esc` does its other work first; a recording starts in Focus and holds it. `frames/bottom.rs`: its bar fits from 360 to 1540 wide, whatever goes on. `full_screen.rs`: when the browser is asked, and what its answers do. Manual: the full screen in a browser |
| UI-I3 (Fill) | `frames/fill.rs`: with the settings hidden, one key or two clicks fill the canvas at five window sizes, for a blank grid and a made maze; hand drawing is asked about; off with its reason elsewhere and while recording; the tip shows once and names a button that is there |
| UI-M6, UI-R1 | `frames/phone.rs`: the video settings open over the maze; a dropdown keeps the settings open |
| UI-T1 | `frames/phone.rs`: a tap picks the cell under it |
| UI-T2, UI-T3 | `frames/phone.rs`: two fingers pinch without painting; a stroke that becomes a pinch is taken back |
| UI-T4, UI-T5 | `frames/phone.rs`: a tablet takes the touch sizes after its first tap and a narrow window with a mouse does not; they wait for the finger and for a recording |
| UI-T6 | `frames/room.rs`: every control is large enough for what moves the pointer |
| UI-E1–E4 | `lighting.rs` and `frames/phone.rs`: each mode opens as itself; a change by hand makes Custom |
| UI-K15 | `frames/fields.rs`: cards fill their rows and a click picks one. `canvas/sample.rs`: the sample shows a search, a route and both ends, and is drawn again only when its theme or size changes |
| UI-T7 | `frames/safe.rs`: with a notch and a home bar, on every tab, with each settings page and in Focus, no text, control or maze lies under them, and the edges have the colour beside them |
| UI-A4 | `frames/phone.rs`: a phone's labels are in the bundled fonts |
| UI-C2, UI-K3 | `look.rs`: panel text is readable and widgets stand out in every theme; a main button takes the accent with readable text. `frames/bottom.rs`: on every tab, idle, running, racing, playing and recording, at most one button is filled with it |
| Settings slide | `frames/sheet.rs`: they slide to their height and out, and are there at once with reduced motion |
| Density | `look.rs`: a mouse gets tight rows and fingers get room; `frames/room.rs`: with a mouse, every button, field and slider is at least 24 tall |
| UI-D5, UI-D7, UI-L4, UI-M3, UI-M4, UI-M5, UI-B1, UI-R4 | `frames/bottom.rs`: from 360 to 1540 wide, with a mouse or a finger, in every language, on every tab, idle, running, racing, playing and recording, the bottom bar is one line, or Portrait's rows, of one height, nothing in it overlaps and the buttons a run needs are there; playback starts at one place on every tab |
| UI-B4, UI-B6, UI-B7, UI-R3 | `frames/bottom.rs`: errors, messages, hints and pieces take turns; the count and the list agree; the list opens by mouse, touch and keyboard, follows a run and closes for a recording and a picture |
| UI-R2 | `frames/bars.rs`: from 700 to 1400 wide and on phones, with a mouse or a finger, in every language, a recorded build, solve, race, snake and mouse keep the canvas they started from, and the recorded area too, from the first picture on. Manual: record a run on a phone-size window and compare the frame |
| UI-V6 | `geometry/centres.rs`: two bars per crossing passage, each tip in no cell; `svg.rs` and `raster.rs`: exports draw them in the pair's colour, and not when hidden |
