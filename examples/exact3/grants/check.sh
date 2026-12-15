#!/bin/bash
source /Users/ccheever/k-port/lanes/grants/lane-env.sh
set -eu
cd "$LANE_ROOT/laser/examples/exact3/grants"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$LANE_ROOT/scratch" SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
if [[ ${1:-} != replay ]]; then
    bash oracle/collect.sh
    python3 oracle/record.py
fi
python3 oracle/build.py
"$LASER" test "$TMPDIR/test.lsrk" --target=native64
