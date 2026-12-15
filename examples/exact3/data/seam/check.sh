#!/bin/bash
source /Users/ccheever/k-port/lanes/data-seam/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/data/seam"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
export PATH="$TMPDIR/bin:$PATH"
# Xcode's SDK has architectures unknown to ld64.lld 21.
export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld
exec python3 -u oracle/run.py "$@"
