#!/bin/bash
set -euo pipefail
out=${1:?output directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cd "$out"
mkdir resources
python3 "$here/observe.py"
mapfile -t libs < libs
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/resources.rs" -o "$out/probe"
cd "$out"
./probe --test-threads=1 > hooks.log 2>&1 || { tail -20 hooks.log; exit 1; }
grep '^test result:' hooks.log
python3 "$here/vectors.py"
