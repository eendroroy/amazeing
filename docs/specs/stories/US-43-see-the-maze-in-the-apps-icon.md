# US-43. See the maze in the app's icon

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Display

As a player, I want the app's icon to look like the maze I have open, so that the app feels like mine.

- Given **App icon** at **Follows the maze**, when I pick a theme, then the icon takes its colours a moment later; a theme from `--colors` or a link works too.
- When the maze's shape changes, then the icon shows cells of that shape, or hexagons where the shape is too fine for an icon.
- When I step through themes quickly, then the icon changes once, at the last.
- Given **Fixed**, then the icon is the usual one and stays so; the choice is kept between launches.
- When I close the app, then its icon is the usual one.
- Given Wayland, where a window cannot change its icon, then the setting is not shown.
- Requirements: FR-VIS-18.
