#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
out="${KMUTATE_ROOT:-${S:-${PORT_WORK:-${CARGO_TARGET_DIR:?}/exact3}/collide}}/column"
mkdir -p "$out"
export TMPDIR="$out/"
case "${1:-}" in
    wasm-replay)
        "$LASER" build check_collider.lsrk --dev --lean --target=wasm32 -o "$out/client.wasm"
        node - "$out/client.wasm" <<'JS'
const assert = require('node:assert/strict');
const wasm = require('node:fs').readFileSync(process.argv[2]);
const w = new WebAssembly.Instance(new WebAssembly.Module(wasm)).exports;
const base = w.memory.grow(1)*65536;
const result = new Uint32Array(w.memory.buffer,base,1);
result[0] = 0xffffffff;
assert.equal(w.laser_run_column_tests(base),0);
assert.equal(result[0],0);
JS
        ;;
    replay)
        "$LASER" test check_collider.lsrk --native-timeout-ms 3600000 --target=native64 --json > "$out/client.json" || { cat "$out/client.json"; exit 1; }
        python3 - "$out/client.json" <<'PY'
import json,sys
r=json.load(open(sys.argv[1]))
entry,=r['entries']
assert r['test_report_version']==2 and r['ok'] and r['entry_errors']==0, r
assert entry['status']=='complete' and entry['path']=='check_collider.lsrk'
assert r['passed']==len(entry['tests'])==5 and r['failed']==0, r
assert all(t['status']=='passed' for t in entry['tests'])
assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
PY
        ;;
    '') ./check.sh replay
        if command -v wasm-ld >/dev/null; then ./check.sh wasm-replay; fi ;;
    *) exit 2 ;;
esac
