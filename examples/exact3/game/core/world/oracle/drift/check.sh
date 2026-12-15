#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/drift"
cmp hashes.txt "$here/hashes.txt"
sha256sum -c "$here/drift.sha256"
sha256sum -c "$here/derived.sha256"
python3 "$here/vectors.py"
"$LASER" test drift_test.lsrk --target=native64 | tee tests.log
"$LASER" build drift_driver.lsrk --lean --release --target=wasm32 -o drift.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/mutate.py" | tee mutations.log
python3 "$here/published.py"
"$LASER" test published_tests.lsrk --target=native64 | tee published-tests.log
"$LASER" build published_driver.lsrk --lean --release --target=wasm32 -o published.wasm
node "$here/published.mjs" | tee published-wasm.log
python3 "$here/derived_mutate.py" | tee derived-mutations.log
bash "$here/frame.sh" "$out"
