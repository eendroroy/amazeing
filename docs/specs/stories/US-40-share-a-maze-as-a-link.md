# US-40. Share a maze as a link

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Files and sharing

As a teacher, I want to send a link to a maze, so that others open the same maze in a browser without a file.

- Given a maze made from a plain grid, when I press **Maze code ▸ Copy link**, then a link with its code after `#code=`
  is on the clipboard: to this page in the browser, to the published browser version on the desktop.
- Given that link, when someone opens it, then the browser version starts on the same maze: shape, size, seed and ends.
- Given that link, when it opens, then my chosen solver is picked and my built-in theme shown; their own theme is back
  the next time they open the app without the link.
- Given a link with no solver or theme, or one the app does not know, then theirs stay.
- Given a link whose code does not read, when it opens, then the code box shows the code and what is wrong with it.
- While I edit the code, for a maze without a code, or when the link would be over 2000 characters, **Copy link** is
  off and says why.
- Requirements: FR-GEN-13, FR-GEN-22.
