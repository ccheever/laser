#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
export PYTHONDONTWRITEBYTECODE=1
if [ -n "${RUST_TREE:-}" ]; then
    RUST_TREE=$(cd "$RUST_TREE" && pwd)
    export RUST_TREE
fi
if [ "${1:-full}" != k ]; then
    : "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}"
    mkdir -p "$CARGO_TARGET_DIR"
    CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
    export CARGO_TARGET_DIR
fi
mkdir -p "$LASER_CACHE_DIR"
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export LASER_CACHE_DIR
TMPDIR=$(mktemp -d "$LASER_CACHE_DIR/contract-analyze.XXXXXXXX")
export TMPDIR
printf '%s\n' "Work directory $TMPDIR"
exec python3 -B oracle/check.py "$@"
