#!/usr/bin/env bash
set -eu
release="$CARGO_TARGET_DIR/release"
cargo build --release --offline --locked --manifest-path ../../../../Cargo.toml -p laser-ir -p laser-syntax -p laser-pilot
dirs=(-L "dependency=$release/deps")
for dir in "$release/build/"laser-*/*/out; do dirs+=(-L "dependency=$dir"); done
rustc --edition 2024 -O oracle/pilot.rs "${dirs[@]}" --extern laser_pilot="$release/liblaser_pilot.rlib" --extern laser_ir="$release/liblaser_ir.rlib" --extern laser_syntax="$release/liblaser_syntax.rlib" -o "$INTL_PILOT"
