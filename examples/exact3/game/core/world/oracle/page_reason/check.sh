#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/page_reason"
cd "$out/page_reason"
cmp ../guards/page.txt "$here/../guards/page.txt"
cmp ../guards/query.txt "$here/../guards/query.txt"
python3 "$here/vectors.py"
"$LASER" test page_tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- page_tests.lsrk "$here/check.sh" | tee mutations.log
