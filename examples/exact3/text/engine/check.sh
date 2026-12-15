#!/bin/bash
set -euo pipefail
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/text-engine-lead}/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
cd "$LANE_ROOT/laser/examples/exact3/text/engine"
exec python3 oracle/run.py "$@"
