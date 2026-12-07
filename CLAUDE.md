## graphify
Graph: graphify-out/. Use it BEFORE any grep/read. Include this rule in subagent prompts.

Lookup (returns file:line, read only those lines):
- `graphify def|callers|callees|tests NAME` (`--depth N` for transitive)
- `graphify chain FROM TO` · `graphify path A B` · `graphify importers FILE` · `graphify outline FILE`
- `graphify query "<q>"` cross-crate feature · `graphify explain "<concept>"` · `graphify section "<md heading>"`

Rules:
- `callers` already cross-checks rg, so don't re-grep.
- Never read whole files; use `outline` then targeted line ranges.
- GRAPH_REPORT.md / wiki/index.md: only for architecture questions.
- After edits: `graphify update .`
- Don't read or diff graphify-out/ (gitignored).

## Cargo
- Verify with `cargo check -q --message-format=short`, not `cargo build`.
- Lint: `cargo clippy -q --message-format=short -- -D warnings 2>&1 | head -n 40`
- Tests: run targeted only. `cargo test -q -p <crate> <name> 2>&1 | tail -n 30`. Full suite only when asked.
- Fix the first error, re-check; don't dump all errors.
- Format: `cargo fmt` (never discuss formatting).
- Dependency info: `cargo tree -p <crate> --depth 1`, not Cargo.lock.
- Std/crate API: check docs.rs or ask; don't read ~/.cargo/registry sources.

## Output style
- Max 1–3 short lines per reply unless asked for detail.
- No preamble, recap, plans, or "let me…" narration between tool calls.
- Fragments OK. Drop articles/filler. Code > prose.
- After a task: only what changed + any blocker. Nothing else.
- Errors: show the one relevant line, not the full output.

## Token budget
- Never open target/, Cargo.lock, ~/.cargo/, *.rlib, logs.
- Batch independent tool calls; pipe noisy output through `| tail` / `| head`.
- Edits: minimal diffs; don't re-read a file after editing.