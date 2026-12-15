#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/engine-core-lead/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch"
export CORE_RUST="$LANE_ROOT/rust/engine/core"
src="$LANE_ROOT/laser/examples/exact3/engine/core"
export FIXTURES="$PWD/fixtures.rs"
python3 "$src/oracle/inputs.py"
for profile in debug release; do
    opts=()
    if [[ $profile == release ]]; then opts=(--release); fi
    (cd "$LANE_ROOT/rust" && cargo build --offline --locked -p exact-core "${opts[@]}")
    compiler=$(cd "$LANE_ROOT/rust" && rustup which rustc)
    "$compiler" --edition 2021 -C opt-level=3 -C panic=abort -C debug-assertions=$([[ $profile == debug ]] && echo yes || echo no) \
        --extern exact_core="$CARGO_TARGET_DIR/$profile/libexact_core.rlib" "$src/oracle/main.rs" -o "generate-$profile"
    "./generate-$profile"
done
