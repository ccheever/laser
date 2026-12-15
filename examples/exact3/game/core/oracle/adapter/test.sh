#!/bin/bash
source "${LANE_ROOT:?}/lane-env.sh"
set -euo pipefail
out=${1:?scratch directory}
export PATH="$HOME/.bun-1.4.5/bin:$PATH" TMPDIR="$LANE_ROOT/scratch"
export GC_ABI="$out/abi/gc.rs" CARGO_TARGET_DIR="$out/integrated-target" CARGO_PROFILE_DEV_DEBUG=0
export RUSTFLAGS="-Lnative=$out"
python3 "$LANE_ROOT/laser/examples/exact3/game/core/oracle/adapter/overlay.py" "$out"
cd "$out/integrated/game"
for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$out/$package.log" 2>&1 || {
        tail -45 "$out/$package.log"
        exit 1
    }
    grep '^test result:' "$out/$package.log"
done
