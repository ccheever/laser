#!/bin/bash
# Optional post-check measurement. Reuse the bindings and the private
# Cargo tree built by the full run. Leave both stock test trees alone.
set -euo pipefail
: "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
dir="$(cd "$CARGO_TARGET_DIR/spatial-run" && pwd)"
ref="$(cd "$RUST_TREE/game" && pwd)"
cd "$(dirname "$0")/.."
here="$PWD"
scratch=$(mktemp -d "$dir/churn.XXXXXX")
cp -R "$ref/spatial/tests" "$scratch/tests"
cp "$here/oracle/churn.rs" "$scratch/tests/spatial/churn.rs"
printf '\nmod churn;\n' >>"$scratch/tests/spatial/main.rs"
testname=churn::retained_storage
(
  cd "$ref"
  CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C debug-assertions=yes -C overflow-checks=yes "@$dir/debug.args" --test "$scratch/tests/spatial/main.rs" -o "$scratch/stock"
  "$scratch/stock" "$testname" --exact --nocapture 2>&1 | tee "$dir/churn-stock.log"
)
cd "$dir/integration/game"
test ! -e spatial/tests/churn_abi
cp -R "$scratch/tests/spatial" spatial/tests/churn_abi
trap 'mv spatial/tests/churn_abi "$scratch/adapter"' EXIT
export CARGO_TARGET_DIR="$dir/adapter-target" MEASURE_K_GRAPH=1
export RUSTFLAGS="-L dependency=$dir/glue --extern game_k=$dir/glue/libgame_k.rlib"
cargo test --offline --locked -p exact-game-spatial --test churn_abi "$testname" -- --exact --nocapture 2>&1 | tee "$dir/churn-adapter.log"
grep -q '10000 graph cycles, 0 warm allocations' "$dir/churn-adapter.log"
grep -q '10000 graph cycles' "$dir/churn-stock.log"
