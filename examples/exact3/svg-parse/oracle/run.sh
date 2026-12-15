#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/svg-parse/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/svg-parse"
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$D/abi"
cat color.lsrk tests.lsrk >"$D/svg.lsrk"
"$LASER" test "$D/svg.lsrk" --target=native64
"$LASER" build "$D/svg.lsrk" --target=native64 --release --lean --emit-abi "$D/abi" --static-lib "$D/abi/libsvg.a"
(cd "$R" && cargo build --offline --locked --release -p exact-svg-parse)
deps="$CARGO_TARGET_DIR/release"
search=()
for f in "$deps"/build/*/*/out/*.rlib; do search+=(-L "dependency=${f%/*}"); done
rustc +1.100.1 --edition 2024 -O -Cpanic=abort -Awarnings oracle/check.rs -L "dependency=$deps/deps" "${search[@]}" --extern "exact_svg_parse=$deps/libexact_svg_parse.rlib" -L "native=$D/abi" -lstatic=svg -o "$D/check"
"$D/check"
