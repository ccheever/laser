#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
world="$(cd "$here/../.." && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/guards"
cmp holds.txt "$here/holds.txt"
python3 "$here/project.py" | cmp "$world/holds.lsrk" -
cat "$world/../types.lsrk" "$world/vendor/game/store/types.lsrk" \
    "$world/holds.lsrk" "$world/guards.lsrk" "$here/replay.lsrk" > guards.lsrk
python3 "$here/vectors.py"
"$LASER" test guard-tests.lsrk --target=native64 | tee tests.log
"$LASER" build guards.lsrk --lean --release --target=wasm32 -o guards.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/mutate.py" -- guard-tests.lsrk "$here/check.sh" | tee mutations.log
