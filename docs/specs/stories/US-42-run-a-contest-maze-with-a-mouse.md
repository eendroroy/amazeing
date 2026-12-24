# US-42. Run a contest maze with a mouse

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Playing

As a teacher, I want to watch a mouse learn a contest maze and run it, so that my class sees how the contest works and
how ways of exploring compare.

- Given a micromouse map or a maze laid out in rooms, when I open **Mouse**, then a mouse waits on the start and walls it
  has not seen are shown as not known.
- When I press **Start**, then it explores, goes back to the start and runs the shortest route it found, and I see the moves and
  turns of each part.
- Given **Explore with** is on **Auto**, when the run ends, then its route is the shortest there is.
- When I pick another way to explore, then a new mouse waits on the start, and after its run I can compare its route with
  the shortest there is.
- When I look for the mouse, then I find it at once on any ground, in any theme and at any zoom, and see which way it looks.
- Given **Reveal** is on, when the mouse first sees a wall or an opening, then that side lights up for a moment and
  nothing it has not seen does.
- When I explore by following a wall in a contest maze, then the mouse tells me it goes in circles.
- When I pause, then **Back** and **Step** move it one step, and what it knows goes back with it.
- When I pick a size and press **New**, then I get a new contest maze that keeps every contest rule.
- When I open any maze here, then I can see which contest rules it keeps.
- Given a folder of maps, when I pick it, then I can filter the maps in it and open one with a click.
- Given a maze that a mouse cannot run, when I open **Mouse**, then the canvas is blank and it tells me why, and
  my maze is there again on the other tabs.
- Given a map is open, when I pick **Text**, then I see the characters of its file with the mouse on them, and the run goes
  on where it was.
- Given **Record** is on, when I press **Start**, then the video starts, and it ends after the speed run, or where the
  mouse gives up.
- Requirements: FR-MMS-1 to FR-MMS-14, FR-FIL-1, FR-FIL-8, FR-FIL-11, NFR-4.
