#!/bin/bash
set -eu
source "${LANE_ROOT:?}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/color"
d="$LANE_ROOT/scratch"
cp "$d/vectors.bin" oracle/cases.txt oracle/names.txt oracle/compare.rs "$d/native/"
rustc --edition=2021 -Copt-level=3 -Clto=thin -Ccodegen-units=1 -Cpanic=abort "$d/native/compare.rs" \
    --extern libm="$CARGO_TARGET_DIR/release/liblibm.rlib" \
    --extern exact_color="$CARGO_TARGET_DIR/release/libexact_color.rlib" \
    -Ldependency="$CARGO_TARGET_DIR/release/deps" -Clink-arg="$d/native/color.o" -o "$d/compare"
"$d/compare"
