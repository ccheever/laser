#!/bin/bash
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/contract-analyze}/lane-env.sh"
set -eu
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$TMPDIR/bin"
ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
export PATH="$TMPDIR/bin:$PATH"
exec python3 -B oracle/check.py "$@"
