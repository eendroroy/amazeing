# US-33. Print a worksheet

[User journeys and stories](../user-stories.md) · [Requirements](../requirements.md) · Area: Files and sharing

As a teacher, I want a page of mazes to print, with the answers on later pages, so that I can hand out a worksheet.

- When I run `generate --count 12 --per-page 2x2 --solution -o sheet.pdf`, then I get three pages of four mazes and
  three pages of their routes.
- Given a printed maze, then its code and QR code under it open the same maze in the window.
- When I export a maze file to `.pdf`, with `--start`, `--goal` and `--solution`, then its route follows on the next
  page.
- Given A4 or Letter paper, then `--paper` fits the page to it.
- When I set **Mazes** to 12 and **A page** to 2 × 2 in **Printable sheet…** and tick **Solution pages**, then I get the
  same worksheet from the window or the browser, made from my Build settings.
- Given a maze I drew, when I print one maze, then it prints without a maze code or QR code.
- Given another output, then the sheet options are refused with the reason.
- Requirements: FR-CLI-11, FR-FIL-12.
