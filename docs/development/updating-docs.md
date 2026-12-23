# Updating the documentation

[Documentation](../README.md) · [Developer guide](README.md) · [Contributing](../../CONTRIBUTING.md)

What to do when asked to update the docs, for people and coding agents.

## 1. Settle the scope

- **A change, page or topic is named:** cover that, on every page it touches ([map](#2-find-the-pages)).
- **Only "update docs":** cover recent changes, which are uncommitted work plus commits since the last `docs:` commit.

  ```sh
  git status --short
  git log --oneline "$(git log -1 --grep='^docs:' --format=%h)"..HEAD
  ```

  Read those diffs, list what a user or contributor would notice, then check each item against the map. Feature
  commits often update some pages and miss others. If nothing needs a change, say so and edit nothing.
- **"Audit" or "all docs":** go page by page from the [index](../README.md).

Stale text outside the scope stays as it is. Report it with its file and line.

## 2. Find the pages

Each fact has one home. Other pages link to its heading instead of repeating it.

| Folder or file | Reader's question | Holds |
|---|---|---|
| `README.md` | What is this? | Highlights, quick start, install |
| `docs/README.md` | Where is it? | The index of every section |
| `docs/guide.md`, `docs/guide/` | How do I do it? | Tasks in steps, with something to try |
| `docs/reference/` | What exactly does it do? | Every option, control, limit and guarantee |
| `docs/examples/` | Can I see it work? | Exercises with known results and their files, samples, videos |
| `docs/development/` | How is it built? | Code layout, checks, extension points, browser build |
| `docs/specs/` | What must it do? | Requirements, interface rules, journeys, stories |
| `CHANGELOG.md` | What is new for me? | Changes by version |

Plans go in `plan/`, never in `docs/`.

In the next table, and wherever a path below starts with `guide`, `reference`, `examples`, `development` or `specs`, it is
under `docs/`.

| What changed | Update |
|---|---|
| Any behaviour | Matching requirement in `specs/requirements.md`, its story in `specs/stories/`, `CHANGELOG.md` |
| Control, tab, menu or shortcut | `reference/gui.md` (keys also under Shortcuts), `specs/ui.md`, the guide chapter for the task |
| Command, option or exit code | `reference/cli.md`, `guide/10-cli.md` if a task uses it, [shell completions](README.md#shell-completions) |
| Generator or solver | `reference/algorithms.md` table and section, `guide/02-generators.md` or `guide/04-solvers.md` if worth picking, counts |
| Heuristic | `reference/algorithms.md` (Heuristics), `guide/04-solvers.md` |
| Shape | `reference/shapes.md` and its picture, shape list in `specs/requirements.md` (Terms), shape limits in `reference/algorithms.md`, counts |
| Theme | `reference/themes.md` picture and row, counts; steps in [Adding a theme](README.md#adding-a-theme) |
| Terrain or cell costs | `reference/terrain.md`, `guide/03-editor.md`, results in `examples/README.md` |
| Effect or view setting | `reference/gui.md` (Animations, Display and presets), `guide/06-view.md`, `specs/ui.md`, counts |
| Play, Snake or Mouse | `reference/gui.md`, `guide/07-play.md` |
| File format, code, link or preset | `reference/cli.md` (Maze files), `reference/gui.md`, `guide/08-files.md`, `development/web.md` (links) |
| Export or recording | `reference/gui.md`, `reference/cli.md` (`export`), `guide/09-export.md` |
| Sample maze | `examples/mazes.md`; steps in [Adding a sample maze](README.md#adding-a-sample-maze) |
| Browser-only difference | `development/web.md` (Differences from the desktop app) |
| Module, tool, check or release step | `development/README.md`; `CONTRIBUTING.md` and the pull request template if contributors run it |

Then search for the old name, key or number across `README.md`, `CONTRIBUTING.md` and `docs/`, since a fact may still be
repeated: `rg -n -F 'old text' README.md CONTRIBUTING.md docs -g '*.md'`.

## 3. Take facts from the app

Never write from memory, a plan or a commit message. Check:

| Fact | Source |
|---|---|
| Names on screen | `assets/language/English.toml` |
| Shortcuts | `src/gui/keys.rs`; tools in `src/gui/menus.rs`; Play in `src/gui/play.rs` |
| Commands and options | `cargo run -q -- <command> --help` |
| Generators, solvers, limits | `src/engine/catalog.rs`, `cargo run -q -- list generators` (or `solvers`) |
| Shapes, themes | `cargo run -q -- list shapes` (or `themes`) |
| Defaults, ranges, timings | The code that sets them |
| Results in an example | Run the command and copy what it prints |

Run every command you add or change. If the code and a requirement disagree, ask which is right; do not reword the
requirement to fit.

## 4. Write

- Plain, short sentences in the present tense. Say what the reader can do or see, then any limit.
- British spelling in prose (colour, centre, neighbour, grey). Names in code keep theirs (`--colors`).
- **Bold** for names on screen, as the English interface writes them. `Code` for keys, options, files and values.
- Menu paths use →: **File → Save as…**. Older text has ▸; change it only in lines you edit for another reason.
- Cells are `row,column`, counted from 0.
- Keep the page's own line wrapping, table style and order. Change the sentence that is wrong, not the whole section.
- Describe the app as it is now. "New", "now" and "no longer" belong in the changelog.
- Under the title, keep the row of links: **Documentation** first, then closely related pages.

**A new page** needs that row of links, an entry in [the index](../README.md) (a guide chapter goes in
[the feature guide](../guide.md) instead), and a link from a related page. Prefer a section on an existing page.

**A renamed heading or moved file** breaks links. Search for the old anchor or path in the docs, and for the path in
`src/`, `tests/`, `tools/` and `.github/`.

### Specifications

- A requirement row has an ID, the rule, a priority (Must, Should, Could or May) and a check (T, M or D).
- A new row takes the next free number in its group. Never renumber or reuse an ID; stories point at them.
- A story is `specs/stories/US-<next>-<slug>.md`: *As a …, I want …, so that …*, Given / When / Then criteria and a
  **Requirements** line. Add it to `specs/user-stories.md`. Extend a story that already covers the feature instead of
  adding one.

### Changelog

- Write only under `## Unreleased`. Released sections never change.
- Use **Added**, **Changed**, **Fixed** or **Removed**. Create the heading if it is missing.
- Write for people who do not code: what they can do or will notice, with no file paths or internals. Changes only
  developers notice go last, marked **For developers**.
- If the feature is itself unreleased, edit its entry rather than add a second one.
- A docs-only change needs no entry.
- **Seeds** and **Breaking** entries have [their own rules](README.md#rules-that-are-easy-to-break).

## 5. Redraw pictures

Never edit an SVG in `docs/assets/` by hand.

| Command | Draws | When |
|---|---|---|
| `cargo themes` | `docs/assets/themes/` | A theme or the theme preview changed |
| `cargo shapes` | `docs/assets/shapes/` | A shape, the default theme or the shape preview changed |
| `cargo mazes` | `docs/assets/mazes/` | To look at samples locally; ignored by git |

## 6. Check

```sh
cargo check-docs
```

It checks local links, anchors and image paths in `README.md`, `CONTRIBUTING.md`, `CHANGELOG.md` and `docs/`, the
algorithm tables, the shapes in each family, the README's counts and the theme pictures. When a table disagrees with the
catalog, fix the page, unless the catalog is wrong.

Check by hand what it does not:

- Counts outside the README: `reference/algorithms.md`, `reference/shapes.md`, `reference/themes.md`, `guide.md`,
  `guide/06-view.md`, `specs/requirements.md` and `specs/stories/US-20-pick-a-theme.md`.
- Shortcuts, options, defaults and control names.
- Whether shape pictures are current, and whether outside links work.

After a command-line or sample change, also run `cargo test --lib shell_completions_are_up_to_date` or
`cargo test --lib samples`.

## 7. Finish

- Read `git diff` once: only lines in scope changed, and no fact is now stated twice.
- Report the pages changed, anything not verified, and stale text found outside the scope.
- Commit only when asked. A commit of docs alone starts with `docs:`, which step 1 relies on.
