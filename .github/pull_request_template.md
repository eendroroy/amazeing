## What this changes

<!-- What the change does, for whom, and why. Link the issue it closes, if any. -->

## Kind

- [ ] Fix
- [ ] New feature
- [ ] New generator, solver, heuristic, shape, theme or sample maze
- [ ] Docs only
- [ ] Other

## Checks

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo clippy --target wasm32-unknown-unknown -- -D warnings`
- [ ] `cargo test`
- [ ] `cargo check-docs`
- [ ] `cargo bench --bench benchmarks -- --test`
- [ ] `cargo cov` stays at 90% or more

## Goes with it

- [ ] Tests for the new behaviour
- [ ] Relevant walkthroughs and reference pages updated ([documentation index](../docs/README.md))
- [ ] Requirement and user story updated under `docs/specs/`
- [ ] Shell completions regenerated, after a command-line change
- [ ] Changelog entry under Added, Changed, Fixed or Removed
- [ ] Mazes for fixed seeds unchanged, or the change says why not
