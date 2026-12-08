# View panel plan

Move everything in the **View** menu into a panel on the right of the canvas. A toggle button opens and closes it.
The settings stay one click away while you watch the maze, and changes show at once instead of behind a menu that
closes.

## Summary

- **Toggle:** the menu bar's **View** entry becomes a button that opens and closes the panel; **V** does the same.
  Open or closed is remembered between sessions.
- **Panel:** a resizable right panel (about 240 pt) with four sections: **Theme** as preview cards, **Walls**
  (perimeter, thin walls, wall thickness), **Heatmap** as a segmented control, and **Effects**, ready for the
  controls in `plan/effects-redesign.md`.
- **Narrow windows:** no right panel; the same sections appear as a third **View** tab in the bottom sheet.
- **Code:** a new `src/gui/view_panel.rs` takes over from `view_menu`; settings, presets and caches behave as now.
- Implemented: the panel, toggle, `V`, theme cards, heatmap switch and the narrow sheet's View tab.

## Today

`view_menu` in `src/gui/menus.rs` holds:

| Item | Kind | State |
|---|---|---|
| Perimeter | checkbox | `style.show_perimeter` |
| Thin walls | checkbox | `style.thin_walls` |
| Wall thickness | slider, enabled with thin walls | `style.wall_width` |
| Heatmap | submenu: off, visit order, distance | `forms.solve.heatmap`; a change re-solves |
| Theme | submenu: `custom` when given, then the 13 themes | `style.theme`, through `set_theme` |
| Effects | submenu of six checkboxes | `style.effects` |

Layout in `frame()` (`src/gui/mod.rs`): a top menu bar, then on a wide window the left **side** panel (Build and
Solve) and the left **tools** strip, a bottom status panel, and the canvas in the middle. A narrow window (under
`NARROW`, 700 pt) swaps the left panels for a tool row on top and a bottom sheet.

## Design

### The toggle

- The **View** entry in the menu bar stops opening a menu and becomes a toggle button in the same place, so File,
  Edit, View stay where people expect them. It is drawn selected while the panel is open.
- Shortcut **V** (free today) toggles it; listed in the Shortcuts window and `docs/gui.md`.
- Hover text: "Show or hide the view settings (V)".

### The panel

`egui::Panel::right("view")`, added in `frame()` after the left panels and before the bottom panel, so the canvas
keeps the space between them.

- Default width about 240 pt, resizable between 200 and 360 pt, like the side panel.
- Open or closed is remembered with the other settings (`Settings` in `src/gui/settings.rs`), and in a browser in
  local storage, as the theme is.
- Opening and closing slides over about 150 ms (`ctx.animate_bool`), and the canvas keeps the maze fitted while
  **Fit** is on, so the maze resizes smoothly rather than jumping.
- The panel scrolls if the window is short, with a small top margin so hover outlines are not clipped (as the side
  panel's `FORM_TOP`).

Sections, each a heading over its controls, in this order:

1. **Theme**: a grid of swatches, one per theme: a small rounded card filled with the theme's background, with dots
   in its open, start and goal colours and the name below. The chosen card is outlined in the accent. `custom` comes
   first when given. Faster to scan than 13 radio buttons, and it previews each theme.
2. **Walls**: Perimeter, Thin walls, and Wall thickness under Thin walls, disabled without it.
3. **Heatmap**: a segmented control (`look::segmented`): Off, Visit order, Distance. A change re-solves, as now.
4. **Effects**: today's six checkboxes, and later the controls from `plan/effects-redesign.md` (Light, Lens, Ripple,
   Strength, and the Along the run group). This section is written to grow, as its own function.

Each section is a function on `App` in a new `src/gui/view_panel.rs`, so `menus.rs` loses `view_menu` and the
panel can be laid out and tested alone.

### Narrow windows

- The right panel does not fit beside the maze under 700 pt. There the toggle opens the same sections as a third
  tab of the bottom sheet, **View**, beside Build and Solve. The sheet already scrolls and folds.
- The tab row's segmented control takes three names; the sheet's **Settings** fold button keeps working.

### Interactions to keep

- Changing the heatmap re-solves, as `view_menu` does now.
- Picking a theme goes through `set_theme`, which also restyles the window.
- Presets save and load these settings unchanged: they live in `Style` and `forms`, which do not move.
- While comparing solvers, effects stay off, as now; the Effects section says so in its hover text.
- Thin-wall and theme changes invalidate the canvas caches exactly as the menu's changes do today.

## Steps

1. Add `Style::view_open` (default open on a wide window, closed on a narrow one), save it with the settings.
2. Add `src/gui/view_panel.rs` with the four section functions, moving the bodies out of `view_menu`.
3. Add the right panel to `frame()` on wide windows, and turn the menu bar's View entry into the toggle, with the
   **V** shortcut.
4. Replace the theme radio list with the swatch grid, and the heatmap radios with the segmented control.
5. Add the **View** tab to the narrow sheet.
6. Remove `view_menu`.
7. Update `docs/gui.md` (View section, Shortcuts, layout description) and `CHANGELOG.md`.

## Tests

- The toggle and **V** open and close the panel, and the state survives a restart (settings round trip).
- With the panel open, the canvas is narrower by the panel's width and the maze stays fitted.
- Every control in the panel changes the same state the menu changed: perimeter, thin walls, wall width, heatmap
  (and it re-solves), theme (and the window restyles), effects.
- On a phone-sized window there is no right panel; the sheet's View tab shows the same sections, and the existing
  phone layout test still leaves the maze most of the height.
- The theme grid shows `custom` only when a custom scheme was given.
