#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out"
cmp proof.txt "$here/proof.txt"
python3 "$here/vectors.py"
"$LASER" test proof_test.lsrk --target=native64 | tee proof-tests.log
"$LASER" build proof_driver.lsrk --lean --release --target=wasm32 -o proof.wasm
python3 "$here/../sweep.py" "$here/../mutate.py" proof -- proof_test.lsrk "$here/check.sh" | tee proof-mutants.log
"$LASER" test games_test.lsrk --target=native64 | tee games-tests.log
"$LASER" build games_driver.lsrk --lean --release --target=wasm32 -o games.wasm
python3 "$here/../sweep.py" "$here/../mutate.py" games -- games_test.lsrk "$here/check.sh" | tee games-mutants.log
