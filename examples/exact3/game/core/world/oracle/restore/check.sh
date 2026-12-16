#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out"
cmp restore.txt "$here/restore.txt"
cmp restore-seed.txt "$here/restore-seed.txt"
python3 "$here/vectors.py"
"$LASER" test restore_test.lsrk --target=native64 | tee restore-tests.log
"$LASER" build restore_driver.lsrk --lean --release --target=wasm32 -o restore.wasm
python3 "$here/../sweep.py" "$here/../mutate.py" restore -- restore_test.lsrk "$here/check.sh" | tee restore-mutants.log
