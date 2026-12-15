#!/usr/bin/env bash
source "$LANE_ROOT/lane-env.sh"
set -eu
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
lib=$CARGO_TARGET_DIR/release
cargo build --offline --locked --manifest-path "$LANE_ROOT/laser/Cargo.toml" --release -p laser-pilot -p laser-ir -p laser-syntax
rustc -O --edition 2024 oracle/pilot.rs --extern laser_ir="$lib/liblaser_ir.rlib" --extern laser_pilot="$lib/liblaser_pilot.rlib" --extern laser_syntax="$lib/liblaser_syntax.rlib" -L dependency="$lib/deps" -o "$S/pilot"
"$S/pilot" "$S/tests.lsrk"
