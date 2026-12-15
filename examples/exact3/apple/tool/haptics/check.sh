#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
: "${RUST_TREE:=$LANE_ROOT/rust}"
export RUST_TREE
exec python3 -B oracle/check.py "$@"
