#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/ordinary"
cd "$out/ordinary"
d=$PWD
cp "$here/record.rs" "$RUST_TREE/game/core/tests/dense/twins.rs" .
mapfile -t libs < "$out/libs"
(
    cd "$RUST_TREE/game"
    CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        "${libs[@]}" "$d/record.rs" -o "$d/record"
)
./record > rust.log 2>&1 || { tail -12 rust.log | cut -c1-144; exit 1; }
