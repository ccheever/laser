#!/usr/bin/env bash
set -euo pipefail
src="$EA_BUILD/pilot-src"
target="$EA_BUILD/pilot-build"
mkdir -p "$src"
# Build against an unchanged export of the exact compiler commit.
repo="$(git -C "${LASER_SOURCE:-$(dirname "$(command -v "$LASER")")}" rev-parse --show-toplevel)"
git -C "$repo" archive HEAD Cargo.toml Cargo.lock crates | tar -x -C "$src"
cargo build --offline --locked --release --target-dir "$target" --manifest-path "$src/Cargo.toml" -p laser-ir -p laser-pilot
deps=()
for dir in "$target"/release/build/*/*/out; do deps+=(-L "dependency=$dir"); done
rustc "${deps[@]}" -O --edition=2021 oracle/pilot.rs -L "dependency=$target/release/deps" \
    --extern laser_ir="$target/release/liblaser_ir.rlib" --extern laser_pilot="$target/release/liblaser_pilot.rlib" -o "$EA_BUILD/pilot"
