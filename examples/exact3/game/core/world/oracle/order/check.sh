#!/bin/bash
set -euo pipefail
out=${1:?output directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
world="$(cd "$here/../.." && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/order"
cmp order.txt "$here/order.txt"
cat "$world/vendor/game/store/query/mask.lsrk" "$world/dense/order.lsrk" "$here/replay.lsrk" > driver.lsrk
python3 "$here/vectors.py"
"$LASER" test tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
"$LASER" test small.lsrk --target=native64 | tee control.log
python3 "$here/../sweep.py" "$here/mutate.py" -- small.lsrk "$here/check.sh" | tee mutations.log
