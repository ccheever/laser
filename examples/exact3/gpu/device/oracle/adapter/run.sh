#!/usr/bin/env bash
set -eu
python3 oracle/adapter/install.py
rustc --edition 2021 --crate-type=rlib --crate-name gd_api "$S/abi/device.rs" -L native="$S" -l static=gd -o "$S/libgd_api.rlib"
export RUSTFLAGS="--extern gd_api=$S/libgd_api.rlib -L dependency=$S -L native=$S -A dead_code -A unused_imports"
cargo test -j1 --no-fail-fast --manifest-path "$S/integrated/Cargo.toml" --workspace --lib --tests --offline --locked -- --test-threads=1
