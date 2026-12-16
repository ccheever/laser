#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR:?}/layout-corpus${LC_GATE_SLOT:+-slot-${LC_GATE_SLOT}}-shared"
mkdir -p "$TMPDIR"
ulimit -c 0
exec python3 -B oracle/seams.py "$@"
