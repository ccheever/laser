#!/usr/bin/env bash
source "$(dirname "$0")/env.sh"

build_native() {
    "$LASER" build "$D/$1.lsrk" --target=native64 --release --lean --emit-abi "$D/abi" \
        --static-lib "$D/abi/lib$1.a" | grep -v 'no ensures requested'
}

./join.sh >"$D/svg.lsrk"
build_native svg
if [[ ${1:-} == bench ]]; then build_reference; fi
compile_driver constants -lstatic=svg
"$D/constants" >"$D/constants.rs"
if [[ ${1:-} == bench ]]; then
    compile_driver bench -lstatic=svg
    "$D/bench"
    exit
fi
./join.sh schema >"$D/schema.lsrk"
cat "$D/schema.lsrk" "$D/schema_vector.lsrk" oracle/schema_tests.lsrk >"$D/schema_test.lsrk"
cat "$D/svg.lsrk" tests.lsrk oracle/replay.lsrk "$D/vectors.lsrk" >"$D/replay.lsrk"
"$LASER" test "$D/schema_test.lsrk" --target=native64
"$LASER" test "$D/replay.lsrk" --target=native64
for name in schema svg; do
    for target in native64 wasm32; do
        "$LASER" verify "$D/$name.lsrk" --target="$target" --lean >"$D/$name-$target.log" 2>&1
        grep 'PROVED (' "$D/$name-$target.log"
    done
done
build_native schema
compile_driver schema -lstatic=schema
schema=$(rust_schema)
"$D/schema" "$schema"
cat vendor/base/libm/{cube,fused,integral,power,roots,trig}.lsrk oracle/math.lsrk >"$D/math.lsrk"
build_native math
compile_driver math -lstatic=math
"$D/math"
compile_driver check -lstatic=svg
"$D/check"

if command -v wasm-ld >/dev/null; then
    for name in schema svg replay; do
        "$LASER" build "$D/$name.lsrk" --target=wasm32 --release --lean -o "$D/$name.wasm"
    done
    node oracle/generate.mjs
    cmp generated.lsrk "$D/generated.lsrk"
    node oracle/wasm.mjs "$(grep -c '^fn test_svg_' "$D/replay.lsrk")"
else
    echo "Wasm32 link and replay unavailable (missing wasm-ld)"
fi
compile_driver arcs -lstatic=svg --cfg compare_k
