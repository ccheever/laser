#!/bin/bash
set -eu
source "${LANE_ROOT:?}/lane-env.sh"
d="$LANE_ROOT/scratch"
export TMPDIR="$d"
python3 oracle/reference.py
cargo build --manifest-path "$d/reference/Cargo.toml" --release --offline --locked -p exact-color -p exact-num -p libm
cp oracle/cases.txt "$d/"
python3 oracle/harvest.py
rustc --edition=2021 -Copt-level=3 -Clto=thin -Ccodegen-units=1 -Cpanic=abort "$d/harvest.rs" \
    --extern libm="$CARGO_TARGET_DIR/release/liblibm.rlib" \
    --extern exact_num="$CARGO_TARGET_DIR/release/libexact_num.rlib" \
    --extern exact_color="$CARGO_TARGET_DIR/release/libexact_color.rlib" \
    -Ldependency="$CARGO_TARGET_DIR/release/deps" -o "$d/harvest"
"$d/harvest" >"$d/vectors.bin"
