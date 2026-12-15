#!/usr/bin/env bash
set -eu
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/store-web-lead}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
python3 -B oracle/run.py "$@"
if [[ $# == 0 ]]; then
    python3 -B oracle/extended.py
fi
