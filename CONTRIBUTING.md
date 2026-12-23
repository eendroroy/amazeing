# Contributing

[Back to the README](README.md)

Bug reports, ideas, sample mazes, themes, documentation and code are all welcome. Everyone taking part follows the
[code of conduct](CODE_OF_CONDUCT.md).

## Issues

[Open an issue](https://github.com/eendroroy/amazeing/issues/new/choose) with one of the templates:

- **Bug report**: give the version (`amazeing --version`, or "browser app" for the latest one online), where it
  happened (app, browser app or command line), and the steps. A **maze code** (Edit ▸ Maze code…) or the `.maze`
  file lets anyone make the same maze again, which is usually the quickest way to show a problem.
- **Feature request**: what you would like and what it would help with.
- **New algorithm, shape or theme**: what it is, a source if it is a known algorithm, and the shapes it works on.

Security problems go through the [security policy](SECURITY.md), not a public issue.

## Changes

1. Fork the repository and branch from `development`; `master` only takes releases.
2. Set up as the [developer guide](docs/development/README.md#setup) says: Rust 1.95 or newer, and for the browser app the
   `wasm32-unknown-unknown` target and Trunk.
3. Keep a pull request to one change. The developer guide shows the code layout and how to add a
   [generator or solver](docs/development/README.md#adding-a-generator-or-solver),
   a [theme](docs/development/README.md#adding-a-theme) or a [sample maze](docs/development/README.md#adding-a-sample-maze).
4. Run the checks. CI only runs when started by hand, so run them locally:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo clippy --target wasm32-unknown-unknown -- -D warnings
   cargo test
   cargo check-docs               # the docs against the app, and their links
   cargo bench --bench benchmarks -- --test
   cargo deny check               # advisories, licences, sources
   cargo cov                      # lines must stay at 90% or more
   ```

5. Open a pull request against `development` and fill in the template.

### What a change brings with it

- **Tests** for new behaviour. Panels, menus and the canvas can be tested without a window through
  `src/gui/frames/`.
- **Docs** that match: the [app guide](docs/reference/gui.md), the [command line guide](docs/reference/cli.md) or
  [Algorithms](docs/reference/algorithms.md). `cargo check-docs` compares the algorithm tables, shape families and
  README counts with the catalog.
- **Specs**: a change that adds, removes or alters behaviour updates the matching requirement in
  [docs/specs/requirements.md](docs/specs/requirements.md) and its user story under
  [docs/specs/stories](docs/specs/stories).
- **Shell completions**, after a command-line change:
  `UPDATE_COMPLETIONS=1 cargo test --lib shell_completions_are_up_to_date`.
- **Old files**: `tests/fixtures/compat/` keeps files, codes and presets of released versions; never edit one,
  and rewrite `golden.txt` (`UPDATE_GOLDEN=1 cargo test --lib compat`) only for a change the changelog names.
- **Seeds** keep their mazes: `tests/fixtures/seeds/golden.txt` fails a change that alters one; name it in a
  `- **Seeds**` changelog entry, then `UPDATE_GOLDEN=1 cargo test --lib seeds_keep`.
- **A changelog entry** at the top of [CHANGELOG.md](CHANGELOG.md), under **Added**, **Changed**, **Fixed** or
  **Removed**, written for users.

### Easy to break

The developer guide lists [rules that are easy to break](docs/development/README.md#rules-that-are-easy-to-break). The two
that matter most:

- **Seeds**: a generator change that reorders its random draws changes the maze behind every seed and maze code
  already shared. Compare mazes for fixed seeds before and after.
- **Public API**: a change to `pub mod maze` that breaks callers needs a **Breaking** changelog entry.

## Licence

By contributing, you agree that your work is released under the project's [AGPL-3.0 licence](LICENSE).
