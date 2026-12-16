#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/attribution"
cmp observed.txt "$here/observed.txt"
python3 "$here/vectors.py"
"$LASER" test attribution_test.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- attribution_test.lsrk "$here/check.sh" | tee mutations.log
