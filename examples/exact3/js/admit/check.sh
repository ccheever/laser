#!/bin/bash
source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$TMPDIR"
cd "$LANE_ROOT/laser/examples/exact3/js/admit"
if [[ ${1:-} == bench ]]; then
  exec bash oracle/bench.sh
fi
if [[ $# != 0 ]]; then echo 'Usage: check.sh [bench]' >&2; exit 2; fi
python3 oracle/evidence.py
