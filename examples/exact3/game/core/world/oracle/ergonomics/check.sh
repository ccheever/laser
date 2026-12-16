#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
# The EntityMap recorder runs the entire second cow_paging_020 case.
cd "$out/entities"
cmp ergonomics.txt "$here/ergonomics.txt"
python3 "$here/vectors.py"
"$LASER" test wide_tests.lsrk --target=native64 | tee wide.log
"$LASER" build wide_driver.lsrk --lean --release --target=wasm32 -o wide.wasm
node "$here/wasm.mjs" | tee wide-wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- wide_driver.lsrk *.bin "$here/wasm.mjs" "$here/check.sh" | tee wide-mutants.log
