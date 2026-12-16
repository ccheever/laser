#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/transform"
sha256sum -c "$here/transform.sha256"
python3 "$here/vectors.py"
"$LASER" test transform_tests.lsrk --target=native64 | tee tests.log
"$LASER" build transform_driver.lsrk --lean --release --target=wasm32 -o transform.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/../mutate.py" transform -- transform_tests.lsrk "$here/check.sh" | tee mutations.log
