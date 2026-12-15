#!/bin/bash
set -euo pipefail
here="$PWD"
"$LASER" build "$S/gd.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" --json >"$S/build.json"
clang -std=c11 -O3 -ffp-contract=off -c "$S/abi/gd.c" -o "$S/gd.o"
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-data
rustc --edition=2021 -Copt-level=3 -Coverflow-checks=yes "$here/oracle/bench.rs" \
    --extern exact_game_data="$CARGO_TARGET_DIR/release/libexact_game_data.rlib" \
    -Clink-arg="$S/gd.o" -o "$S/digest"
if [[ $(uname) == Darwin ]]; then
    command time -l "$S/digest" 2>&1 | tee "$S/measurements.txt"
else
    "$S/digest" | tee "$S/measurements.txt"
fi
