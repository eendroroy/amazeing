# US-18. Effects end gracefully

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Watching and effects

As a user, I want effects to fade out after a run, so that the finished maze is calm
and readable.

- When a watched build or solve ends, then its effects fade out over one second, even after a short run, while **Flow**
  keeps travelling the route from start to goal at the run's speed for as long as the route shows.
- When a watched solve reaches the goal with **Ripple** and **Flow** on, then the burst runs back from the goal first and
  the band sets off after it.
- When a watched build ends, then its cells turn from the build's colours to the finished maze's over that second,
  **Reveal** and **Backtrack** fade with the other effects instead of switching off, and no band sweeps across the
  maze.
- Requirements: FR-PLY-7.
