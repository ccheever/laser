#!/bin/bash
set -euo pipefail
out=$1
mode=$2
export GC_TRACE="$out/$mode-trace" CARGO_PROFILE_DEV_DEBUG=0
mkdir "$GC_TRACE"
if [[ $mode == stock ]]; then
    cp -a "$RUST_TREE" "$out/stock"
    export CARGO_TARGET_DIR="$out/stock-target"
fi
python3 "$(dirname "$0")/harvest.py" "$out/$mode"
cd "$out/$mode/game"
cargo test --locked --offline -p exact-game-core --test suite -- --include-ignored cues:: hash:: roll_at:: > "$out/$mode.log" 2>&1 || {
    tail -60 "$out/$mode.log"
    exit 1
}
grep 'test result' "$out/$mode.log"
