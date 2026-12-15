#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/location/lane-env.sh
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
cd "$LANE_ROOT/laser/examples/exact3/location"
clang -std=c11 -ffp-contract=off -O3 -c "$S/native/location.c" -o "$S/location.o"
ar rcs "$S/libloc_native.a" "$S/location.o"
(cd "$LANE_ROOT/rust" && rustc --edition=2021 --crate-name loc_k --crate-type rlib -O "$S/native/location.rs" -L "$S" -l static=loc_native -o "$S/libloc_k.rlib")
if [[ ! -e "$S/overlay/Cargo.lock" ]]; then
  cp -cR "$LANE_ROOT/rust" "$S/overlay"
fi
python3 oracle/adapter/overlay.py
export CARGO_TARGET_DIR="$S/integration-target"
export RUSTFLAGS="-L dependency=$S --extern loc_k=$S/libloc_k.rlib"
export RUSTDOCFLAGS="$RUSTFLAGS"
cd "$S/overlay"
cargo test --offline --locked --release -p exact-location -p exact-route
cargo test --offline --locked -p exact-location
