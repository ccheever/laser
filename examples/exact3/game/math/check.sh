#!/bin/bash
source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
set -euo pipefail
export O="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch/"
here="$LANE_ROOT/laser/examples/exact3/game/math"
cd "$here"
cat turn.lsrk scalar.lsrk power.lsrk mix.lsrk vector.lsrk array.lsrk data.lsrk tests/lib.lsrk tests/ends.lsrk tests/bits.lsrk oracle/probe.lsrk > "$O/math.lsrk"
if [[ ${QUICK:-0} == 0 ]]; then python3 tests/blocks.py >> "$O/math.lsrk"; fi
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-math
cd "$O"
"$LASER" test math.lsrk --target=native64 --json
for target in native64 wasm32; do
    "$LASER" verify math.lsrk --lean --target="$target" --json > "$target.json"
done
"$LASER" build math.lsrk --target=native64 --lean --release --emit-abi native > native.log
"$LASER" build math.lsrk --target=wasm32 --lean --release -o math.wasm
clang -O3 -std=c11 -ffp-contract=off -c native/math.c -o math.o
cd "$LANE_ROOT/rust/game"
deps=()
for dir in "$CARGO_TARGET_DIR"/release/build/*/*/out "$CARGO_TARGET_DIR"/release/deps; do
    if [[ -d $dir ]]; then deps+=(-L "dependency=$dir"); fi
done
data=$(find "$CARGO_TARGET_DIR/release" -name "libexact_game_data-*.rlib" | head -1)
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "${deps[@]}" \
    --extern exact_game_data="$data" --extern exact_game_math="$CARGO_TARGET_DIR/release/libexact_game_math.rlib" \
    "$here/oracle/diff.rs" -C link-arg="$O/math.o" -o "$O/diff"
cd "$O"
./diff
node "$here/oracle/wasm.mjs"
