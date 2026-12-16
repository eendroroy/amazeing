# US-35. Climb a maze of floors

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Build

As a maze maker, I want mazes stacked in floors joined by stairs, so that a route has to climb from one maze into
the next.

- When I set **Floors** to 3 on a square grid and generate, then three mazes appear one under the other, with a
  coloured triangle at both ends of each stair.
- When I pick a floor in View ▸ **Floors** or press `Page Down`, then only that floor fills the canvas, with the
  floor below it faint underneath.
- When I solve from the first floor to the last, then the route goes up the stairs; when I play, `Enter` takes a
  stair and the view follows me.
- When I save and open the maze, or share its maze code, then the floors and stairs come back.
- Requirements: FR-MOD-11, FR-GEN-20, FR-VIS-15, FR-CLI-12, FR-SOL-3.
