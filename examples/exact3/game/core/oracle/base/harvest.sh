#!/bin/bash
source "${LANE_ROOT:?}/lane-env.sh"
set -euo pipefail
out=${1:?scratch directory}
export PATH="$HOME/.bun-1.4.5/bin:$PATH" TMPDIR="$LANE_ROOT/scratch"
export GC_TRACE="$out/trace" CARGO_TARGET_DIR="$out/harvest-target" CARGO_PROFILE_DEV_DEBUG=0
python3 "$LANE_ROOT/laser/examples/exact3/game/core/oracle/base/harvest.py" "$out"
cd "$out/harvest/game"
cargo test --locked --offline -p exact-game-core > "$out/harvest.log" 2>&1 || {
    tail -40 "$out/harvest.log"
    exit 1
}
grep '^test result:' "$out/harvest.log"
