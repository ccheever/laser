#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B properties_text/oracle/run.py --joined
fi
export KS_GROUP=properties_text
if [[ ${1:-} == combined ]]; then shift; exec ./check.sh "$@"; fi
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export TMPDIR="$CARGO_TARGET_DIR/ks-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${1:-} == imports ]]; then exec python3 -B properties_text/oracle/imports.py; fi
if [[ $# == 0 ]]; then python3 -B properties_text/oracle/imports.py; fi
exec python3 -B properties_text/oracle/local.py "$@"
