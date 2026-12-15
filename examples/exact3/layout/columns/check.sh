#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh && -z ${LASER:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -u
cd "$(dirname "$0")"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/columns-check" CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR"
ulimit -c 0
exec python3 -Bu oracle/check.py "$@"
