# US-31. Make a maze with no edge

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Building

As a puzzle maker, I want a maze whose edges join, so that a walk can leave one side and come back on the other.

- Given a square, hexagon or triangle grid, when I pick Wrap: Cylinder or Torus, then the new grid's left and right
  edges join, and for a torus the top and bottom too.
- When I generate, then passages cross the joined edges, and solving and playing take routes across them.
- Given a wrapped maze, then each passage across an edge has a coloured bar on both sides in the same colour, so I can
  see where it comes back; Seam marks hides them, and exports follow that choice.
- Given a wrapped maze, when a run comes near an edge, then its light and ripples go on at the far side.
- Given a size that cannot wrap, or another shape, then I am told why, or Wrap is off.
- When I share its maze code or save it, then the wrap goes with it.
- From the command line, `build --wrap` and `generate --wrap` do the same, and `export --no-seam-marks` leaves the
  marks out.
- Requirements: FR-MOD-9, FR-GEN-18, FR-CLI-5, FR-CLI-9, FR-VIS-6, FR-VIS-13, FR-SOL-3, FR-PLY-13.
