#!/bin/sh
set -e
cd "$(dirname "$0")"
rustc --edition 2024 --crate-type cdylib -C opt-level=3 -C target-cpu=native -C codegen-units=1 -C panic=abort \
    -o market.dylib market.rs
