# US-31. Make a maze with no edge

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Building

As a puzzle maker, I want a maze whose edges join, so that a walk can leave one side and come back on the other.

- Given a square, hexagon or triangle grid, when I pick Wrap: Cylinder or Torus, then the new grid's left and right
  edges join, and for a torus the top and bottom too.
- When I generate, then passages cross the joined edges, and solving and playing take routes across them.
- Given a size that cannot wrap, or another shape, then I am told why, or Wrap is off.
- When I share its maze code or save it, then the wrap goes with it.
- From the command line, `build --wrap` and `generate --wrap` do the same.
- Requirements: FR-MOD-9, FR-GEN-18, FR-CLI-9.
