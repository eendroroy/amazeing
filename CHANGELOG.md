# Changelog

What changed in each version of Amazeing, newest first.

## Unreleased

### Added

- **Focus**: press `Shift+B`, or the two arrows in the top bar, and everything but the maze and one bar goes away. The
  maze then has about nine tenths of a phone's screen, and more on a computer.
  - `Esc`, `Shift+B` or the arrows at the end of the bar bring everything back just as it was.
  - In a browser it takes the whole screen too, where the browser allows it.
  - Turn it on before you record for a larger, clean video. While a video is being recorded it stays as it is.
- **The browser app on your phone's home screen**: add it there and it opens like any other app, without the browser's bars.
  It still needs the internet to start. Nothing you read or press is hidden by the phone's notch or home bar.
- **Open a file in the browser**: **File ▸ Open…** opens a maze you saved, on a phone too. If you have not saved the maze on
  screen, the app asks first, also when you drop a file.
- **See the browser app load**: a line fills as it downloads, where the page used to stay blank. If your browser cannot run
  the app, it now says so.
- **Symmetric mazes**: **Symmetry** on Build makes a maze whose two halves match, either **Mirrored** left to right or
  the same after a **Half turn**. Every shape but Voronoi can do at least one of the two; a few cells at the edge that
  have no match are left out. On the command line, use `--symmetry`.
- **Micromouse mazes**: open and save the text mazes that micromouse contests and the `mms` simulator use. To save a
  square maze laid out in rooms, such as one made with Eller, end its name in `.txt` or tick **Micromouse map**.
- **Mouse**, a new tab that runs a maze as in a micromouse contest: the mouse explores without knowing the walls, goes
  back to the start, then races along the shortest route. The canvas is blank until there is a maze the mouse can run;
  yours is still there on the other tabs. **New** makes a contest maze, and **Explore with** picks how the mouse looks
  for the goal. Pick **Text** to watch the run on the text of the map instead of the drawing. The mouse has an outline
  that shows on any background, and turns into a ring with a pointer when you zoom far out.
- **Colours for the mouse**: a colour scheme of your own can now set the mouse's coat, its ears and nose, and its tail,
  apart from the snake's. Schemes you already have look as they did.
- **An icon that follows your maze**: while Amazeing is open, its icon takes the colours of your theme and the shape of
  the maze's cells. Prefer the usual icon? Set **View ▸ App icon** to **Fixed**.
- **Mazes that keep changing**: in **Play** and **Snake**, tick **Keep changing** and passages open and close as you
  go. There is always one way through, and your own maze comes back when you stop. It works on flat square mazes laid
  out in rooms, such as those made with Wilson.
- **Reveal on Mouse**: turn on **View ▸ Effects ▸ Reveal** and each wall lights up as the mouse first sees it, and
  each opening at its two sides, so you can follow what it learns.
- **Printable sheets in the app and browser**: **File → Export → Printable sheet…** saves a PDF to print. Print the maze
  you see, even one you drew, or a whole set of new ones from your Build settings, with several to a page and the
  answers on pages after them. New mazes carry a QR code that holds the maze's code.
- **Origin shift**, a new method on Build that mixes a simple maze by moving one passage at a time. Use **Watch** to see
  it happen.

### Changed

- **Solve and Snake wait for a maze**: both tabs are greyed out until you make or open a maze. Point at one, or tap it,
  to see why.
- **A snake and food you can always find**: they now have an outline that shows on walls, passages and the path alike, and
  the body fades and thins evenly from head to tail. Zoom far out and a ring with a pointer marks the head.
- **Every theme has new colours**: the snake, its food and the mouse are easier to tell from the maze and from each
  other, and in the single-colour themes a search stands out more from the cells it has finished. Each theme keeps
  its look, and app icons and pictures match. A colour scheme of your own stays as it is; only the snake and food
  colours it leaves out change.
- **Effects that tell you more**:
  - On Snake, **Ripple** starts from the piece of food the snake is going for.
  - In a watched build, **Cell transitions** bring the colour into a cell from the side it is carved from.
  - When a solve ends with **Ripple** and **Flow** both on, the burst from the goal runs first and the band follows.
    A recorded video ends a second later to show both.
  - **Frontier** also marks the branches along the path being searched, and a notch in each door points at the way still
    open.
  - **Beacon** draws the start's glow close in and the goal's further out, so you can tell them apart.
  - **Backtrack** keeps some of a dead end's own colour. **Trail** and **Pop** calm down on fast runs. **Torch**,
    **Ripple** and **Flow** have a clearer shape.
- **Smoother large mazes**: on a very large maze, effects take about a third less work with everything on, and about
  half with many single effects.
- **Pictures from the command line**: `amazeing theme-preview`, `shape-preview` and `maze-preview` now save into
  folders under `docs/assets/` unless you choose a place. To keep using your old folder, name it with `--output`.
  The files are smaller and look the same.
