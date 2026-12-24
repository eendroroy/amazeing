# US-17. Make the search visible

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Watching and effects

As a user, I want effects such as Trail, Frontier and Torch, so that the projector shows
what is happening.

- The trail lingers, the frontier's doors stand out from the cells already visited, and the beacon marks the ends
  from across the room.
- When a watched search passes a branch, then **Frontier** shows a door there, notched towards the way still open.
- When a watched build carves a cell, then **Cell transitions** brings its colour in from the side it came from.
- In every theme, dimmed walls and passages can be told apart, and the newest cells from both.
- **Cell transitions** lets me follow each colour change during a watched build, solve or race.
  Fades shorten as I increase steps per second and lengthen as I slow down.
  A new change starts from the colour on screen. Fades finish while paused and never hold up the algorithm.
- The Build tab lists only the effects a build shows.
- Pausing holds the run and its trail, and what moves finishes or goes on; stepping moves the trail one step; **Strength** makes them bigger or smaller.
- Four modes, **None**, **Calm**, **All** and **Custom**, enable and switch the effects at once; **Calm** keeps only
  gentle colour effects, and changing a control by hand makes the mode **Custom**.
- Requirements: FR-PLY-2 to FR-PLY-6, FR-PLY-8 and FR-PLY-9.
