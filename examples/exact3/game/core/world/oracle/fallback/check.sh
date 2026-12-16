#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/fallback"
cmp cost.txt "$here/cost.txt"
python3 "$here/vectors.py"
sha256sum -c "$here/fallback.sha256"
for suite in fallback cost; do
    "$LASER" test "${suite}_tests.lsrk" --target=native64 | tee "$suite-tests.log"
    "$LASER" build "${suite}_driver.lsrk" --lean --release --target=wasm32 -o "$suite.wasm"
    node "$here/wasm.mjs" "$suite" | tee "$suite-wasm.log"
done
python3 "$here/../sweep.py" "$here/mutate.py" -- fallback_driver.lsrk cost_driver.lsrk fallback.bin cost.bin "$here/wasm.mjs" "$here/check.sh" | tee mutations.log
