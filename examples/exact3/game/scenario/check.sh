#!/bin/bash
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../../.." && pwd)}/lane-env.sh"
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/game/scenario"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$LANE_ROOT/scratch" RUST_TEST_THREADS=2
export S="$TMPDIR/scenario" R="$LANE_ROOT/rust/game/scenario"
mkdir -p "$S"
export PATH="$PWD/oracle:/opt/homebrew/opt/llvm/bin:/opt/homebrew/opt/lld/bin:$PATH"
exec python3 oracle/check.py "$@"
