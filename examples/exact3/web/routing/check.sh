#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/web_routing_suite"
export CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
mode=${1:-check}
if [[ "$mode" == check ]]; then
    result=0
    python3 -B oracle/check.py check || result=$?
    python3 -B oracle/check.py siblings || result=$?
    exit "$result"
fi
python3 -B oracle/check.py "$mode"
