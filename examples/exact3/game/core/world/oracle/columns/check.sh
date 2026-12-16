#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out"
cmp columns.txt "$here/columns.txt"
python3 "$here/vectors.py"
"$LASER" test columns_test.lsrk --target=native64 | tee columns-tests.log
"$LASER" build columns_driver.lsrk --lean --release --target=wasm32 -o columns.wasm
python3 "$here/../sweep.py" "$here/../mutate.py" columns -- columns_test.lsrk "$here/check.sh" | tee columns-mutants.log
mkdir column_owner
cd column_owner
python3 "$here/session.py"
