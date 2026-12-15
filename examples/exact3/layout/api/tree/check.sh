#!/usr/bin/env bash
set -euo pipefail
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to a scratch directory}"
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
if [[ ${1:-} != build ]]; then
    : "${RUST_TREE:?point RUST_TREE at the pinned Exact3 checkout}"
    export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
fi
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/layout-tree"
mkdir -p "$TMPDIR"
if [[ $# == 0 ]]; then
    python3 -Bu oracle/run_tree.py
    exec python3 -Bu oracle/limits.py
fi
if [[ $1 == limits ]]; then exec python3 -Bu oracle/limits.py; fi
exec python3 -Bu oracle/run_tree.py "$@"
