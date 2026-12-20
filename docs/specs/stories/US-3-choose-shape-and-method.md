# US-3. Choose shape and method

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Building

As a user, I want many shapes and generators, so that my mazes look different.

- When I pick a generator that cannot work on the grid, then it is greyed out with the reason.
- When I pick `a-star` as a generator, then its heuristic picker shows under **Method** and it asks for a goal.
- When I pick a labyrinth such as `classical` on a circular grid, then I get one path, without junctions, from the
  edge to the centre.
- When I choose `ammann-beenker`, then its picture shows the square and 45° rhombus tiling and supported generators
  make passages using the cells that share tile edges.
- Requirements: FR-MOD-2, FR-MOD-12, FR-GEN-2, FR-GEN-6, FR-GEN-10, FR-GEN-16.
