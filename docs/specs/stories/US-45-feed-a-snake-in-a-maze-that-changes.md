# US-45. Feed a snake in a maze that changes

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Playing

As a viewer, I want the maze to keep changing around the snake, so that I can watch it find new ways to its food.

- Given a maze laid out in rooms, when I tick **Keep changing** on Snake, then passages open and close all the time, also
  while the snake waits for food.
- When a passage on the snake's way closes, then it takes a new way, and it can always reach all food.
- Then no wall ever closes on the snake or its food.
- When I pause, then the maze holds still too; **Back** gives the maze and the snake as they were before the last step.
- When I press **Reset** or go to another tab, then my own maze is back as it was, and saving it at any time saves my own.
- Given a maze that cannot change, then the option is greyed out and says why.
- Requirements: FR-SNK-11, FR-PLY-10, FR-PLY-11.
