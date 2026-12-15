#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/location/lane-env.sh
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch" LOC_ORACLE="$PWD/oracle"
python3 oracle/prepare.py
libs=()
while read -r dir; do libs+=(-L "dependency=$dir"); done < <(find "$CARGO_TARGET_DIR/release" -name 'lib*.*' -exec dirname {} \; | sort -u)
(cd "$LANE_ROOT/rust" && rustc -C panic=abort -C debug-assertions=yes -C lto=thin --edition=2021 -O "$S/harvest.rs" "${libs[@]}" --extern exact_location="$(find "$CARGO_TARGET_DIR/release" -name 'libexact_location*.rlib' | head -1)" --extern serde="$(find "$CARGO_TARGET_DIR/release" -name 'libserde-*.rlib' | head -1)" -o "$S/harvest") && "$S/harvest" "$S/vectors.bin"
