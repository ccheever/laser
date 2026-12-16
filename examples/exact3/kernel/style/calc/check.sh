#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}"
export TMPDIR="$CARGO_TARGET_DIR/ks-tmp" CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B calc/oracle/joined.py
fi
if [[ ${1:-} != build ]]; then
    : "${RUST_TREE:?point RUST_TREE at the pinned Exact3 sources}"
fi
exec python3 -B calc/oracle/lane.py "$@"