- **One bar at the top**: the menus, the tabs, the tools, **View** and **Fit** share one row, so the maze gets more room.
  - A dot after the maze's name means it has changes you have not saved.
  - Shortcuts and languages are under **More**, the three dots at the right, or under **Menu** on a phone or tablet held upright.
  - In a narrow window, what you use least folds away first, and stays within reach under **More** or an arrow. Buttons
    are only as wide as their names need, so more of them stay in sight.
  - On a phone on its side, the tabs are in the bar.
- **See a theme before you pick it**: under **View ▸ Theme** each theme is a card with a small maze in its colours, in place
  of a strip of colours.
- **Calmer bars, and one button that stands out**: the bars share the maze's background, so only the settings look like a
  panel. What you have chosen, such as a tab or a tool, has a soft tint and an outline. The full colour is kept for the
  next thing to do: **Generate**, **Solve** or **Start**.
  - The settings slide in and out. In a browser that asks for less motion, they are there at once.
- **One bar at the bottom**: the main buttons, playback, the numbers about your maze and the record button share one
  row, so the maze gets more room.
  - **Click the numbers to see them all**, each with its name, even in a small window. They keep up with a run, and you
    can select them to copy. A count such as `+4` says how many the bar had no room for.
  - Pause, back, step and reset are symbols. Point at one for its name and key.
  - The hint about the tool you picked shows for a few seconds, then makes way for the numbers. Click them to read it
    again.
  - On a phone on its side, the main buttons are in the bar. A small phone shows playback in their place during a run.
- **One settings panel, and you can close it**: press `B`, or the first button of the top bar, and the maze takes the
  whole width. Press it again to bring the settings back. The app remembers how you left it.
  - **View** now shows in the same panel, in place of the tab's settings, so opening it no longer makes the maze smaller.
    **View** again, or a tab, brings the tab's settings back. In a very wide window both fit, one at each side.
  - On a phone on its side, and in a low window, the settings start closed and slide over the maze. Click the maze
    beside them to close them. The maze has about three quarters of the screen, up from a little over half.
  - The settings for videos are in the panel too, all in view at once. A button beside the record button, such as
    `1080p · 9:16`, opens them. On a phone or tablet held upright they are a page of the settings.
  - **PNG of the view** leaves out settings that lie over the maze.
- **Settings that are easier to read**: each name is at the left and what you set beside it, all in one column.
  - Build shows **Shape**, **Size**, **Method** and **Difficulty** first. The rest is in groups you open with a click.
  - A closed group still tells you what you changed in it, such as `Routes and loops · Braid 20%`, and **Defaults** sets
    it back.
- **Phones and tablets held upright**: the maze has about four fifths of a phone's screen, and everything you press is at
  the bottom, within reach of your thumb.
  - **Settings** comes up over the lower part of the screen, and the whole maze stays in sight above it. You see a theme
    or an effect on the maze as you choose it, and can pick and draw meanwhile.
  - Tap or pull the grip at the top of the settings to make them taller. Pull them down, press **✕** or go back in your
    browser to close them.
  - During a run, pause, back, step, reset and the speed take the place of the main buttons, so nothing moves. A tablet
    shows them all side by side.
  - **View** is a page of the settings, beside those of the tab, and no longer a tab of its own.
  - Tablets held upright, and other windows of that width, have this layout too. The maze used to share the width with the
    settings there.
- **Fill the canvas with the settings closed**: press `F` on Build, or the small arrow after **Fit** and then **Fill the
  canvas**. The maze gets the shape of the space it has, so no empty bands are left beside it.
  - A maze you made becomes a new one at once. Before, **Fill** left a blank grid, and you had to press **Generate**.
    Starts and goals you picked stay where they still fit.
  - If you drew on the maze, the app asks before it goes. **Fill** is off for a maze you opened, so it cannot go by accident.
  - **Fill** now also works out mazes of several floors, and no longer picks a size that your method or symmetry cannot use.
- **Easier to use in any window**:
  - In a window too narrow for every drawing tool, the row shows one of them, with an arrow that lists the others.
    **Erase** used to be cut off there.
  - Buttons, boxes and sliders beside the maze are a little taller, and the maze keeps its size.
  - The blank grid at start fills the space again when you resize the window or close the settings, until you touch it.
  - Buttons, boxes and sliders are larger on any touch screen, tablets included. A narrow window used with a mouse keeps
    the smaller ones.
  - Hints on a tablet speak of taps, not clicks.
- **For developers**: a new report measures how well the snake, the mouse and the food stand out in each theme.
  `cargo colours` now chooses a theme's colours together, from what `assets/rule/theme-input.toml` says it should look
  like, and `--check` tells whether the theme files are up to date. Tests now hold every theme to more colour rules, and
  check that the snake, the mouse and the food stand out in drawn frames.

### Fixed

