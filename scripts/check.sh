#!/usr/bin/env bash
# Runs the checks of .github/workflows/ci.yml locally (CI runs only when started by hand).
# Usage: scripts/check.sh [--fast]   --fast skips the test suite and the benchmark run.
set -uo pipefail

cd "$(dirname "$0")/.." || exit 1

fast=0
for arg in "$@"; do
    case "$arg" in
        --fast) fast=1 ;;
        -h | --help) sed -n '2,3p' "$0" | sed 's/^# //'; exit 0 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

failed=()

step() {
    local name="$1"
    shift
    printf '\n==> %s\n' "$name"
    if ! "$@"; then
        failed+=("$name")
    fi
}

# CI installs the latest stable; an older local clippy can miss new lints.
# Clippy reports 0.1.N for Rust 1.N; `rustup check` names the newest stable (needs the network).
local_clippy=$(cargo clippy --version 2>/dev/null | awk '{split($2, v, "."); print v[3]}')
stable_minor=$(rustup check 2>/dev/null | awk '/^stable/ {for (i = 1; i <= NF; i++) if ($i ~ /^[0-9]+\.[0-9]+\.[0-9]+$/) v = $i} END {split(v, p, "."); print p[2]}')
if [ -z "$local_clippy" ]; then
    echo "warning: clippy not found; run: rustup component add clippy" >&2
elif [ -z "$stable_minor" ]; then
    echo "warning: could not read the latest stable Rust (offline?); clippy is for Rust 1.$local_clippy" >&2
elif [ "$local_clippy" -lt "$stable_minor" ]; then
    echo "warning: clippy is for Rust 1.$local_clippy, latest stable is 1.$stable_minor; run: rustup update stable" >&2
fi

if ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    echo "warning: wasm32-unknown-unknown missing; run: rustup target add wasm32-unknown-unknown" >&2
fi

step "fmt" cargo fmt --check
step "clippy (native)" cargo clippy --all-targets -- -D warnings
step "clippy (wasm32)" cargo clippy --target wasm32-unknown-unknown -- -D warnings
if [ "$fast" -eq 0 ]; then
    step "test" cargo test
    step "bench (test mode)" cargo bench --bench benchmarks -- --test
fi

echo
if [ "${#failed[@]}" -eq 0 ]; then
    echo "all checks passed"
else
    echo "failed: ${failed[*]}"
    exit 1
fi
