#!/bin/zsh
set -eu
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/forma-lead}/lane-env.sh"
cd "${0:A:h}"
export TMPDIR="$LANE_ROOT/scratch/tmp" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
if [[ $# -eq 0 ]]; then exec python3 oracle/aggregate.py; fi
exec python3 oracle/check.py "$@"
