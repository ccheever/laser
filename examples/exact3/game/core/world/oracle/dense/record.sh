#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
export CARGO_PKG_NAME=exact-game-core
opts=(--edition 2021 -O -C overflow-checks=yes -C codegen-units=1
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" "${libs[@]}")
rustc "${opts[@]}" --crate-type=rlib core/examples/dense_digest.rs -o "$out/libdense_digest.rlib"
cp core/tests/dense/twins.rs "$here/record.rs" "$out/"
rustc "${opts[@]}" --extern dense_digest="$out/libdense_digest.rlib" "$out/record.rs" -o "$out/dense-record"
cd "$out"
./dense-record > dense.txt
