#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
world="$(cd "$here/../.." && pwd -P)"
mkdir "$out/dense"
cd "$out/dense"
cp "$out/libs" .
bash "$here/record.sh" "$PWD"
cmp dense.txt "$here/dense.txt"
python3 "$here/project.py" | cmp "$world/dense/geometry.lsrk" -
cat "$world"/../vendor/game/data/{text,digest}.lsrk \
    "$world"/vendor/game/store/{types,query/dense,store/allocator}.lsrk \
    "$world"/dense/{geometry,twins,digest}.lsrk "$here/replay.lsrk" > driver.lsrk
python3 "$here/vectors.py"
"$LASER" test dense_tests.lsrk --target=native64 | tee dense-tests.log
"$LASER" build driver.lsrk --lean --release --target=native64 --emit-abi dense_abi --static-lib libdriver.a > native.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
cp "$here/native.rs" .
d="$PWD"
cd "$RUST_TREE/game"
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "$d/native.rs" -Lnative="$d" -lstatic=driver -o "$d/run-dense"
cd "$d"
./run-dense | tee native-replay.log
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- driver.lsrk dense.txt dense-*.bin "$here/wasm.mjs" "$here/check.sh" | tee dense-edits.log
