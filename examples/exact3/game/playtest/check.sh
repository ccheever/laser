#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
: "${RUST_TREE:?Exact3 source root}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
export WORK="$(mktemp -d "$TMPDIR/playtest.XXXXXXXX")"
export RUST_TEST_THREADS=2
if [[ ${1:-} != audit ]]; then
    python3 -B oracle/check.py "$@"
fi
if [[ ${1:-} != bench ]]; then
    python3 -B oracle/audit.py
fi
