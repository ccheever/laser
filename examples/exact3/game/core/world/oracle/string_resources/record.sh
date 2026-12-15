#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/string_resources"
cd "$out/string_resources"
work=$PWD
mapfile -t libs < "$out/libs"
(
    cd "$RUST_TREE/game"
    CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --crate-name string_resources --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        "${libs[@]}" "$here/record.rs" -o "$work/record"
)
./record | tee counts.json
