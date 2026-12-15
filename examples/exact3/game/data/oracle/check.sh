#!/bin/bash
set -euo pipefail
source /Users/ccheever/k-port/lanes/game-data/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/data"
export TMPDIR="$LANE_ROOT/scratch"
export S="$(mktemp -d "$TMPDIR/check.XXXXXX")"
echo "$S"
cat $(cat modules) > "$S/gd.lsrk"
cat "$S/gd.lsrk" tests/*.lsrk > "$S/suite.lsrk"
for target in native64 wasm32; do
  "$LASER" verify "$S/gd.lsrk" --target="$target" --lean --json > "$S/$target.json"
  python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); print(sys.argv[1],d["lean_approved_sites"],"approved of",d["lean_total_sites"])' "$S/$target.json"
done
"$LASER" test "$S/suite.lsrk" --target=native64
"$LASER" build "$S/suite.lsrk" --target=wasm32 --lean --release -o "$S/suite.wasm"
node oracle/wasm.mjs
"$LASER" build "$S/gd.lsrk" --target=native64 --lean --release --emit-abi "$S/abi" --json > "$S/native.json"
clang -std=c11 -O3 -ffp-contract=off -c "$S/abi/gd.c" -o "$S/gd.o"
here=$PWD
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-data
rustc --test -Cdebug-assertions=yes --edition=2021 -Copt-level=3 -Coverflow-checks=yes "$here/oracle/check.rs" \
  --extern exact_game_data="$CARGO_TARGET_DIR/release/libexact_game_data.rlib" \
  -Clink-arg="$S/gd.o" -o "$S/check"
"$S/check"
