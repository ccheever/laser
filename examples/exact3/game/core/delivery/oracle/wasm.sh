#!/bin/bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
sed 's/^pub fn test_gc_delivery_/@export_abi\npub fn test_gc_delivery_/' replay.lsrk > tests.lsrk
cat "$here/folds.lsrk" >> tests.lsrk
"$LASER" verify tests.lsrk --lean --target=native64 --json > tests.json
"$LASER" build tests.lsrk --release --lean --target=wasm32 -o tests.wasm \
    --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576
node "$here/wasm.mjs" | tee wasm.json
