#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/plan-values-scratch"
mkdir -p "$TMPDIR"
if [[ "${1:-}" != build ]]; then
    : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
    export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
    cd "$RUST_TREE"
    export PLAN_RUSTC="$(command -v rustc)"
fi
exec python3 "$here/oracle/check.py" "$@"
