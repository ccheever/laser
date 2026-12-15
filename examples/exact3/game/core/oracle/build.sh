#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
cd "$out"
python3 "$GC_ROOT/oracle/join.py" "$out"
python3 "$GC_ROOT/oracle/imports.py" "$out"
cat locations
bash "$GC_ROOT/oracle/record_graph/check.sh" "$out"
bash "$GC_ROOT/shared/check.sh" "$out"
python3 "$GC_ROOT/oracle/adapter/owner.py" "$out"
verify_joined() {
    local target=$1
    local report="joined-$target.json"
    if ! "$LASER" verify joined.lsrk --lean --target="$target" --json > "$report"; then
        python3 "$GC_ROOT/oracle/diagnose.py" "$report"
        return 1
    fi
}
verify_joined native64
"$LASER" build joined.lsrk --lean --release --target=native64 \
    --emit-abi combined --static-lib libjoined.a > joined-build.log
head -3 joined-build.log
verify_joined wasm32
"$LASER" build joined.lsrk --lean --release --target=wasm32 -o joined.wasm
node "$GC_ROOT/oracle/wasm_exports.mjs"
