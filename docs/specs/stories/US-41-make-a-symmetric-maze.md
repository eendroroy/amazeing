# US-41. Make a symmetric maze

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Building

As a puzzle maker, I want a maze whose halves match, so that it looks designed and prints well.

- Given a flat grid, when I set Symmetry to Mirrored or Half turn and generate, then the two halves match cell by
  cell and one doorway in the middle joins them.
- Given a maze without loops, then symmetry adds none.
- When I pick no ends, then the start is in one half and the goal in the other.
- When I watch the build, then both halves grow together.
- Given a shape whose edge cells do not all match, then those without a match are left out before I pick a start or
  goal.
- Given a shape that can only be mirrored, or only turned, then the other is greyed and says why.
- Given a wrapped grid, floors, an outline or weave, then Symmetry is off and says why.
- Given a square grid with an even number of rows and columns, then Half turn is refused with the reason.
- When I share its maze code or keep a preset, then the symmetry goes with it.
- Requirements: FR-GEN-23, FR-CLI-14.
