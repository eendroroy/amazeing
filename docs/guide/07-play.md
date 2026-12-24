# Play, Snake and Mouse

[Guide](../guide.md) · [Build a grid](01-build.md) · [Record a run](09-export.md)

## Walk to the goal

Make or open a maze. On **Solve**, choose distinct, connected open cells for the start and goal. Wait until the watched run ends, then choose **Play**. This begins a timed walk and clears the race view.

- Move with arrow keys or **WASD**. On angled grids use a combination of directions, or tap a neighbouring open cell to choose precisely.
- **F · Fog** limits vision to places you have visited and their neighbours.
- **H · Hint** highlights the next cell until you move. Each successful hint adds five moves to the score calculation.
- **N · Again** restarts. **Esc · Stop** exits. Switching away from Solve or changing the maze can end play.

**Moves** counts steps. **Shortest** gives the shortest walk. For a fixed maze, score is the shortest move count divided by moves plus five per hint, capped at 100%. A 20-move optimum completed in 25 moves with one hint scores about 67%. A higher score beats a lower one. Time breaks a tie. Personal bests require a maze code.

## Keep changing

**C** toggles **Keep changing** in Play and Snake. Each swap opens one passage and closes another. Exactly one route remains between any two rooms. **Changes a second** ranges from 1 to 30, starts at 5 and is shared between both modes. It controls passage changes independently of snake speed.

### Check the layout

Open [shift.maze](../examples/shift.maze) or [build a suitable grid](01-build.md#tune-the-route). If the checkbox is disabled, inspect its reason.

- **Room layout required** — use a square grid with one floor, no wrap and no tunnels. Choose Wilson or Origin shift so rooms and intervening walls line up.
- **Loops** — turn off extra loops, braiding and alternate routes, then regenerate. Check **Loops** in statistics.
- **Separate pieces** — reconnect isolated rooms or regenerate. Zero loops alone cannot tell you whether every room is reachable.

The app changes a temporary copy. Press **C** again to freeze the current layout while continuing the session. The status under the pointer follows the visible walls. [Saving and sharing](08-files.md#what-survives-a-changing-run) use the original layout.

### Walk while the route changes

1. Open [shift.maze](../examples/shift.maze). In **Solve**, select `0,0` and `16,24`. BFS gives 45 path cells, or 44 moves.
2. Start **Play**. Press **C**, set **Changes a second** to 2 and stay still. After the first swap, **Steps left** tracks the shortest remaining walk. It can rise or fall as the route changes.
3. Press **H** once. The hint follows the new next cell without counting another request. The start, goal and your current cell stay open. With or without fog, your trail disappears on closed passages and returns if they reopen.
4. Press **N** to restart from the original layout with the current changing setting. **Esc** ends Play and restores the original. Once the layout has changed, the run earns no score or personal best, even if you later switch changes off.

## Feed the snake

1. Make a maze and open **Snake**. Choose a solver and set **Longest** to a maximum length between 3 and 200 cells.
2. Click or tap open cells to place food. **F** drops random reachable food. At most ten pieces can be on the maze.
3. Enable **Show next path** to see the immediate target or **Show all paths** for the proposed sequence. The snake chooses a nearest target at each stage. The sequence can change when food is added.
4. Press **Start**. Follow **Food**, **Eaten**, **Steps** and **Length**. A piece marked out of reach may lie in a disconnected region. Try clearing the food and pressing **F**.
5. For continuous feeding, enable **Keep dropping food**. Set **Seconds** between drops from 0.5 to 30 and **Up to** for the number waiting at once.
6. **Stop** ends new drops and lets the snake eat what remains. **Esc** clears food. When recording, allow the final route to finish.
7. With several pieces waiting, turn on **View → Effects → Ripple**. Each ring starts from the piece the snake is going for.

Try three food pieces at different branch tips. Add a fourth near the snake and watch which target becomes next.

### Snake on a changing maze

1. Open [shift.maze](../examples/shift.maze) and select **Snake**. Enable **Show next path**. Place food far from the head and turn on **Keep changing** with **C**. The snake starts on the selected start or the first open cell.
2. Before pressing **Start**, watch the route preview. If a closing passage cuts the path, the snake plans again. Its body, the cell its tail is leaving and the food stay on open ground. With **Show all paths**, a later leg can change even when the next target stays the same.
3. Press **Start**, then **Space** to pause while moving. Pausing freezes both movement and wall changes. Press **.** to move one cell and advance the changes due for that step. At a low change rate, several steps can pass between swaps.
4. Press **,** while paused to restore the previous move, including the snake, food and walls. The history holds up to 2,000 moves. Resume with **Space** to continue from the displayed layout.
5. **Stop** ends feeding. The maze can still change while waiting for food, while finishing the remaining food and after the snake stops. Press **C** to hold the current walls. Press **R** to reset to the original maze, or leave the tab to discard the temporary layout.

## Run a micromouse contest

Open **Mouse**. Use **New** with a room count per side to create a contest maze, or **Open map…** to load a compatible text drawing. On desktop, use **Maps** to choose a folder and filter maps by name. Room counts refer to rooms, while a maze grid also includes cells for walls.

1. Select **Explore with → Auto**. Auto explores by flood fill and continues until a shorter route is ruled out.
2. Enable **Only what the mouse knows** to hide undiscovered wall information. Enable **Best route so far** to track the shortest known route.
3. Choose **Start**. Follow **Exploring**, **Going back** and **Speed run**. The mouse learns the maze, returns to the start and runs its best known route.
4. Compare rooms visited and turns across explorers on the same map. Use **Space** to pause, **.** or **,** to step and **R** to reset. **Stop** ends the run at its current position.
5. Choose **Text**, or press **T**, to watch the same run on the characters of the map file. **Maze** brings the drawing back.
6. Turn on **View → Effects → Reveal** to see what the mouse learns at each step. A wall lights up as it is first seen, an opening at its two sides.

The contest checklist tests whether every room is reachable, the start has three walls, the goal has one entrance, its 2 × 2 rooms are open inside, each outside post touches a wall and following a wall fails to reach the goal. A map can load without passing every check.

If an explorer circles or gives up, retry with Auto. For an unsupported maze, start with **Mouse → New**. A regular square grid drawn freehand may lack the required room-and-wall structure.
