#!/bin/bash
set -euo pipefail
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
export TMPDIR="$CARGO_TARGET_DIR/exact-text-bidi"
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=2 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
if [[ "${1:-}" == k ]]; then exec python3 oracle/standalone.py; fi
: "${RUST_TREE:?set RUST_TREE to the pinned Exact3 tree}"
exec python3 oracle/check.py "$@"
