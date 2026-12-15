#!/usr/bin/env bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
s="$LANE_ROOT/scratch"
export TMPDIR="$s" RUST_TEST_THREADS=2
python3 oracle/harvest.py
cd "$s/workspace"
for profile in selected default; do
    export EA_LOG="$s/$profile.calls"
    : > "$EA_LOG"
    unset RUSTFLAGS
    if [[ $profile == selected ]]; then
        export RUSTFLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw'
    fi
    cargo test --offline --locked -p exact-engine-api > "$s/$profile.harvest" 2>&1 || {
        tail -80 "$s/$profile.harvest"
        exit 1
    }
    grep 'test result:' "$s/$profile.harvest"
done
