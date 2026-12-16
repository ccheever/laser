#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/tui/surface"
if [[ "${1:-}" == bench ]]; then export TMPDIR="$TMPDIR/bench"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
# The joint driver sources this file between stock and adapted runs.
# Leave its Cargo package, bindings and our independent evidence intact.
if [[ "${BASH_SOURCE[0]}" != "$0" || "$0" == ./check.sh && "${BASH_EXECUTION_STRING:-}" == *'. "$0"'* ]]; then
    exec python3 -E -B surface/oracle/check.py replay
fi
export CARGO_PROFILE_DEV_DEBUG=0
exec python3 -E -B surface/oracle/check.py "$@"
