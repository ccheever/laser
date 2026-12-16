#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/construct"
cmp factories.txt "$here/factories.txt"
python3 "$here/vectors.py"
"$LASER" test construct_tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o construct.wasm
python3 "$here/../sweep.py" "$here/mutate.py" -- construct_tests.lsrk "$here/check.sh" | tee mutations.log
