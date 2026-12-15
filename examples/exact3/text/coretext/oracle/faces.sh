#!/bin/bash
set -euo pipefail
cd "$d"
cp "$src/oracle/faces.rs" face_check.rs
cmp "$RUST_TREE/text/coretext/src/certify.rs" certify.rs
cmp "$RUST_TREE/text/coretext/src/certify/tables.rs" certify/tables.rs
python3 "$src/oracle/link.py" face_check.rs face_check
./face_check | tee faces.log
