#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/tui/controllers"
mkdir -p "$TMPDIR"
if [[ "${1:-}" == mutate ]]; then
    shift
    exec python3 -E -B oracle/surface_units.py "$@"
fi
exec python3 -E -B oracle/focused_test.py surface
