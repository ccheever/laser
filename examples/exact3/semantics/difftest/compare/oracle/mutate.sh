#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
python3 -B oracle/replay.py "$1" "$work" > "$work/replay.lsrk"
"$LASER" build "$work/replay.lsrk" --release --lean --target=wasm32 -o "$work/replay.wasm"
node ../oracle/wasm.js "$work/replay.wasm"
if [[ ${2:-} == replay ]]; then
    "$LASER" test "$work/replay.lsrk" --json > "$work/tests.json"
    PYTHONPATH=../oracle python3 -B - "$work" <<'PY'
from pathlib import Path
import json
import sys
from test_report import checked
work=Path(sys.argv[1])
checked(json.loads((work/'tests.json').read_text()),work/'replay.lsrk')
PY
fi
