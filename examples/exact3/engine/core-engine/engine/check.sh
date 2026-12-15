#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/core-engine/lead"
source oracle/env.sh
mkdir -p "$TMPDIR"
PYTHONPATH=oracle exec python3 -B engine/oracle/run.py "$@"
