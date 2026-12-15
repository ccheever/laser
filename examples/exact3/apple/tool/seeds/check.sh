#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export TMPDIR="$CARGO_TARGET_DIR/at_seeds"
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
