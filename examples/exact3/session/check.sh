#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
if [[ $# -ne 0 ]]; then exec checks/check.sh "$@"; fi
exec python3 oracle/index.py
