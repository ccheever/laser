#!/usr/bin/env bash
set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export npm_config_cache="$TMPDIR/npm" CARGO_PROFILE_TEST_DEBUG=0
cd "$LANE_ROOT/laser/examples/exact3/filesystem"
unset FS_TRACE
if [ "$#" = 1 ] && [ "$1" = bench ]; then
    bash oracle/reference.sh
    bash oracle/build.sh
    python3 oracle/bench.py
else
    test "$#" = 0
    python3 -u oracle/check.py
fi
