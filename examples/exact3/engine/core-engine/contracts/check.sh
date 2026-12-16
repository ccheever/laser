#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")"
source ../oracle/env.sh
export TMPDIR="$CARGO_TARGET_DIR/core-engine/contracts"
export PYTHONPATH="../oracle/turns"
mkdir -p "$TMPDIR"
exec python3 -B oracle/run.py
