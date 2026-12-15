#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/capabilities"
cd "$out/capabilities"
python3 "$here/observe.py"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test -C overflow-checks=yes \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/capabilities/lookup.rs" -o "$out/capabilities/record"
cd "$out/capabilities"
./record --test-threads=1 > rust.log 2>&1 || { tail -22 rust.log; exit 1; }
grep '^test result:' rust.log
