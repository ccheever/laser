#!/bin/bash
set -eu
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/game-store-lead}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
export PYTHONDONTWRITEBYTECODE=1
if [[ "${1:-}" = audit ]]; then
    shift
    exec python3 oracle/audit.py "$@"
fi
exec python3 oracle/run.py "$@"
