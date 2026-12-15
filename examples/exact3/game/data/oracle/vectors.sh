#!/bin/bash
set -euo pipefail
source /Users/ccheever/k-port/lanes/game-data/lane-env.sh
python3 oracle/harvest.py
here=$PWD
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked -p exact-game-data -p exact-game-core
d="$CARGO_TARGET_DIR/debug"
paths=()
for dep in "$d"/build/*/*/out "$d"/deps; do paths+=(-L "dependency=$dep"); done
rustc --edition=2021 -Copt-level=1 -Cdebug-assertions=yes -Coverflow-checks=yes \
    --extern exact_game_core="$d/libexact_game_core.rlib" --extern exact_game_data="$d/libexact_game_data.rlib" \
    "${paths[@]}" "$here/oracle/vectors.rs" -o "$S/harvest"
"$S/harvest" >"$S/vectors.txt"
cut -d' ' -f1 "$S/vectors.txt" | sort | uniq -c
