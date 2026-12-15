#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/transform_guard"
sha256sum -c "$here/changes.sha256"
python3 "$here/vectors.py"
"$LASER" test changes_tests.lsrk --target=native64 | tee tests.log
"$LASER" build changes_driver.lsrk --lean --release --target=wasm32 -o changes.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../mutate.py" transform_guard | tee mutations.log
