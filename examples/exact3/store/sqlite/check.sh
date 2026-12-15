#!/bin/bash
set -eu
cd "$(dirname "$0")"
source "${LANE_ROOT:-$(cd ../../../../.. && pwd)}/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
exec python3 oracle/run.py "$@"
