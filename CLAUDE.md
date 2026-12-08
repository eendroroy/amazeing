## graphify
Graph: graphify-out/. Use it first for symbols and code structure; use rg for everything else. Include this rule and the Search rules in subagent prompts.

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

## Search (when graphify doesn't fit or returns nothing)
Use for: string literals, error messages, config keys, comments, TOML/YAML, macros.
- Use `rg`, never `grep -r`. Find files with `rg --files -g '<glob>' <path> | head -n 30`, never `find`, `fd` or `ls -R`.
- Locate files first: `rg -l 'pat' -t rust`. Count if broad: `rg -c 'pat'`.
- Then show matches: `rg -n -m 5 -M 200 'pat' <path> | head -n 30`
- Literal text: `rg -F`. Whole word: `rg -w`.
- Need context: `rg -n -C 3 'pat' <file>` instead of reading the file.
- Always scope by path, `-t` or `-g`. Over 30 hits: narrow the pattern, don't page through.
- Combine patterns in one call: `rg -n -e 'a' -e 'b' <path>`
- Structural patterns: `ast-grep run -p '$X.unwrap()' -l rust <path> | head -n 30`
- JSON: `jq '<filter>'`, never print the whole file.
- Read ranges: `sed -n '40,80p' <file>` or Read with offset/limit.
- Don't use `--no-ignore` or `-uu` (pulls in target/ and graphify-out/).

## Cargo
- Verify with `cargo check -q --message-format=short`, not `cargo build`.
- Lint: `cargo clippy -q --message-format=short -- -D warnings 2>&1 | head -n 40`
- Tests: run targeted only. `cargo test -q -p <crate> <name> 2>&1 | tail -n 30`. Full suite only when asked.
- Fix the first error, re-check; don't dump all errors.
- Format: `cargo fmt` (never discuss formatting).
- Dependency info: `cargo tree -p <crate> --depth 1`, not Cargo.lock.
- Std/crate API: check docs.rs or ask; don't read ~/.cargo/registry sources.

## Output style: EXTREMELY MINIMAL (applies to every reply)
- Default reply: 1 line, max 15 words. Cap 3 lines. Exceed only when absolutely necessary (I ask for detail, or brevity would hide a blocker, a risk or a decision I must make), and then use the fewest lines that work.
- Task done: `done: <file:line> <what changed>`. Nothing else.
- Question: answer only. Yes/no questions get yes/no plus a reason of 10 words or fewer.
- Zero text between tool calls.
- No preamble, recap, plans, praise, offers, next steps, headers or tables.
- Don't print code or diffs you already wrote to files. Refer by file:line.
- Fragments OK. Drop articles/filler.
- Errors: the one relevant line + fix.
- Always report, even when terse: blockers, failing or skipped checks, destructive or risky actions.
- Subagents: return file:line + finding only, max 5 lines.

## Token budget
- Never open target/, Cargo.lock, ~/.cargo/, *.rlib, logs.
- Batch independent tool calls; pipe noisy output through `| tail` / `| head`.
- Edits: minimal diffs; don't re-read a file after editing.