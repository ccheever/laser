#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
cd "$out"
python3 "$GC_ROOT/oracle/join.py" "$out"
python3 "$GC_ROOT/oracle/imports.py" "$out"
cat locations
"$LASER" verify joined.lsrk --lean --target=native64 --json > joined-native64.json
"$LASER" build joined.lsrk --lean --release --target=native64 \
    --emit-abi combined --static-lib libjoined.a > joined-build.log
head -3 joined-build.log
"$LASER" verify joined.lsrk --lean --target=wasm32 --json > joined-wasm32.json
"$LASER" build joined.lsrk --lean --release --target=wasm32 -o joined.wasm
