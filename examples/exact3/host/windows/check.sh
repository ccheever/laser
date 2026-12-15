#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/windows-check"
mkdir -p "$TMPDIR"
exec python3 oracle/check.py "$@"
