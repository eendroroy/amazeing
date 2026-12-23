## graphify-rs

This project has a graphify-rs knowledge graph in `graphify-out/` (ignored by git). Run these from the repository root.

Rules:
- Before answering architecture or codebase questions, query the graph instead of reading GRAPH_REPORT.md, wiki/ or raw doc files in full:
  `graphify-rs query --graph graphify-out/graph.json "<question>"` (`--budget <tokens>` to cap output, default 2000; `--dfs` for deep paths)
- Overview: `graphify-rs stats graphify-out/graph.json`
- Open source/doc files only at ranges the query points to; never read whole docs to search
- After modifying code files in this session, run `graphify-rs build --path . --output graphify-out --no-llm --update` to keep the graph current (fast, AST-only, ~2-5s)

## Search
- `rg` only (no `grep -r`, `find`, `fd`, `ls -R`). Files: `rg --files -g '<glob>' <path> | head -n 30`.
- Locate `rg -l`, count `rg -c`, show `rg -n -m 5 -M 200 'pat' <path> | head -n 30`. `-F` literal, `-w` word, `-C 3` context.
- Always scope (path/`-t`/`-g`). >30 hits: narrow. Many patterns: `-e a -e b`.
- Structural: `ast-grep run -p '<pat>' -l rust <path> | head -n 30`. JSON: `jq`.
- Read ranges only (`sed -n 'a,bp'` / offset+limit). No `--no-ignore`/`-uu`.

## Cargo
- Check: `cargo check -q --message-format=short`. Lint: `cargo clippy -q --message-format=short -- -D warnings 2>&1 | head -n 40`.
- Test targeted: `cargo test -q -p <crate> <name> 2>&1 | tail -n 30`. Full suite only when asked.
- Fix first error, re-check. `cargo fmt`, never discuss format.
- Deps: `cargo tree -p <crate> --depth 1`. API: docs.rs, not registry sources.

## Docs
- Asked to update docs, or changed behaviour: read `docs/development/updating-docs.md` first (whole file) and follow it.
- Bare "update docs" = uncommitted work + commits since the last `docs:` commit.
- Facts from code or `--help`, never memory. Changelog: `## Unreleased` only, plain language.
- Stale text out of scope: report `file:line`, don't fix.
- Finish with `cargo check-docs`.

## Output: EXTREMELY MINIMAL
- Fragments, not sentences. No filler, hedges, praise, offers, preamble, recap, headers, tables, sources lists.
- Reply: 1 line, ≤10 words. Cap 3 lines; more only if asked or for blocker/risk/decision.
- Done: `done: <file:line> <change>`. Yes/no: answer + ≤8-word reason.
- No text between tool calls or progress notes. Never repeat file contents, plans, or code.
- Errors: `err: <cause> → <fix>`. Always report blockers, failed/skipped checks, risky actions.
- Questions: one line each, ≤12 words.
- Subagents: `file:line finding`, ≤3 lines.
- Plan saved: path + ≤2-line gist + open questions. Nothing else.
- Plan implemented: `<hash> <subject>` per commit, then deviations/skips/failed checks, one line each.
- Files written (plans, docs, commits): terse too; bullets, no prose padding.
- Wrap-up recap: ≤20 words.

## Tokens
- Never open target/, Cargo.lock, ~/.cargo/, *.rlib, logs.
- Batch calls; pipe noisy output to head/tail. Minimal diffs; no re-read after edit.
- Read only what the task needs; stop exploring once enough to act. Max ~80 lines per read.
- Don't re-read files or re-run commands already in context. Don't repeat passing checks.
- Prefer `Edit` over `Write` for existing files; never rewrite whole files for small changes.
- No subagents, plans or advisor unless asked or task is large. Ask instead of guessing wide.
- Keep thinking short; act directly when the next step is obvious.