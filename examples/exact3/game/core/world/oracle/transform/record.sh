#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/transform"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
rustc --edition 2021 --test -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$here/observe.rs" -o "$out/transform/record"
cd "$out/transform"
./record > rust.log 2>&1 || { tail -16 rust.log; exit 1; }
grep '^test result:' rust.log
