#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
cd "$(dirname "$0")"
if [ "${1:-}" = sweep ]; then shift; exec python3 -Bu oracle/sweep.py "$@"; fi
export PYTHONDONTWRITEBYTECODE=1
if [ "$#" -gt 0 ]; then exec python3 -u oracle/check.py "$@"; fi
python3 -u oracle/check.py
status=0
python3 -u oracle/integrate.py || status=$?
python3 -u oracle/record.py "$status"
exit "$status"
