#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
mkdir -p "$S/cases" "$S/vectors"
find "$S/cases" "$S/vectors" -type f -delete
python3 oracle/instrument.py
rlib=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_operation-*.rlib' | head -1)
"$(cd "$R" && rustup which rustc)" --test --edition 2021 -O -C lto=thin "$S/checks/main.rs" --extern exact_operation="$rlib" -C link-arg="$S/op.o" -o "$S/replay"
"$S/replay" --test-threads=1
python3 oracle/cases.py
