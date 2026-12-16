#!/bin/bash
set -euo pipefail
out=$1
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out"
cmp directory.txt "$here/directory.txt"
python3 "$here/vectors.py"
"$LASER" test directory_test.lsrk --target=native64 | tee directory-tests.log
"$LASER" build directory_driver.lsrk --lean --release --target=wasm32 -o directory.wasm
python3 "$here/../sweep.py" "$here/../mutate.py" directory -- directory_test.lsrk "$here/check.sh" | tee directory-mutants.log
mkdir list_owner
cd list_owner
python3 "$here/session.py"
