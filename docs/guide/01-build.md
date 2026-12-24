# Build and shape a maze

[Guide](../guide.md) · [Generator reference](02-generators.md) · [Drawing tools](03-editor.md)

## Control what changes

1. Open **Build → Maze**. Choose the shape and size before picking endpoints. A new grid can replace the current drawing.
2. Set **Seed** to `42` and enable **Keep**. Choose **DFS**. Use **Watch** for the carving sequence or **Generate** for the finished maze.
3. Leave the start unset to begin near the middle. With no goal, the usual destination is a farthest reachable cell. For a particular route, mark both ends on the draft.
4. Change one setting and rebuild. To compare solvers, keep the finished grid and switch to **Solve** instead of rebuilding.
5. Use **Defaults** for a single settings group. Save a [preset](08-files.md#presets) before resetting a combination you like.

A seed repeats the random choices for the same inputs and implementation. Record shape, size, options, ends and method as well. Where **Layout seed** appears, keep it fixed to preserve the cell layout while experimenting with carving.

## Choose a shape

Start with the [illustrated shape catalog](../reference/shapes.md#the-shapes). Use the identifier under each picture with `--shape`. **Size** is rows × columns. **Fill** adjusts proportions to the canvas while keeping roughly the same cell count; `F` does the same with the settings closed.

- Compare `square`, `triangle` and `hexagon` with DFS. Count the choices a walker can make at a fully open cell.
- Try `brick` and `basketweave` for interlocking patterns. Use the separate **Weave** setting on a supported grid to add tunnels.
- Compare `cairo` with `trihexagonal`. Watch how the mix of cell types affects the number of neighbours.
- Try `circular` for rings. The smaller dimension sets the diameter. For an irregular boundary try `voronoi`, `penrose` or `ammann-beenker` and press **Fit**.

## Change how cells connect

- **Wrap → Cylinder** joins left and right edges. **Torus** also joins top and bottom. Try 24 × 32 with square, hexagon or triangle. Enable **Seam marks** in View to pair exits by colour.
- Every wrapped grid needs at least four columns. For a torus use at least four square rows, an even number of hexagon rows from four, or a multiple of four triangle rows from eight.
- **Floors** stacks flat square or hexagon grids. **Stairs per floor** sets links between adjacent floors. Start with one, then try two to add loops. Use **Page Up** and **Page Down** to inspect floors.
- **Weave** invites tunnels under straight passages on flat square or hexagon grids. A crossing can carry two separate routes. A visual intersection alone does not permit turning.
- **Symmetry → Mirrored** reflects one half left to right. **Half turn** rotates it 180°. Use a whole, unwrapped, single-floor grid without weave or an outline. For a half turn make at least one dimension odd. Move endpoints off the middle line if refused. Some tilings cannot match across the chosen axis.

## Shape the outer boundary

On one flat floor, choose **Outline**. A circle outline cuts an existing tiling into a disk. The `circular` cell shape builds rings.

- Start with **Heart**, **Star** or **Circle**. Increase the grid size if narrow parts disappear.
- For **Text**, enter up to 24 characters. Use short, thick letterforms and inspect the remaining connected area.
- For **Picture**, choose a PNG with a dark, connected subject against a light background. Dark pixels become the maze. Disconnected pieces can be dropped. Thicken bridges or simplify the image if details vanish.
- Use **Remove** to clear a picture mask, including one loaded through a preset.

## Tune the route

For [Keep changing in Play or Snake](07-play.md#keep-changing), start with **Square**, 17 rows × 25 columns, **Origin shift**, seed `42` and **Keep** enabled. Leave the ends unset and use a single unwrapped floor. Set alternate routes, extra loops, braid, sparse and weave to zero. Choose **Watch** to see the initial tree and the passage swaps. After generation, press **C** in Play or Snake to continue changing the finished maze.

- **Alternate routes** asks for up to ten additional start-to-goal routes where space permits. Zero requests no extra protected routes. Loops and braiding can still create alternatives.
- **Extra loops** opens additional connections. **Braid** connects a share of dead ends. Use the latter when reducing forced reversals matters.
- **Sparse** trims from dead ends to leave more wall. Inspect the number of open cells after each change.
- **Terrain** adds mud and water to a share of open cells. Compare BFS and Dijkstra to see whether the added cost changes the preferred route.

## Target a difficulty

**Any** accepts the result. Turn off **Keep** to let the app try up to 32 seeds for a target. A miss can return a nearby result. Record the actual seed and score shown.

- Easy covers 0–46, Medium 47–52, Hard 53–59 and Expert 60–100.
- Difficulty estimates the walk between the chosen ends. Moving an endpoint can change it on an identical grid.
- For a fair before-and-after comparison, keep the endpoints fixed and inspect turns, branches and route length alongside the score.
