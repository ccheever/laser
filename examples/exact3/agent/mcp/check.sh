#!/usr/bin/env bash
set -eu

# Resolve relative inputs before changing directory. Keep generated files,
# including the evidence for this run, outside the checkout.
if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR/mcp"
mkdir -p "$TMPDIR"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/laser-cache}"
if [[ "${1:-all}" != k ]]; then
    : "${RUST_TREE:=${EXACT3_BASE:?supply the pinned Rust workspace in RUST_TREE}}"
    export RUST_TREE="$(cd "$RUST_TREE" && pwd -P)"
fi
cd "$(dirname "$0")"
if ! command -v wasm-ld >/dev/null; then
    export PATH="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
fi
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null; then
    ln -sf "$(command -v wasm-ld)" "$TMPDIR/wasm-ld-$major"
    export PATH="$TMPDIR:$PATH"
fi
exec python3 -B oracle/run.py "$@"
