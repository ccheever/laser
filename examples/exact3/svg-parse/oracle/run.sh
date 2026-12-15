#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/svg-parse/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/svg-parse"
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$D/abi"
cat types.lsrk vendor/num/utf8.lsrk text.lsrk build.lsrk >"$D/schema.lsrk"
"$LASER" build "$D/schema.lsrk" --release --lean --target=wasm32 -o "$D/schema.wasm"
node oracle/generate.mjs
"$LASER" build "$D/schema.lsrk" --release --lean --target=native64 --emit-abi "$D/abi" --static-lib "$D/abi/libschema.a"
cat types.lsrk vendor/num/{utf8,decimal,writer,digits,text}.lsrk vendor/color/{named,decimal,common,syntax,parse}.lsrk text.lsrk "$D/generated.lsrk" ids.lsrk color.lsrk affine.lsrk view_box.lsrk trig.lsrk transform.lsrk format.lsrk segments.lsrk arc.lsrk path.lsrk geometry.lsrk tests.lsrk >"$D/svg.lsrk"
cat "$D/svg.lsrk" oracle/replay.lsrk "$D/vectors.lsrk" >"$D/replay.lsrk"
"$LASER" test "$D/replay.lsrk" --target=native64
"$LASER" build "$D/svg.lsrk" --target=native64 --release --lean --emit-abi "$D/abi" --static-lib "$D/abi/libsvg.a"
(cd "$R" && cargo build --offline --locked --release -p exact-svg-parse)
deps="$CARGO_TARGET_DIR/release"
search=()
for f in "$deps"/build/*/*/out/*.rlib; do search+=(-L "dependency=${f%/*}"); done
rustc +1.100.1 --edition 2024 -O -Cpanic=abort -Awarnings oracle/schema.rs -L "dependency=$deps/deps" "${search[@]}" --extern "exact_svg_parse=$deps/libexact_svg_parse.rlib" -L "native=$D/abi" -lstatic=schema -o "$D/schema"
"$D/schema" "$(find "$deps/build" -path "*/out/generated.rs" | grep exact-svg-parse | head -1)"
rustc +1.100.1 --edition 2024 -O -Cpanic=abort -Awarnings oracle/check.rs -L "dependency=$deps/deps" "${search[@]}" --extern "exact_svg_parse=$deps/libexact_svg_parse.rlib" -L "native=$D/abi" -lstatic=svg -o "$D/check"
"$D/check"
