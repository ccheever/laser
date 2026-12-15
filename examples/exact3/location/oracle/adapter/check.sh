#!/usr/bin/env bash
set -eu
clang -std=c11 -ffp-contract=off -O3 -c "$S/native/location.c" -o "$S/location.o"
ar rcs "$S/libloc_native.a" "$S/location.o"
(cd "$RUST_TREE" && rustc --edition=2021 --crate-name loc_k --crate-type rlib -O "$S/native/location.rs" -L "$S" -l static=loc_native -o "$S/libloc_k.rlib")
python3 oracle/adapter/overlay.py
export CARGO_TARGET_DIR="$S/integration-target"
# Preserve each argument even when the target path contains spaces.
export CARGO_ENCODED_RUSTFLAGS="-L"$'\x1f'"dependency=$S"$'\x1f'"--extern"$'\x1f'"loc_k=$S/libloc_k.rlib"
export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
cd "$S/overlay"
cargo test --offline --locked --release -p exact-location -p exact-route
cargo test --offline --locked -p exact-location
