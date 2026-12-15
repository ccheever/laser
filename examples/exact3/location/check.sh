#!/bin/bash
set -eu
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/location}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/location"
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
(cd "$LANE_ROOT/rust" && cargo test --offline --locked --release -p exact-location)
cat entity.lsrk store.lsrk url.lsrk maps.lsrk model.lsrk values.lsrk codec.lsrk restore.lsrk projection.lsrk redirect.lsrk api.lsrk cases.lsrk tests.lsrk > "$S/location.lsrk"
"$LASER" test "$S/location.lsrk" --target=native64
"$LASER" build "$S/location.lsrk" --target=native64 --release --lean --emit-abi "$S/native"
clang -std=c11 -O3 -ffp-contract=off -c "$S/native/location.c" -o "$S/location.o"
export LOC_BINDINGS=$(find "$S/native" -name '*.rs' | head -1)
sed -e "/^use crate::/d" -e "s/first.destination.clone()/first.destination().clone()/g" -e "s/primary.destination.params.clone()/primary.destination().params().clone()/g" "$LANE_ROOT/rust/location/src/trial/cases.rs" > "$S/cases.rs"
libs=()
while read -r dir; do libs+=(-L "dependency=$dir"); done < <(find "$CARGO_TARGET_DIR/release" -name 'lib*.*' -exec dirname {} \; | sort -u)
(cd "$LANE_ROOT/rust" && rustc -C lto=thin --edition=2021 -O "$LANE_ROOT/laser/examples/exact3/location/oracle/check.rs" "${libs[@]}" --extern exact_location="$(find "$CARGO_TARGET_DIR/release" -name 'libexact_location*.rlib' | head -1)" -C link-arg="$S/location.o" -o "$S/check")
"$S/check"
"$LASER" build "$S/location.lsrk" --target=wasm32 --release --lean -o "$S/location.wasm"
node oracle/wasm.js "$S/location.wasm"
