#!/bin/bash
set -eu
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/engine-core-regions}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
export PATH="$TMPDIR/bin:$(dirname "$(command -v llvm-ar)"):$PATH"
exec python3 oracle/run.py "$@"
