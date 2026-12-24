# US-38. Watch a snake feed

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Playing

As a learner or teacher, I want a snake to chase food I drop with a solver I pick, so that I can watch a search
choose routes again and again as the goal moves.

- Given a made maze, when I open **Snake**, then a short snake waits on the start and the start and goal pins are hidden.
- When I click open cells or press **Random food**, then food appears, up to 10; the snake stays still until I press
  **Start**.
- When I press **Start**, then the snake walks to the nearest food by my solver and heuristic, eats it and grows; with
  **Keep dropping food** on, new food keeps coming.
- While it runs, then it glides smoothly from cell to cell as one rounded body, with round pieces of food ahead of it.
- When I look at the snake, then its head has a colour of its own and its body fades into a different tail colour.
- Then an outline keeps the snake and the food it can reach apart from walls, passages and route, in any theme.
- Given **Ripple** is on and several pieces wait, when the snake takes a step, then the ring starts from the piece it is
  going for.
- While the snake moves, then **Back** and **Step** are greyed out; when I pause, then they move it one cell.
- When I press **Stop**, then no more food comes, and the snake eats what is left and stays.
- Given **Record** is on, when I press Start, then the video starts; after Stop it ends once the food is eaten and the
  end pause has passed.
- When I make or open another maze, then the snake starts again from nothing, with my settings kept.
- Requirements: FR-SNK-1 to FR-SNK-10, FR-FIL-8, NFR-4.
