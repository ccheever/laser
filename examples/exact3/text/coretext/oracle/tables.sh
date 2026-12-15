#!/bin/bash
set -euo pipefail
cp "$src/oracle/tables.rs" font_check.rs
cp "$RUST_TREE/text/coretext/src/certify.rs" .
mkdir -p certify
cp "$RUST_TREE/text/coretext/src/certify/tables.rs" certify/
python3 "$src/oracle/link.py" font_check.rs font_check
./font_check | tee tables.log
