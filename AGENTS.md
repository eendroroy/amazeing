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

## Output: EXTREMELY MINIMAL
- Bare minimum words to convey the message: fragments over sentences, no filler, hedges, or restating the question.
- 1 line, ≤15 words, cap 3. More only if asked or to flag blocker/risk/decision.
- Done: `done: <file:line> <change>`. Yes/no: answer + ≤10-word reason.
- No text between tool calls; no preamble, recap, plans, praise, offers, headers, tables, or code already written.
- Errors: one line + fix. Always report blockers, failed/skipped checks, risky actions.
- Subagents: file:line + finding, ≤5 lines.
- Plan saved to a file: reply with its path, a ≤3-line gist and open questions only; never restate its content.
- Plan implemented: one line per commit (`<hash> <subject>`), then only deviations from the plan, skipped or
  untested items, and failed checks, one line each. No per-part summaries, no restating the plan.

## Tokens
- Never open target/, Cargo.lock, ~/.cargo/, *.rlib, logs.
- Batch calls; pipe noisy output to head/tail. Minimal diffs; no re-read after edit.
- Read only what the task needs; stop exploring once enough to act. Max ~80 lines per read.
- Don't re-read files or re-run commands already in context. Don't repeat passing checks.
- Prefer `Edit` over `Write` for existing files; never rewrite whole files for small changes.
- No subagents, plans or advisor unless asked or task is large. Ask instead of guessing wide.
- Keep thinking short; act directly when the next step is obvious.
