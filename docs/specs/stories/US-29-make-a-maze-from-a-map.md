# US-29. Make a maze from a map

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Building

As a puzzle maker, I want to turn a screenshot of my town's map into a maze, so that friends can race across streets
they know.

- When I switch Build to **Map** and open a picture of a map, then its streets show on the canvas as a maze to solve,
  from one of the two cells farthest apart to the other.
- When I change a setting, the shape or the size, then the streets show again at once; once I have edited them, I am
  asked first.
- When I draw walls or solve, then the street maze works like any other.
- When I choose **From map** under Generate's Ground, then **Generate** carves a maze inside the streets or over the
  land with the chosen method.
- When the roads are not found, then **Tune** lets me pick road, water, wall and mud colours on the picture and see
  what was read.
- When my map draws grey roads on near-white, then **Grey roads** finds them, and **Detail** leaves out the minor
  streets that would run together.
- When I want to compare, then the picture shows faintly over the maze.
- When I have no picture, then I can search my town on OpenStreetMap and fetch its streets instead.
- Requirements: FR-GEN-17, FR-GEN-18, FR-GEN-19.
