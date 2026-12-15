#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
else
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/exact3-clocks-target}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/clocks"
mkdir -p "$TMPDIR"
if [[ "${1:-}" == mutations ]]; then exec ./oracle/mutate.sh; fi
exec python3 -B oracle/check.py "$@"
