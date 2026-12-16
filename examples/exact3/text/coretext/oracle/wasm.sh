#!/bin/bash
set -euo pipefail
cd "$src"
{ bash oracle/join.sh; sed '/^from /d' shared/tests/client.lsrk; cat oracle/replay.lsrk oracle/face_cases.lsrk; python3 oracle/pressure.py; python3 oracle/embed.py oracle/utf.bin.gz; } >"$d/wasm-src.txt"
python3 oracle/mutations.py "$d/wasm-src.txt" "$d/wasm-seeds.json" >"$d/wasm-seeds.txt"
sed '/^pub fn test_/i\
@export_abi
' "$d/wasm-src.txt" "$d/wasm-seeds.txt" >"$d/portable.lsrk"
cd "$d"
"$LASER" build portable.lsrk --target=wasm32 --release --lean --wasm-ld-arg -zstack-size=1048576 -o portable.wasm >wasm.log
node "$src/oracle/wasm.js" portable.wasm | tee wasm-count
