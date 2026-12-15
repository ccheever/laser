#!/bin/bash
source /home/ccheever/k-port/lanes/sdui-wire/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch"
export RUSTFLAGS="-Lnative=$TMPDIR/abi"
cd "$(dirname "$0")"
python3 oracle/check.py "$@"
