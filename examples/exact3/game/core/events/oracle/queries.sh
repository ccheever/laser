#!/bin/bash
set -euo pipefail
out=$TMPDIR
cd "$RUST_TREE/game"
python3 "$E/oracle/compile.py" "$out/harvest.log" --test "$E/oracle/queries.rs" -o "$out/queries"
EVENTS_LOG="$out/queries.bin" "$out/queries" --nocapture --test-threads=1 >"$out/queries.log"
