# US-37. See landmarks get ready

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Solving

As a teacher, I want to watch how the `landmarks` heuristic gets ready before A* starts, so that I can show where its
estimate comes from.

- Given **Show landmarks getting ready** is off, as it is at first, then a watched solve starts searching at once.
- When I tick it and watch `a-star` with `landmarks`, then each landmark is picked in turn and the maze fills outwards from it,
  near cells first, before the search starts.
- While that plays, the status row says which landmark of how many is being measured.
- When the search starts, the landmarks and their colours are cleared and the step count starts from one.
- When I race it against a solver that does not use `landmarks`, then the other lane waits, so neither is ahead.
- When I solve at once, or from the command line, then nothing changes: no extra steps are shown or counted.
- Requirements: FR-SOL-12.
