#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/base/lane-env.sh
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
exec python3 oracle/run.py "$@"
