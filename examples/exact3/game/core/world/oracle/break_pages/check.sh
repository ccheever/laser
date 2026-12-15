#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
python3 "$here/record.py" "$out"
cd "$out/break_pages"
cmp observed.txt "$here/observed.txt"
python3 "$here/vectors.py"
"$LASER" test tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/mutate.py" | tee mutations.log
mkdir owner
cd owner
python3 "$here/owner.py"
