#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}" "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
if [ "${1:-}" != k ]; then
    export RUST_TREE="${RUST_TREE:-../../../../rust}"
fi
export TMPDIR="$CARGO_TARGET_DIR/exact-fs-oracle"
mkdir -p "$TMPDIR"
exec python3 -B oracle/run.py "$@"
