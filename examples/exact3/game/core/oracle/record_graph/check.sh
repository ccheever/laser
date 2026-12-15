#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
dir="$out/record-graph"
mkdir "$dir"
cd "$dir"
cp "$here/"{keys,app}.lsrk .
python3 - "$here/.." <<'PY'
import json
from pathlib import Path
import sys
sys.path.insert(0,sys.argv[1])
from imports import dependencies, provider
accepted = json.loads(Path('../imports.json').read_text())['accepted']
assert set(dependencies(['GcCue'])) <= set(accepted)
Path('fields.lsrk').write_text(provider(['GcCue']))
PY
"$LASER" test app.lsrk --target=native64 | tee native.log
"$LASER" build app.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libfields.a
"$LASER" build app.lsrk --lean --release --target=wasm32 -o app.wasm
node "$here/wasm.mjs" | tee wasm.log
