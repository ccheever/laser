#!/bin/bash
set -euo pipefail
out=$1
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out"
cmp writes.txt "$here/writes.txt"
python3 "$here/vectors.py"
"$LASER" test writes_test.lsrk --target=native64 | tee writes-tests.log
"$LASER" build writes_driver.lsrk --lean --release --target=wasm32 -o writes.wasm
python3 "$here/../sweep.py" "$here/../mutate.py" writes -- writes_test.lsrk "$here/check.sh" | tee writes-mutants.log
