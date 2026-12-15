#!/usr/bin/env bash
set -euo pipefail
source /home/ccheever/k-port/lanes/game-input/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/input"
source oracle/env.sh
python3 oracle/adapter/prepare.py
cd "$W/overlay/game"
export CARGO_TARGET_DIR="$W/adapter-target" RUSTFLAGS="-L native=$W"
cargo test --offline --locked -p exact-game-input > "$W/adapter.log"
grep 'test result:' "$W/adapter.log"
cargo test --offline --locked -p exact-game-arena-shooter > "$W/dependent.log"
grep 'test result:' "$W/dependent.log"
cargo test --offline --locked --release -p exact-game-input > "$W/adapter-release.log"
grep 'test result:' "$W/adapter-release.log"

# This private test is conditionally compiled and incompatible with the
# ordinary suggestion tests. Build just the test crate with the extra cfg.
cd "$R"
args=()
while read -r dir; do args+=(-L "dependency=$dir"); done < <(find "$W/target/debug" -type d \( -name out -o -name deps \))
for name in core data; do
    lib=$(find "$W/target/debug" -name "libexact_game_$name-*.rlib" -print -quit)
    args+=(--extern "exact_game_$name=$lib")
done
for mode in stock overlay; do
    file="$R/input/src/lib.rs"
    if [[ $mode == overlay ]]; then file="$W/overlay/game/input/src/lib.rs"; fi
    CARGO_PKG_NAME=exact-game-input rustc --test --edition=2021 --crate-name exact_game_input -L "native=$W" --cfg exact_input_delivery_refusals "${args[@]}" "$file" -o "$W/$mode-delivery"
    "$W/$mode-delivery" delivery_unknown_control | tee "$W/$mode-delivery.log"
done
