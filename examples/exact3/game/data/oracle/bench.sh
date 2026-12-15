#!/bin/bash
set -euo pipefail
source /Users/ccheever/k-port/lanes/game-data/lane-env.sh
here="$PWD"
"$LASER" build "$S/gd.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" --json >"$S/build.json"
clang -std=c11 -O3 -ffp-contract=off -c "$S/abi/gd.c" -o "$S/gd.o"
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-data
rustc --edition=2021 -Copt-level=3 -Coverflow-checks=yes "$here/oracle/bench.rs" \
    --extern exact_game_data="$CARGO_TARGET_DIR/release/libexact_game_data.rlib" \
    -Clink-arg="$S/gd.o" -o "$S/digest"
/usr/bin/time -l "$S/digest" 2>&1 | tee "$S/measurements.txt"
cmp "$KPORT/compiler-pin" "$S/compiler-pin"
