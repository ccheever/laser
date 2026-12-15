#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/api-small/lane-env.sh
set -eu
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
python3 oracle/check.py "$@"
