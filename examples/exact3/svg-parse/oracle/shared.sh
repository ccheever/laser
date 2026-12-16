#!/usr/bin/env bash
source "$(dirname "$0")/env.sh"
python3 oracle/publish.py "$D/published"
python3 oracle/shared.py "$D"
client="$D/consumer/client.lsrk"
"$LASER" test "$client" --target=native64 --json >"$D/client.json" || { cat "$D/client.json"; exit 1; }
count=$(grep -c '^fn test_svg_' "$client")
python3 - "$D/client.json" "$client" "$count" <<'PY'
import json, sys
from pathlib import Path
report = json.loads(Path(sys.argv[1]).read_text())
assert report['ok'] and report['passed'] == int(sys.argv[3])
entry, = report['entries']
assert Path(entry['path']).resolve() == Path(sys.argv[2]).resolve()
assert entry['status'] == 'complete'
assert all(t['status'] == 'passed' for t in entry['tests'])
print(report['passed'], 'imported three-arm passes')
PY
if command -v wasm-ld >/dev/null; then
    "$LASER" build "$client" --target=wasm32 --release --lean -o "$D/client.wasm"
    node oracle/wasm.mjs "$count" "$D/client.wasm"
fi
