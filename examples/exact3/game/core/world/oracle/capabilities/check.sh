#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
bash "$here/record.sh" "$out"
cd "$out/capabilities"
cmp capabilities.txt "$here/capabilities.txt"
cmp capability_reasons.txt "$here/capability_reasons.txt"
python3 "$here/vectors.py"
"$LASER" test capabilities_test.lsrk --target=native64 | tee tests.log
"$LASER" build capabilities_driver.lsrk --lean --release --target=wasm32 -o capabilities.wasm
python3 "$here/../mutate.py" capabilities | tee mutations.log
