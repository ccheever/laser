#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/maps"
cmp maps.txt "$here/maps.txt"
python3 "$here/vectors.py"
"$LASER" test map_tests.lsrk --target=native64 | tee map-tests.log
"$LASER" build map_driver.lsrk --lean --release --target=wasm32 -o maps.wasm
node "$here/wasm.mjs" | tee map-wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- map_driver.lsrk maps.bin "$here/wasm.mjs" "$here/check.sh" | tee map-mutations.log
