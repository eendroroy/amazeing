# Edit cells and terrain

[Guide](../guide.md) · [Try the example](../examples/detour.maze) · [Compare routes](05-comparison.md) · [Terrain rules](../reference/terrain.md)

## Pick the ends

Use **Build** to draw and **Solve** to experiment with endpoints on a finished maze. Wait for any watched build to finish first.

- **S** selects **Start**. Click an open cell. On a build draft you can select several starting cells for methods that accept them. Click a selected start again to remove it.
- **G** selects **Goal**. With **Start** active on desktop, **Shift-click** sets the goal directly.
- On **Solve**, use **F** and **Shift+F** to drag the start and goal respectively. Watch the route change after asking for a solve.
- **Edit → Clear start and goal** removes the selection. If a method needs a destination, pick a new one before starting it.

Coordinates use `row,column`, counted from zero. The upper-left cell of a square grid is `0,0`. Moving one cell right changes the column. Moving one cell down changes the row. Read **Cell** under the pointer to confirm an address before using it in a command.

## Paint on Build

Select a tool and drag across the cells to change. Where one drawing tool shows, the arrow beside it lists the others. Right-drag to pan on desktop.

- **O · Open** cuts plain passage through walls and clears terrain on painted cells. Hold **Shift** with this tool to block cells.
- **W · Wall** closes cells. Closing the only bridge between two areas can make the goal unreachable.
- **M · Mud** creates an open cell that costs 5 to enter.
- **A · Water** creates an open cell that costs 10 to enter.
- **E · Erase** restores plain ground on open cells and leaves walls intact. Use **Open** to remove a wall.

Use **Ctrl/Cmd+Z** to undo. Add **Shift** to redo. Save a separate copy before experimenting if you want to keep the original. Edits can remove the recipe needed for a maze code or generation GIF.

## Build a terrain experiment

1. Open [detour.maze](../examples/detour.maze) using **File → Open…** or drop it on the desktop window.
2. Choose **Solve**, set **Start** at `2,0` and **Goal** at `2,4`. The lower row contains water at `2,2`. Three walls in the middle row force any detour to use the top row.
3. Run BFS. Four moves take you through three plain cells and one water cell. The starting cell is free, so the total is `1 + 10 + 1 + 1 = 13`.
4. Run Dijkstra. The dry route goes up twice, right four times and down twice. Its eight moves cost 8.
5. Go back to **Build**, press **M** and paint the water cell. The direct route now costs 8. Either route is cheapest, even though their lengths differ.
6. Press **E** and clear the mud. Repeat the comparison. Both objectives now favour the direct route, costing 4.

## Repair a broken route

Run BFS on the same two cells. If it fails, check both ends are open, inspect the last wall you painted and reopen a connecting cell. Mud and water remain traversable. On a woven grid, check which passage runs underneath the other. On multiple floors, inspect stair links before editing walls.
