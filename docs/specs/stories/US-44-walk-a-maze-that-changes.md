# US-44. Walk a maze that changes

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Playing

As a player, I want the maze to keep changing while I walk it, so that I cannot learn the way by heart.

- Given a maze laid out in rooms, when I tick **Keep changing** while playing, then passages open and close, and there is
  always one way to the goal.
- When I stand still in a passage, then it stays open.
- When I pick more **Changes a second**, then the maze changes faster.
- When a hint is shown and the way changes, then the hint moves to the new way at no cost.
- When I start again or stop, then my own maze is back as it was, and saving it at any time saves my own.
- Given a maze that cannot change, such as one with loops, then the option is greyed out and says why.
- Requirements: FR-PLY-10, FR-PLY-11, FR-GEN-24.
