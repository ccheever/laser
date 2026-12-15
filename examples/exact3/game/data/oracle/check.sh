#!/bin/bash
set -euo pipefail
source /Users/ccheever/k-port/lanes/game-data/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/data"
for target in native64 wasm32; do
  "$LASER" verify "$S/gd.lsrk" --target="$target" --lean --json > "$S/$target.json"
  python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(sys.argv[1],d["lean_approved_sites"],"approved of",d["lean_total_sites"]); assert d["lean_certify_ok"]' "$S/$target.json"
done
"$LASER" build "$S/suite.lsrk" --target=wasm32 --lean --release --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$S/suite.wasm"
node oracle/wasm.mjs | tee "$S/wasm.log"
"$LASER" build "$S/gd.lsrk" --target=native64 --lean --release --emit-abi "$S/abi" --json > "$S/native.json"
clang -std=c11 -O3 -ffp-contract=off -c "$S/abi/gd.c" -o "$S/gd.o"
here=$PWD
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-data
rustc --test -Cdebug-assertions=yes --edition=2021 -Copt-level=3 -Coverflow-checks=yes "$here/oracle/check.rs" \
  --extern exact_game_data="$CARGO_TARGET_DIR/release/libexact_game_data.rlib" \
  -Clink-arg="$S/gd.o" -o "$S/check"
"$S/check" | tee "$S/diff.log"
