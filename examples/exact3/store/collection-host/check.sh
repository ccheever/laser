#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${RUST_TREE:?point RUST_TREE at the Exact3 pin}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/collection-host-tmp"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
