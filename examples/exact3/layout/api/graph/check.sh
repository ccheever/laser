#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh && -z ${LASER:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
if [[ ${1:-check} != build && -z ${RUST_TREE:-} ]]; then
    if [[ -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"
    elif [[ -n ${EXACT3_BASE:-} ]]; then export RUST_TREE="$EXACT3_BASE"
    fi
fi
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
set -u
cd "$(dirname "$0")"
export TMPDIR="$CARGO_TARGET_DIR/graph" CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR"
ulimit -c 0
exec python3 -Bu oracle/check.py "$@"
