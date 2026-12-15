#!/bin/bash
set -eu
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/color}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
unset PYTHONOPTIMIZE
mkdir -p "$TMPDIR/native" "$TMPDIR/library" "$TMPDIR/logs"
exec python3 oracle/run.py "$@"
