#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${RUST_TREE:?Exact3 source root}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
export WORK="$(mktemp -d "$TMPDIR/playtest.XXXXXXXX")"
exec python3 -B oracle/check.py "$@"
