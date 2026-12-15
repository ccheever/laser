#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
if [[ "$#" == 1 && "$1" == --validate ]]; then
    group=$(basename "$PWD")
    cd ..
    exec python3 -B oracle/groups.py "$group"
fi
# Rust tests cross group boundaries. Build and test the same full closure.
exec ../check.sh "$@"
