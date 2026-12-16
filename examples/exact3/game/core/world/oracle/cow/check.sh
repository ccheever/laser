#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
world="$(cd "$here/../.." && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/cow"
cmp cow.txt "$here/cow.txt"
cat "$world"/vendor/game/store/{types,base/column_stats}.lsrk \
    "$world/../views/audit.lsrk" "$world/column.lsrk" "$here/replay.lsrk" > driver.lsrk
python3 "$here/vectors.py"
"$LASER" test tests.lsrk --target=native64 | tee tests.log
"$LASER" test large.lsrk --target=native64 | tee large.log
"$LASER" build driver.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libdriver.a > native.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
cp "$here/native.rs" .
work=$PWD
cd "$RUST_TREE/game"
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "$work/native.rs" -Lnative="$work" -lstatic=driver -o "$work/native"
cd "$work"
./native | tee native-replay.log
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- tests.lsrk "$here/check.sh" | tee mutations.log
