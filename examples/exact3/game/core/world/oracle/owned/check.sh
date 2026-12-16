#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/owned"
cmp owned.txt "$here/owned.txt"
python3 "$here/vectors.py"
"$LASER" test owned_test.lsrk --target=native64 | tee tests.log
"$LASER" build owned_driver.lsrk --lean --release --target=wasm32 -o owned.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/../mutate.py" owned -- owned_test.lsrk "$here/check.sh" | tee mutations.log
