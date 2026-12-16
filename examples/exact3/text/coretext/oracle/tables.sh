#!/bin/bash
set -euo pipefail
cp "$src/oracle/tables.rs" font_check.rs
cp "$src/oracle/wide.rs" .
cp "$RUST_TREE/text/coretext/src/certify.rs" .
mkdir -p certify
cp "$RUST_TREE/text/coretext/src/certify/tables.rs" certify/
if [[ ${1:-} == portable ]]; then
    cp "$src/oracle/portable_ffi.rs" .
    rustc --edition=2021 -O -Coverflow-checks=off --cfg ct_headless --extern laser_ct=liblaser_ct.rlib -Lnative=. font_check.rs -o font_check
else
    python3 "$src/oracle/link.py" font_check.rs font_check
fi
./font_check | tee tables.log
