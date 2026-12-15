#!/bin/bash
set -eu
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/location}/lane-env.sh"
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch" LOC_BINDINGS="$LANE_ROOT/scratch/native/location.rs"
cd "$LANE_ROOT/laser/examples/exact3/location"
clang -std=c11 -O3 -ffp-contract=off -c "$S/native/location.c" -o "$S/location.o"
libs=()
while read -r dir; do libs+=(-L "dependency=$dir"); done < <(find "$CARGO_TARGET_DIR/release" -name 'lib*.*' -exec dirname {} \; | sort -u)
(cd "$LANE_ROOT/rust" && rustc -C lto=thin --edition=2021 -O "$LANE_ROOT/laser/examples/exact3/location/oracle/$1.rs" "${libs[@]}" --extern exact_location="$(find "$CARGO_TARGET_DIR/release" -name 'libexact_location*.rlib' | head -1)" -C link-arg="$S/location.o" -o "$S/$1")
