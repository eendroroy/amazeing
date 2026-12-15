# US-30. Know how hard a maze is

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Playing

As a puzzle maker, I want to see how hard a maze is and ask for one of a given difficulty, so that I can make mazes
that suit who will walk them.

- Given a made maze with a start and goal, then the status row shows its difficulty as a level and a score.
- When I choose a Difficulty and generate, then the maze is of that level, or the closest found with a notice saying so.
- When I share its maze code, then it makes the same maze, since the code carries the seed found.
- From the command line, `report` prints the difficulty and `generate --difficulty` seeks it.
- Requirements: FR-GEN-17, FR-SOL-11, FR-CLI-8.