- With **Torch** and **Reveal** both on, walls and passages not reached yet can be told apart in every theme.
- On light themes, the newest cells of a search no longer fade into the walls around them.
- The burst from the goal shows after a run you paused.
- While solvers race, **Flow** is greyed out like **Frontier**, since a race draws neither.
- On a phone or tablet, a tap on the maze picks the start or goal. It did nothing before.
- On a phone on its side, **Play** is no longer cut off.
- In Bangla, Chittagonian and Sylheti, opening **Snake** no longer makes the maze narrower.
- The maze no longer changes size as a recording starts, which showed as a jump at the start of the video.
- A video of a build no longer opens with the maze tiny in a corner for an instant.

## 0.16.0

2026-12-22 · [Compare with 0.15.3](https://github.com/eendroroy/amazeing/compare/0.15.3...0.16.0)

### Added

- **Cell transitions** in **View → Effects** fades cells between colours during watched builds, solves and races.
  Fades follow the speed slider. Adjust Strength to fine-tune their duration.
- **Share a maze as a link**: **Maze code ▸ Copy link** copies a link that opens the same maze in the browser version,
  with the solver and theme you have chosen. Whoever opens it keeps their own theme for next time. From the desktop
  app the link goes to the published browser version.
- **Why a control is off, on a phone**: tap a greyed-out control and the status row says why for a few seconds, as
  pointing at it with a mouse does.
- **Ready-made downloads**: releases can now come with the app built for Linux, macOS and Windows, so you can
  download it without installing Rust.
- **Swipe to walk, on a phone**: in **Play** on a phone, swipe the way you want to go; a long swipe takes a step for
  each cell it crosses. Two fingers still move and zoom the maze.
- **Woven hexagon mazes**: the **Weave** slider now works on flat hexagon mazes too, so their passages cross over and
  under each other on little bridges.

### Changed

- **Effects cross joined edges**: on wrapped mazes, the torch's light and the ripples now carry on over a joined edge
  and come in at the other side, on screen and in GIFs, instead of stopping there.
- **Quicker solving on wrapped square mazes**: the **Manhattan**, **Euclidean** and **Auto** heuristics now know that
  the joined edges can be a shorter way, so solvers that use them look at fewer cells and still find a cheapest route
  where they promise one. Seeds and maze codes make the same mazes as before.
- **Faster to open in the browser**: the browser version is about a third smaller to download (3.3 MB instead of
  4.6 MB) and draws large mazes just as fast.
- **Messages in your language**: what is wrong with a maze file, a maze code, an outline or a mask, and why a game,
  a race, a picture, a GIF, a video or a save could not be made, now shows in the language you chose instead of
  always in English.

### Fixed

- **Small Ammann–Beenker mazes**: a maze of this shape only a few cells wide or tall no longer stops the app;
  it opens with the tiles that fit.
- **Wall options fit the View panel**: the three wall boxes wrap onto a second line instead of widening the
  panel.
- **Landmarks after changing a maze's joins**: solving with **Landmarks** could miss the cheapest route if a maze with
  the same cells but different joined edges, tunnels or stairs had just been solved. Each now gets its own landmarks.
- **Seeds**: an Ammann–Beenker maze made from a seed is now the same on every run; before, the same seed
  could give a different maze each time. Mazes of every other shape stay as they were.
- **Walls only keeps up with a new maze**: when a new maze had its walls in the same places as the last, the walls could
  keep the colours of the last run. They now start clean.

## 0.15.3

2026-12-21 · [Compare with 0.15.2](https://github.com/eendroroy/amazeing/compare/0.15.2...0.15.3)

### Added

- **Walls only view**: faintly tinted open cells with closed-neighbour boundaries in each passage cell’s color; available in presets and SVG, PNG and GIF exports.

- **Ammann–Beenker shape**: a deterministic aperiodic tiling of squares and 45° rhombi.
- **Shapes guide**: a new page, `docs/shapes.md`, shows every cell shape with a picture of a small maze in it.
- **Shape pictures from the command line**: `amazeing shape-preview` draws a picture of every shape, or of one,
  as SVG.
- **Maze pictures from the command line**: `amazeing maze-preview` draws a picture of every sample maze, solved,
  or of a maze file of yours, as SVG. The sample maze guide says how to draw them all.

## 0.15.2

2026-12-19 · [Compare with 0.15.1](https://github.com/eendroroy/amazeing/compare/0.15.1...0.15.2)

### Changed

- **Clearer search and heatmap colours**: in every built-in theme the cells a search is visiting stand out a
  little more from the passages, and the cool end of the heatmap stands out more from the walls. Some snake colours
  changed with them.
- **Three fewer look-alike themes**: City Night and Rose Dusk looked almost the same as Twilight Aurora, and
  Evergreen Night almost the same as Safe Night, so they are gone, leaving 21. If you used one of them, the app
  switches to the default theme; pick a new one from the theme list.
- **New icon colours**: the app icon now shows a route from blue to amber on navy, in the colours of the
  default theme, instead of shades of red and orange.
- **Every theme looks its own**: no two built-in themes now look alike in a solved maze, a search, the heatmap or
  the snake game. Cells a search has finished take a tint of the theme's search colour, several themes have new
  path, search, heatmap or snake colours, and the single-hue themes are a little more colourful.
- **Easier to see for colour-blind players**: in every built-in theme, the start and goal, the search and the
  path, and the food and the snake now stay apart for people with red-green or blue-yellow colour blindness.
- **Clearer marks**: the route stands out more from cells already searched, the start and goal stand out more from
  the route and the passages, mud and water show more clearly, and the hot end of the heatmap stays clear of walls.
  Most colours are unchanged; mainly start and goal colours, and in a few themes the snake and food, have moved.
- **Smoother heatmap in Contrast Neon**: its heatmap now changes evenly from cool to hot.
- **Ripples come from the food**: in the snake game, the Ripple effect now sends its rings out from the food the snake
  is heading for, instead of from the snake's head.
- **Snake in theme pictures**: theme pictures (`amazeing theme-preview`) now also show a snake heading for food,
  drawn as in the game.
- **For developers**: `cargo check-ci` now runs the project's checks on your own computer, replacing
  `scripts/check.sh`; add `--fast` to skip the tests. `cargo colours` works out the built-in themes'
  colours from the rules in `assets/rule/theme.toml` in under a second. Neither builds the app first.

## 0.15.1

2026-12-18 · [Compare with 0.15.0](https://github.com/eendroroy/amazeing/compare/0.15.0...0.15.1)

### Changed

- **Numbers in your language**: in Bangla, Chittagonian and Sylheti, numbers in messages, the status bar,
  statistics, game and snake panels, sliders and number fields are now written in Bengali digits (১২৩), and number fields accept them when you type. The seed stays in English digits so you can type it back in.
- **Fewer, more distinct themes**: six themes that looked almost the same as another one are gone: Sage Night,
  Mocha Pastel, Wave Ink, Orange Biased, Contrast Aurora and Kaleido Night, leaving 24. If you used one of them,
  the app switches to the default theme; pick a new one from the theme list.
- **Themes in groups**: the theme list is sorted into Night, Single Hue, High Contrast, E Ink and Light, with only
  one group open at a time. Theme names now show in your language, and `amazeing list themes` shows each theme's
  group and name. **Breaking:** Theme files now have a `[metadata]` section with their name and group and a
  `[colors]` section with their colours; a file without `[colors]` no longer loads, so add the section line to
  your own themes.
- **Snake moves steadily**: the snake now slides at an even pace and its body stays on the cells it has passed
  through, bending only there, so it no longer wobbles or cuts corners as it goes.
- **Fresh theme colours**: every theme's colours are reworked by one recipe. Walls and passages are calmer and
  lightly tinted, the path, search and ends share one brightness so they look like a set, and each theme keeps its
  familiar colours. The snake and food take colours far from the path and the passages, so they stand out on every
  theme; the snake's body is a paler shade of its head.
- **Back and Step only while paused**: on every tab, including Snake, the Back and Step buttons are greyed out
  until you pause, and their labels no longer carry arrows.
- **Three-colour snake**: the snake's head now has its own colour, and its body fades from one colour to another
  down to the tip of its tail. Themes have a new snake tail colour; a theme file without one still loads.
- **Bigger food**: food on the Snake tab is now a little wider than a cell, so it is easier to spot.

## 0.15.0

2026-12-17 · [Compare with 0.14.7](https://github.com/eendroroy/amazeing/compare/0.14.7...0.15.0)

### Added

- **Snake tab**: a third tab after Solve, open once a maze is made. A short snake waits on the start; click or tap
  open cells to drop food (up to 10 at a time), press **Start**, and it heads straight for the closest one, using the solver (and heuristic) you pick,
  growing by one cell for each food it eats (up to a length you choose, 3 at first, remembered). Drop more food
  while it moves and it changes course at once. **Random food** (or F) drops food on a random cell the snake can
  reach; tick **Keep dropping food** to have food drop by itself every few seconds, up to as many as you choose.
  The steps slider in the bottom row sets how fast it goes, 5 steps a second at first; Pause, Back and Step (Space,
  comma and full stop) let you walk it one cell at a time and undo its steps. The snake glides smoothly from cell
  to cell as one rounded body, a little wider at the head and thinner at the tail, with eyes looking where it goes,
  and its colour runs smoothly from its head to its tail. Food is drawn as round, shiny pieces nearly as wide as a
  cell. The passages are a little dimmer on
  this tab, so the snake and its food stand out. The view panel's effects follow the head: light, ripples and a trail in the snake's
  colour that leaves the head as it is; the other effects and the heatmap are hidden there. Tick
  **Show the next path** or **Show all paths** to see where it is going: every path is drawn in the path colour,
  each later one a little more faded. Food it cannot reach is drawn faded.
- **Snake colours in every theme**: each theme has its own colours for the snake's head, its body and the food,
  chosen to stand apart from each other, the passages and the path. Theme files may set them with
  `color_snake_head`, `color_snake_body` and `color_food`; the Colours window lists them. **Stop** ends the food (no more by click, Random food or by itself) while the
  snake goes on until it has eaten what is left; Start brings the food back.
  **Clear food** (or Esc) takes all food away; Reset in the bottom row starts a new snake. With **Record** on, Start
  begins the video, and after Stop it ends once the last food is eaten and the video's end pause has passed. Leaving the tab pauses it; changing the maze, or making or opening a new one, starts a new snake from scratch.

## 0.14.7

2026-12-17 · [Compare with 0.14.6](https://github.com/eendroroy/amazeing/compare/0.14.6...0.14.7)

### Added

- **More languages**: the app's menus, buttons and messages can now be shown in Bangla (বাংলা), Chittagonian
  (চাটগাঁইয়া) or Sylheti (সিলেটি) as well as English; the last two are written in Bengali script. Pick one from
  the language button at the right end of the menu bar; the app remembers your choice. Maze, generator and solver names stay in English.
- **Nine single-colour themes**: Grayscale, plus Red, Green, Blue, Yellow, Orange, Cyan, Purple and Pink. Each draws
  the whole maze in shades of one colour and now appears in the theme list with the other dark themes, making 30
  themes in all. Seven of them got slightly adjusted colours so that two solvers racing side by side stay easy to
  tell apart from the walls.
- **See landmarks get ready**: tick **Show landmarks getting ready** (off at first; it appears when a solver uses the
  `landmarks` heuristic), and when you watch that solver the app first shows how it prepares: each landmark lights up in turn and the maze fills outwards from it, nearest cells first, before the
  search begins. The status row shows which landmark is being measured. In a race, the other solvers wait for it, so
  the race stays fair. Solving at once and the command line are unchanged.
- **Theme pictures from the command line**: `amazeing theme-preview` draws a small picture of every theme, or of your
  own theme file, to see how it looks before using it.

### Changed

- The project's files were tidied: what the app needs is in `assets/` (themes are now in `assets/theme/`, sample
  mazes directly in `assets/maze/`), and extras such as the very large mazes and the pictures are in `contrib/`.
  Nothing changes when using the app.

### Removed

- The old way of drawing theme pictures for developers; `theme-preview` above replaces it.

## 0.14.6

2026-12-16 · [Compare with 0.14.5](https://github.com/eendroroy/amazeing/compare/0.14.5...0.14.6)

### Added

- **Play a maze yourself**: on the Solve tab, walk from the start to the goal with the arrow keys or `W` `A` `S` `D`,
  or by clicking or tapping the next cell. **Hint** (`H`) lights the next step of a shortest route but costs 5 moves;
  **Fog** (`F`) hides the parts you have not seen yet. You see your time, moves and score, and the app remembers your
  best result for each maze code.
- **Difficulty rating**: each maze gets a score from 0 to 100 and a level (Easy, Medium, Hard or Expert), based on how
  many wrong turns, dead ends and turns it has and how big it is. You can also ask for a maze of a chosen level, and
  the app tries several until it finds one.
- **Wrap-around mazes**: square, hexagon and triangle mazes can join their left and right edges (like a tube) or all
  four edges (like a doughnut), so passages run off one side and come back on the other. Small marks show where a
  passage crosses the edge; **View ▸ Seam marks** hides them. A few generators that cannot work this way are greyed
  out.
- **Woven mazes**: on square mazes, passages can now cross over and under each other on little bridges. The
  **Weave** slider sets how many.
- **Several floors**: square and hexagon mazes can have up to 8 floors joined by stairs. Stairs are marked in
  matching colours, **View ▸ Floors** shows one floor at a time (`Page Up` / `Page Down`), and `Enter` climbs a stair
  while playing.
- **Mazes in a shape**: a maze can be cut into a heart, star, circle or the letters of a word, without needing a
  picture.
- **Printable sheets**: save mazes as a PDF on A4 or Letter paper, one or several per page, with solution pages at the
  end. Each maze has a QR code that opens it in the app.
- **Better keyboard and screen-reader support**: `Tab` moves through the window in reading order with a clearly
  visible focus ring, and screen readers can read the maze area and status row and hear results and errors.
- **For people who use the command line**: `amazeing list` shows the available shapes, generators, solvers and
  themes; `--json` gives output for scripts, `--quiet` gives less output, and the guide lists every exit code.
- **For developers**: `scripts/check.sh` runs all of the project's checks on your own computer; new tests feed in
  broken files and extreme settings; and a check makes sure the same seed keeps making the same maze from release to
  release.

### Changed

- **Big mazes are much faster**: moving around a 1000 × 1000 maze is about ten times smoother, and saving an animation
  as a GIF makes files several times smaller, twice as fast.

### Fixed

- Maze files saved by version 0.7 and earlier open again.

### For developers

- **Breaking:** `Grid` and `NodeFactory` have a new `wrap` field, and `Heuristic::safe_with` takes a third argument (whether the
  maze has tunnels). Code that uses them needs a small update.

## 0.14.5

2026-12-15 · [Compare with 0.14.4](https://github.com/eendroroy/amazeing/compare/0.14.4...0.14.5)

### Added

- **Labyrinths**: three new generators that make a single winding path with no forks from the edge to the centre: a
  classic Cretan labyrinth, one in the style of Chartres, and a Roman-style one made of four quarters.

### Removed

- The `octagon` shape, which made exactly the same mazes as `square`. Saved mazes that use it open as square mazes.

### Changed

- Shapes are sorted into clearer groups, the same in the app and the README.
- The `octagon-square` and `cairo` shapes are drawn more precisely. Octagon-square mazes look slightly different, and
  a seed makes a different maze on them.
- The animated effects are easier to see: **Trail** lasts longer, **Pop** bounces a little, **Frontier** and
  **Beacon** are brighter, and **Ripple** pulses more slowly.
- While building, only the effects that apply to building are shown.
- Choose the picture for a maze's outline with a file dialog, and remove it with **Remove**.
- The Build and Solve tabs show all their settings at once in labelled groups, with a **Defaults** link to undo
  changes in a group.
- While you watch a maze being built, its settings are locked until it finishes or you press **Reset**, and the app
  says why.
- Shapes, generators and solvers are named in plain words, such as **A Star** and **Greedy Best First**.
- 100% zoom now means the same cell size on every shape, so most mazes fit the window at about 100%.
- **Alternate routes**, **Extra loops** and **Braid** now work together.
- Counting the routes between start and goal no longer gives up on mazes with many loops.

### Fixed

- A long picture name no longer makes the side panel wider.
- Mazes on the **Trihexagonal** shape no longer stop growing after a few cells with some generators.

## 0.14.4

2026-12-14 · [Compare with 0.14.3](https://github.com/eendroroy/amazeing/compare/0.14.3...0.14.4)

### Added

- **Beacon**: a soft, slowly breathing glow around the start and goal.
- **Flow**: a wave sweeps across a newly built maze from the start.
- In the browser, effects start in **Calm** mode if your device asks for less motion.
- Nine single-colour themes (Grayscale, and Red, Green, Blue, Yellow, Orange, Cyan, Purple and Pink) as theme files
  you could load yourself.

### Removed

- **Breaking:** The **Glow** and **Magnify** effects, which were hard to notice; use **Trail** and **Pop** instead. The two ripple
  effects became one **Ripple**. Presets that name a removed effect show an error saying which one.

### Changed

- Pausing a run freezes it, but effects already in motion finish smoothly; after a while everything settles and the
  app stops redrawing.
- **Ripple** is slower and softer, and limited to a safe flashing rate.
- **Flow** runs along the route from start to goal at the run's speed.
- **Frontier** now highlights the openings a solver left unexplored.
- Saved GIFs now include the **Frontier** and **Backtrack** effects.
- All effect switches are in one grid with an **All** switch; switches that are unavailable say why.
- Clearer colours everywhere: buttons, borders and text stand out better in dark themes, and every theme was retuned
  to meet stricter contrast rules without glare, keeping its look.

## 0.14.3

2026-12-11 · [Compare with 0.14.2](https://github.com/eendroroy/amazeing/compare/0.14.2...0.14.3)

### Added

- A written design guide for how the app looks and behaves on desktop, tablet and phone.

### Changed

- **A proper phone layout**: one **Menu** button, large tap targets, and settings that open over the maze and fold
  away when a run starts, so the maze fills most of the screen. Turned sideways, a phone shows a side drawer.
- Use two fingers to move and zoom the maze without drawing on it.
- Effects have four modes: None, Calm, All and Custom.
- On a phone, video settings open from a button beside Record, and Stop stays on screen while recording.

## 0.14.2

2026-12-10 · [Compare with 0.14.1](https://github.com/eendroroy/amazeing/compare/0.14.1...0.14.2)

### Added

- Eight new themes, making 21: three high-contrast themes, three for e-ink screens, and the first two light themes,
  `paper-day` and `linen-day`.

### Changed

- When a watched build ends, its effects fade out and the maze smoothly changes to its finished colours.
- Effects always fade out over one second at the end of a run.
- Mud and water stay visible underneath a run's colours, in the app and in saved pictures, GIFs and videos.
- The theme guide shows a picture of each theme with all its colours.

## 0.14.1

2026-12-10 · [Compare with 0.14.0](https://github.com/eendroroy/amazeing/compare/0.14.0...0.14.1)

### Changed

- Opening the **Solve** tab no longer solves the maze straight away; press **Solve** or **Watch**.
- The **Build** and **Solve** tabs, the tools and the main buttons moved to make better use of the window.
- **Maze code** moved to the menu bar.

### Fixed

- **Fill** now fills the window properly on every shape except the circle.
- Some maze codes with a start or goal near the edge were wrongly refused.

## 0.14.0

2026-12-10 · [Compare with 0.13.0](https://github.com/eendroroy/amazeing/compare/0.13.0...0.14.0)

### Added

- **Record videos**: save a watched run as an MP4 video ready for YouTube. Choose the quality (720p to 4K), frame rate
  and shape (wide, tall or the maze's own), and a frame shows what will be recorded. In the browser the video
  downloads.
- **Maze code**: one line of text that recreates the maze you see. Share it, or edit it to make a new maze.
- Save an animated GIF of how a maze was built.
- **Colours…** shows every colour of the current theme and what it is used for.

### Removed

- The colour scheme generator page. To make your own theme, copy an existing one and change its colours.

### Changed

- Tool buttons are grouped, and only the chosen one lights up.
- The top bar's menus look like buttons, and the view panel starts closed.
- The theme list shows four themes to a row, with their names.
- Effects fade out gently after a run.
- The starting grid fills the window.
- Runs start at 100 steps a second instead of 200.

## 0.13.0

2026-12-09 · [Compare with 0.12.2](https://github.com/eendroroy/amazeing/compare/0.12.2...0.13.0)

### Changed

- More room for the maze: controls are more compact on large screens and stay larger on touch screens.
- The view panel fits without scrolling, with themes shown as small colour strips.
- The bottom bar has two rows: playback buttons, then a status row with facts about the maze and the cell under the
  pointer. Hover anything there to learn more.
- When racing solvers, each maze is shown as large as possible.
- Effects along the run are easier to see.

## 0.12.2

2026-12-09 · [Compare with 0.12.1](https://github.com/eendroroy/amazeing/compare/0.12.1...0.12.2)

### Added

- Eight new dark themes, and a guide to themes and making your own.
- **Fill** picks a maze size that fills the window.
- A view panel on the right for theme, effects, walls and heatmap (**View** or `V`).
- New effects along the run: **Trail**, **Pop**, **Reveal**, **Flow**, **Frontier** and **Backtrack**.
- **Calm** keeps only the gentle effects.
- Saved GIFs show the effects too.
- Each solver in a race has its own light.
- Ripples spread from each new cell, and a run ends with a sweep or burst.

### Removed

- The light themes and six dark ones; all 13 built-in themes are now dark. Light colours can still be loaded from a
  file.
- The Play tab, share codes, the **New blank grid** button, the **Pan** tool and the gravity-well effect.

### Changed

- Five themes got slightly lighter, tinted backgrounds.
- Softer, rounder buttons, with the chosen tool highlighted in the theme's colour.
- Effects look the same at any size or zoom, with a **Strength** slider.
- Three simple choices, **Light**, **Lens** and **Ripple**, replace six effect checkboxes. Old presets still load.
- Effects pause, step and fade along with the run.
- Thin walls pick up the effects and look softer.
- The whole window takes its colours from the theme.
- Changing the size or shape asks before throwing away a drawing.

## 0.12.1

2026-12-08 · [Compare with 0.12.0](https://github.com/eendroroy/amazeing/compare/0.12.0...0.12.1)

### Added

- Smarter ways for solvers to guess the distance to the goal, so they check far fewer cells and still find the
  shortest route.
- Each solver can use its own guess, so you can compare a solver with itself.
- A warning when a choice might give a longer route on the chosen shape.

### Changed

- Solving uses the smarter guess by default: the same routes, found faster.

### Fixed

- The docs now say correctly which shapes each option suits.

## 0.12.0

2026-12-08 · [Compare with 0.11.0](https://github.com/eendroroy/amazeing/compare/0.11.0...0.12.0)

### Added

- 26 built-in sample mazes in all sizes and many shapes, in the Library.
- Seven new ways to make mazes and six new ways to solve them.
- **Thin walls**: walls drawn as lines, with adjustable thickness.
- New light themes and a high-contrast theme.
- Save a race between solvers as one GIF.
- **Overlay** shows which cells each of two solvers visited, and which both did.

### Changed

- Opening a maze switches to Solve.
- **Generate** no longer needs a start and goal picked first, in most cases.
- The menu bar shows the file name and whether it is saved.
- Watching a run is several times faster on large mazes.
- Hover a generator or solver to see what it does.
- Phones get a layout made for small screens.
- Start and goal are drawn as clear markers, easy to find even on huge mazes.
- All themes were redrawn in softer, easier-to-read colours.
- **Breaking:** For developers: `maze::Trace` changed in a way that needs code updates.

### Removed

- Two near-duplicate themes, unused colour files and eleven repeated sample mazes.

## 0.11.1

2026-12-06

### Changed

- Commands open the app ready to go, with the shape, size, start, goal and solvers already set.
- **Breaking:** `solve` opens the window; `report` solves without one.
- Fewer command-line options.

### Removed

- **Breaking:** The `gui` and `compare` commands and many advanced options.

## 0.11.0

2026-12-06 · [Compare with 0.10.1](https://github.com/eendroroy/amazeing/compare/0.10.1...0.11.0)

### Changed

- A redesigned window: three tabs (Build, Solve, Play) instead of seven, File, Edit and View menus, and tools beside
  the maze.
- Compare up to nine solvers side by side, with a results table.
- Generate again and again on the same grid; start and goal stay when switching tabs.
- **Alternate routes** sets how many extra routes a maze has.
- Shapes, generators and solvers are grouped, and shapes have pictures.

### Added

- Redo, and an Erase tool for mud and water.

## 0.10.3

2026-12-04

### Added

- Four new tile shapes, plus the irregular `voronoi` shape and the never-repeating `penrose` shape.

## 0.10.2

2026-12-04

### Added

- A `circular` shape: rings of cells around a centre.

## 0.10.1

2026-12-04 · [Compare with 0.9.1](https://github.com/eendroroy/amazeing/compare/0.9.1...0.10.1)

### Added

- Step backwards through a paused run.
- New colour themes, including one friendly to colour blindness.
- Mud and water in generated mazes.
- Many new generators, solvers and tile shapes.
- Play modes: daily maze, shared codes, fog, best times, keys, a chaser and racing a solver.
- A command that averages results over many mazes.
- More facts about each maze: loops, corridor length, turns and branches.

### Changed

- Runs start straight away instead of being worked out first.

## 0.10.0

2026-12-04

### Added

- A desktop app to make, solve, edit and save mazes, and a version that runs in the browser.
- The same seed always makes the same maze, and commands work without opening a window.
- Many new generators and solvers.
- Braiding (removing dead ends), statistics, single steps and heatmaps.
- Race and play modes.
- Save mazes as SVG, PNG and GIF, and shape a maze from a picture.
- Mud and water.
- The app remembers its window size, folder and theme, and settings can be shared as presets.

### Removed

- **Breaking:** The old window commands, their settings files, the old drawing code and five old maze procedures.

## 0.9.1

2026-05-23 · [Compare with 0.9.0](https://github.com/eendroroy/amazeing/compare/0.9.0...0.9.1)

### Added

- Four effects for watching a run: light around the search, a fish-eye zoom, a colour glow and a shockwave.
- The app window has its own icon.

### Changed

- **Breaking:** `--fps`, which sets the speed, now works only together with `--verbose`.

## 0.9.0

2026-05-21 · [Compare with 0.8.1](https://github.com/eendroroy/amazeing/compare/0.8.1...0.9.0)

### Added

- A way to guess distances that suits hexagon mazes, for A*.

### Changed

- Making and solving mazes was reworked to be faster and use less memory.

### Fixed

- When a run has several starting points, their paths no longer flicker or wipe each other out.

## 0.8.1

2026-05-17 · [Compare with 0.8.0](https://github.com/eendroroy/amazeing/compare/0.8.0...0.8.1)

### Added

- Rhombus cells.
- Nine new methods. Prim makes mazes. Greedy best-first and a breadth-first search from both ends solve them.
  Aldous-Broder, iterative deepening, beam search, simulated annealing, and greedy and A* searches from both ends do
  both.
- Command completion for PowerShell and Elvish.

## 0.8.0

2026-05-12 · [Compare with 0.7.6](https://github.com/eendroroy/amazeing/compare/0.7.6...0.8.0) · includes 0.7.7

### Added

- Press `R` to start a watched run again.

### Changed

- You can watch a maze while it is still being made or solved, instead of waiting for it to be worked out first.

### Removed

- **Breaking:** the choice of a triangle, hexagon or circle as the outline of a maze. Every maze is now a rectangle, and
  maze files saved by earlier versions no longer open. Version 0.14.6 opens them again.

## 0.7.6

2025-10-07 · [Compare with 0.7.5](https://github.com/eendroroy/amazeing/compare/0.7.5...0.7.6)

### Added

- The terminal shows how long a maze took to make or solve.
- A new colour scheme.

### Changed

- Making and solving mazes is faster.

## 0.7.5

2025-05-28 · [Compare with 0.6.0](https://github.com/eendroroy/amazeing/compare/0.6.0...0.7.5) · includes 0.7.0 to 0.7.4

### Added

- Two cell shapes: octagons with squares between them, and rectangles laid out like hexagons.
- Mazes with a hexagon outline.
- `--show-perimeter` marks the outer edge of a maze.

## 0.6.0

2025-04-29 · [See this version](https://github.com/eendroroy/amazeing/tree/0.6.0) · includes everything before it

The first tagged version.

### Added

- Make, view and solve mazes from the command line, each in its own window. Add `--verbose` to watch it happen, and
  pause whenever you like.
- Triangle, square, hexagon and octagon cells, in mazes shaped like a rectangle, triangle or circle.
- Breadth-first, depth-first and A* methods, for both making and solving.
- Open and close passages with the mouse, and save the maze to its file.
- Save the screen as a picture, and choose your own colours from a file.
