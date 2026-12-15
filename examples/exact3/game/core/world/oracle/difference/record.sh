#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/difference"
cd "$out/difference"
cp "$here/observe.rs" difference.rs
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test -C overflow-checks=yes \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/difference/difference.rs" -o "$out/difference/observe"
cd "$out/difference"
./observe --test-threads=1 > rust.log 2>&1 || { tail -24 rust.log; exit 1; }
grep '^test result:' rust.log
