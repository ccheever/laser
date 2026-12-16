#!/bin/bash
set -euo pipefail
out=${1:?output directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
bash "$here/seed.sh" "$out"
cd "$out"
cmp hash.txt "$here/hash.txt"
cmp hash-seed.txt "$here/hash-seed.txt"
python3 "$here/vectors.py"
"$LASER" test hash_test.lsrk --target=native64 | tee hash-tests.log
"$LASER" build hash_driver.lsrk --lean --release --target=wasm32 -o hash.wasm
python3 "$here/../sweep.py" "$here/mutate.py" -- hash_test.lsrk "$here/check.sh" | tee hash-mutants.log
