#!/usr/bin/env bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export TMPDIR="$CARGO_TARGET_DIR/lower_groups"
mkdir -p "$TMPDIR"
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
