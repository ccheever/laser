#!/usr/bin/env bash
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../../.." && pwd)}/lane-env.sh"
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/layout/block"
export TMPDIR="$LANE_ROOT/scratch/block" CARGO_NET_OFFLINE=true
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR/bin"
ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
export PATH="$TMPDIR/bin:$PATH"
exec python3 -Bu oracle/check.py "$@"
