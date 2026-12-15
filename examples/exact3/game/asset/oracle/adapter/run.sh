#!/bin/bash
set -euo pipefail
export CARGO_TARGET_DIR="$S/target"
here="$PWD/oracle/adapter"
if [[ ! -d "$S/overlay" ]]; then
    cp -a "$RUST_TREE" "$S/overlay"
fi
python3 "$here/overlay.py"
diff -r "$R/tests" "$S/overlay/game/asset/tests"
diff -r "$R/../clips" "$S/overlay/game/clips"
cd "$S/overlay/game"
export RUSTFLAGS="-L$S"
export RUSTDOCFLAGS="$RUSTFLAGS"
cargo build --locked --offline -p exact-game-core
for core in "$CARGO_TARGET_DIR"/debug/build/exact-game-core/*/out/libexact_game_core-*.rlib; do
    if [[ "$core" -ef "$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" ]]; then ln -sf "$core" "$S/$(basename "$core")"; fi
done
libs=()
for dir in "$CARGO_TARGET_DIR"/debug/{deps,build/*/*/out}; do libs+=(-L "dependency=$dir"); done
ar rcsD "$S/libasset.a" "$S/asset.o"
rustc --edition 2021 --crate-type rlib --crate-name ga_ffi -O "$here/bridge.rs" \
    --extern "exact_game_core=$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    "${libs[@]}" -L "native=$S" -l static=asset -o "$S/libga_ffi.rlib"
for package in exact-game-asset exact-game-clips; do
    cargo test --locked --offline -p "$package" | tee "$S/$package.log"
done
rustc --edition 2021 "$here/example.rs" --extern "ga_ffi=$S/libga_ffi.rlib" \
    "${libs[@]}" -L "$S" -o "$S/example"
"$S/example" >"$S/example.log"
cp "$here/probe.rs" asset/examples/k_probe.rs
cargo run --locked --offline -p exact-game-asset --example k_probe >"$S/probe.log"
diff -u "$S/stock-probe.log" "$S/probe.log"
