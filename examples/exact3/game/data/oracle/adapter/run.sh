#!/bin/bash
set -euo pipefail
source /Users/ccheever/k-port/lanes/game-data/lane-env.sh
test ! -e "$S/overlay"
cp -cR "$LANE_ROOT/rust" "$S/overlay"
python3 oracle/adapter/overlay.py
diff -r "$LANE_ROOT/rust/game/data/tests" "$S/overlay/game/data/tests"
diff -r "$LANE_ROOT/rust/game/input" "$S/overlay/game/input"
cd "$S/overlay/game"
llvm-ar rcsD "$S/libgd.a" "$S/gd.o"
rustc --crate-type rlib --edition=2021 --crate-name gd_ffi -Copt-level=3 "$S/abi/gd.rs" \
    -L "native=$S" -l static=gd -o "$S/libgd_ffi.rlib"
export CARGO_TARGET_DIR="$S/target"
export RUSTFLAGS="${RUSTFLAGS:-} -Ldependency=$S --extern gd_ffi=$S/libgd_ffi.rlib"
export RUSTDOCFLAGS="${RUSTDOCFLAGS:-} -Ldependency=$S --extern gd_ffi=$S/libgd_ffi.rlib"
for crate in exact-game-data exact-game-input; do
    cargo test --offline --locked -p "$crate" | tee "$S/$crate.log"
done
