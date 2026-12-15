#!/bin/bash
set -euo pipefail
out=${1:?base directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cp "$here/generated.rs" "$out/"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
GC_ABI="$out/abi/gc.rs" rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" -Lnative="$out" -lstatic=gc "$out/generated.rs" -o "$out/generated"
cd "$out"
./generated | tee generated.json
