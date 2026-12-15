#!/bin/bash
source /Users/ccheever/k-port/lanes/modules-small/lane-env.sh
set -eu
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang" SWIFT_MODULECACHE_PATH="$TMPDIR/swift"
exec python3 -B oracle/run.py "$@"
