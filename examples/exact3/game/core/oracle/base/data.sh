#!/bin/bash
# Replay the Game Data vectors through Core's single-file projection.
set -euo pipefail
export S="$1/data"
mkdir "$S"
cd "$GC_ROOT/../data"
python3 oracle/base.py > "$S/gd.lsrk"
cat $(cat modules) >> "$S/gd.lsrk"
bash oracle/vectors.sh > "$S/counts"
controls=$(python3 "$GC_ROOT/oracle/base/data_controls.py" "$S/vectors.txt")
python3 oracle/golden.py "$controls"
python3 shared/oracle/replay.py
python3 - <<'PY'
import os
from pathlib import Path
import sys
g = Path(os.environ['GC_ROOT']).resolve()
sys.path.insert(0, str(g/'oracle'))
from shared import internal
out = Path(os.environ['S'])
suite = (out/'shared/suite.lsrk').read_text().splitlines(keepends=True)
while suite[0].startswith('from '):
    suite.pop(0)
modules = []
for name in ['records', 'shapes', 'values', 'diagnostics', 'fields', 'sort']:
    path = g/'shared'/(name+'.lsrk')
    assert path.read_bytes() == (out/'shared'/path.name).read_bytes()
    modules.append(internal(path))
(out/'data.lsrk').write_text('\n'.join(modules) + '\n' + ''.join(suite))
PY
cd "$S"
"$LASER" test data.lsrk --target=native64 --json > tests.json
python3 "$GC_ROOT/oracle/base/test_report.py" data.lsrk tests.json
"$LASER" build data.lsrk --target=wasm32 --lean --release \
    --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o data.wasm
node "$GC_ROOT/../data/oracle/wasm.mjs" data.wasm laser_test_gds_ | tee wasm.log
