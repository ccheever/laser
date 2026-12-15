#!/usr/bin/env bash
if [[ -n "$LANE_ROOT" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
: "$LASER" "$LASER_LEAN_CHECK" "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR/webprojection"
export CARGO_PROFILE_DEV_DEBUG=0
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
python3 -B oracle/check.py "$@"
if [[ $# -eq 0 || "$1" == check ]]; then
    rc=0
    python3 -B oracle/check.py stock || rc=$?
    python3 -B oracle/link.py
    exit "$rc"
fi
