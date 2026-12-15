#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
mkdir -p "$CARGO_TARGET_DIR/contract-syntax"
work=$(mktemp -d "$CARGO_TARGET_DIR/contract-syntax/session.XXXXXXXX")
cd "$work"
cp "$src"/*.lsrk .
"$LASER" test tests.lsrk
"$LASER" build tests.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libtests.a"
"$LASER" build tests.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_session_probe --wasm-export laser_cs_storage_probe --wasm-export laser_cs_occurrence_probe --wasm-export laser_cs_read_guard
node "$src/wasm.js"
