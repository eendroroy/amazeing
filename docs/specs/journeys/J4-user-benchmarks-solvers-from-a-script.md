# J4. User benchmarks solvers from a script

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md)

| Step | User does | The tool does |
|---|---|---|
| 1 | Runs `amazeing generate --rows 101 --cols 101 --seed 7 -o m.maze`. | Writes the maze and prints the seed. |
| 2 | Runs `amazeing report m.maze --start 0,0 --goal 100,100 --solver a-star --heuristic landmarks`. | Prints route, visited cells, time and maze measures. |
| 3 | Loops over solvers in a shell script. | Gives the same maze every time from the seed. |
| 4 | Gives a wrong cell by mistake. | Exits non-zero with a clear message. |
| 5 | Opens interesting cases with `amazeing solve m.maze --solver a-star,bfs --watch`. | Opens the app on the race. |
| 6 | Exports a GIF with effects for a report. | Writes the same GIF every time. |
