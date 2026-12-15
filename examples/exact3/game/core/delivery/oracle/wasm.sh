#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
awk '/^pub fn test_gc_delivery_/ {print "@export_abi"} {print}' replay.lsrk > tests.lsrk
cat "$here/folds.lsrk" >> tests.lsrk
"$LASER" verify tests.lsrk --lean --target=native64 --json > tests.json
"$LASER" build tests.lsrk --release --lean --target=wasm32 -o tests.wasm \
    --wasm-ld-arg -zstack-size=1048576
node "$here/wasm.mjs" | tee wasm.json
(cd "$here/../.." && bash delivery/oracle/fault.sh garden-wasm) | tee garden-wasm.log
