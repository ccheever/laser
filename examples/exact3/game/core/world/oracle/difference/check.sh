#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/difference"
cmp differences.txt "$here/differences.txt"
python3 "$here/vectors.py"
"$LASER" test difference_tests.lsrk --target=native64 | tee tests.log
"$LASER" build difference_driver.lsrk --lean --release --target=wasm32 -o difference.wasm
python3 "$here/../sweep.py" "$here/../mutate.py" difference -- difference_tests.lsrk "$here/check.sh" | tee mutations.log
