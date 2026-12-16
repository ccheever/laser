#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/entities"
cmp entities.txt "$here/entities.txt"
python3 "$here/vectors.py"
"$LASER" test entities_test.lsrk --target=native64 | tee tests.log
"$LASER" build entities_driver.lsrk --lean --release --target=wasm32 -o entities.wasm
python3 "$here/../sweep.py" "$here/../mutate.py" entities -- entities_test.lsrk "$here/check.sh" | tee mutations.log
