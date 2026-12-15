#!/bin/bash
set -eu
source "${LANE_ROOT:?}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/color"
d="$LANE_ROOT/scratch"
export TMPDIR="$d"
mkdir -p "$d/native"
python3 oracle/reference.py
cargo build --manifest-path "$d/reference/Cargo.toml" --release --offline --locked -p exact-color -p libm
cat $(cat join) oracle/probe.lsrk tests.lsrk text_tests.lsrk conversion_tests.lsrk > "$d/color.lsrk"
"$LASER" test "$d/color.lsrk" --target=native64
"$LASER" build "$d/color.lsrk" --release --lean --target=native64 --emit-abi "$d/native"
clang -std=c11 -O3 -ffp-contract=off -c "$d/native/color.c" -o "$d/native/color.o"
cp oracle/cases.txt oracle/names.txt oracle/compare.rs "$d/native/"
rustc --edition=2021 -Copt-level=3 -Clto=thin -Ccodegen-units=1 -Cpanic=abort "$d/native/compare.rs" \
    --extern libm="$CARGO_TARGET_DIR/release/liblibm.rlib" \
    --extern exact_color="$CARGO_TARGET_DIR/release/libexact_color.rlib" \
    -Ldependency="$CARGO_TARGET_DIR/release/deps" -Clink-arg="$d/native/color.o" -o "$d/compare"
"$d/compare"
