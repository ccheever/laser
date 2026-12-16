#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
mkdir -p "$CARGO_TARGET_DIR/contract-syntax"
work=$(mktemp -d "$CARGO_TARGET_DIR/contract-syntax/diagnostics.XXXXXXXX")
cd "$work"
cp "$src"/diagnostics*.lsrk "$src/document.lsrk" .
"$LASER" test diagnostics_tests.lsrk
"$LASER" build diagnostics_tests.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libdiagnostics.a"
"$LASER" build diagnostics_tests.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_probe_error --wasm-export laser_cs_probe_refusal
node "$src/diagnostics.js"
