# US-39. View cell-coloured walls

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Display

As a learner, I want a walls-only view that retains cell colours, so that I can follow terrain and a solve while seeing the boundaries.

- Given a blank grid, when I select **Walls only**, then faint outlines distinguish its blocked units; they disappear once the maze is generated or I draw by hand.
- Given an open cell, its interior shows a very dim tint of its current colour over the background. Blocked and void cells stay in the background colour.
- A boundary against a blocked or void neighbour or the outside uses the passage cell's full colour. Connected open neighbours have no shared wall. Cells with no closed boundary have no wall stroke.
- Switching between regular, Thin walls and Walls only views leaves the maze and editing history unchanged. Thickness applies to either wall view.
- Presets keep the view choice. SVG, PNG and solve/generation GIF exports follow it; `export --walls-only` selects the view on the command line.
- Requirements: FR-VIS-16, FR-VIS-17, FR-CLI-5.
