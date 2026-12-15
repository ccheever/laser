#!/usr/bin/env bash
set -eu
lib=$S/pilot-build/release
# Do not feed LLVM bitcode from the workspace's thin-LTO profile to ld64.
CARGO_PROFILE_RELEASE_LTO=off cargo build --target-dir "$S/pilot-build" --offline --locked --manifest-path "$LASER_TREE/Cargo.toml" --release -p laser-pilot -p laser-ir -p laser-syntax
rustc -O --edition 2024 oracle/pilot.rs --extern laser_ir="$lib/liblaser_ir.rlib" --extern laser_pilot="$lib/liblaser_pilot.rlib" --extern laser_syntax="$lib/liblaser_syntax.rlib" -L dependency="$lib/deps" -o "$S/pilot"
"$S/pilot" "$S/tests.lsrk"
