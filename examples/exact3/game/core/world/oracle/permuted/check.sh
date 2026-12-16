#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/permuted"
cmp visits.txt "$here/visits.txt"
python3 "$here/vectors.py"
"$LASER" test tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
"$LASER" build driver.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libdriver.a > native.log
cp "$here/native.rs" .
d=$PWD
(
    cd "$RUST_TREE/game"
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "$d/native.rs" -Lnative="$d" -lstatic=driver -o "$d/run"
)
./run | tee native-replay.log
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- driver.lsrk seed-*.bin "$here/wasm.mjs" "$here/check.sh" | tee mutations.log
