#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
if [[ -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
else
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
    if [[ -z "${CARGO_TARGET_DIR:-}" ]]; then
        CARGO_TARGET_DIR=$(mktemp -d)
        export CARGO_TARGET_DIR
    fi
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
fi
export CARGO_NET_OFFLINE=true
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/surfaces"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
