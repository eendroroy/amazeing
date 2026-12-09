# J3. User makes a maze to print

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md)

| Step | User does | The app does |
|---|---|---|
| 1 | Picks the `hexagon` shape and a size, or presses **Fill**. | Shows a blank grid that fills the window. |
| 2 | Picks a generator and opens **More options** for braid and terrain. | Counts the changed options in the title. |
| 3 | Picks a start and goal and presses **Generate** until they like it, then ticks **Keep**. | Shows the seed so they can make it again. |
| 4 | Paints some cells with **Wall** and **Mud**; undoes a mistake. | Updates the maze stroke by stroke. |
| 5 | Turns on **Thin walls**, and starts the app with a light scheme file (`--colors`) for printing. | Draws walls as lines in their colours. |
| 6 | Saves the maze and exports an SVG. | Writes both files, asking before overwriting. |
| 7 | Saves their settings as a preset and exports it for a friend. | Writes one file with the settings and mask. |
