#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/svg-parse/lane-env.sh
set -euo pipefail
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/svg-parse"
(cd "$R" && cargo build --offline --locked --release -p exact-svg-parse)
deps="$CARGO_TARGET_DIR/release"
search=()
for f in "$deps"/build/*/*/out/*.rlib; do search+=(-L "dependency=${f%/*}"); done
rustc +1.100.1 --edition 2024 -O -Cpanic=abort oracle/vectors.rs -L "dependency=$deps/deps" "${search[@]}" --extern "exact_svg_parse=$deps/libexact_svg_parse.rlib" -o "$D/vectors"
"$D/vectors" "$(find "$deps/build" -path "*/out/generated.rs" | grep exact-svg-parse | head -1)" >"$D/vectors.lsrk"
