#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/tui/shared"
mkdir -p "$TMPDIR"
if [[ "${1:-}" == rows ]]; then shift; exec python3 -E -B shared/oracle/rows.py "$@"; fi
exec python3 -E -B shared/oracle/check.py "$@"
