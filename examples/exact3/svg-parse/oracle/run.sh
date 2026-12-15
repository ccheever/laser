#!/usr/bin/env bash
source "$(dirname "$0")/../../../../../lane-env.sh"
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/svg-parse"
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$D/abi"
deps="$CARGO_TARGET_DIR/release"
if [[ ${1:-} == bench ]]; then
    (cd "$R" && cargo build --offline --locked --release -p exact-svg-parse)
fi
search=()
for f in "$deps"/build/*/*/out/*.rlib; do search+=(-L "dependency=${f%/*}"); done
compile_driver() {
    rustc +1.100.1 --edition 2024 -O -Cpanic=abort -Adead_code -Aunused_imports "oracle/$1.rs" \
        -L "dependency=$deps/deps" "${search[@]}" --extern "exact_svg_parse=$deps/libexact_svg_parse.rlib" \
        -L "native=$D/abi" "-lstatic=$2" -o "$D/$1"
}
build_native() {
    "$LASER" build "$D/$1.lsrk" --target=native64 --release --lean --emit-abi "$D/abi" \
        --static-lib "$D/abi/lib$1.a" | grep -v 'no ensures requested'
}

cat types.lsrk vendor/num/utf8.lsrk text.lsrk build.lsrk >"$D/schema.lsrk"
"$LASER" build "$D/schema.lsrk" --release --lean --target=wasm32 -o "$D/schema.wasm"
node oracle/generate.mjs
cat types.lsrk vendor/num/{utf8,decimal,writer,digits,text}.lsrk \
    vendor/color/{named,decimal,common,syntax,parse}.lsrk text.lsrk "$D/generated.lsrk" \
    ids.lsrk color.lsrk affine.lsrk view_box.lsrk trig.lsrk transform.lsrk format.lsrk \
    segments.lsrk arc.lsrk path.lsrk geometry.lsrk >"$D/svg.lsrk"
if [[ ${1:-} == bench ]]; then
    build_native svg
    compile_driver bench svg
    "$D/bench"
    exit
fi
cat "$D/schema.lsrk" "$D/schema_vector.lsrk" >"$D/schema_test.lsrk"
cat "$D/svg.lsrk" tests.lsrk oracle/replay.lsrk "$D/vectors.lsrk" >"$D/replay.lsrk"
"$LASER" test "$D/schema_test.lsrk" --target=native64
"$LASER" test "$D/replay.lsrk" --target=native64
for name in schema svg; do
    for target in native64 wasm32; do
        "$LASER" verify "$D/$name.lsrk" --target="$target" --lean >"$D/$name-$target.log" 2>&1
        grep 'PROVED (' "$D/$name-$target.log"
    done
    build_native "$name"
done
"$LASER" build "$D/svg.lsrk" --target=wasm32 --release --lean -o "$D/svg.wasm"
"$LASER" build "$D/replay.lsrk" --target=wasm32 --release --lean -o "$D/replay.wasm"
node oracle/wasm.mjs "$(grep -c '^fn test_svg_' "$D/replay.lsrk")"
compile_driver schema schema
"$D/schema" "$(find "$deps/build" -path "*/out/generated.rs" | grep exact-svg-parse | head -1)"
compile_driver check svg
"$D/check"
