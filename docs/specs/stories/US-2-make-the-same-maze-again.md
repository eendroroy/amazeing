# US-2. Make the same maze again

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Building

As a user, I want to rebuild a maze from its seed, so that I can share or reprint it.

- Given a maze I made, when I tick **Keep** and press **Generate**, then the same maze appears.
- Given the same seed and settings on the command line, then `generate` writes the same maze.
- Given the same `ammann-beenker` grid size, then its tiling layout is repeatable across runs.
- Given a maze I made, when I copy its **Maze code** and a friend pastes it and presses **Update**, then the friend
  sees the same maze.
- Given a code with a mistake, when I press **Update**, then the app says what is wrong and keeps the maze shown.
- After an update, a seed I noted still makes the same maze, unless the changelog says it changed.
- Requirements: FR-GEN-3, FR-GEN-4, FR-GEN-13, NFR-1.
