#!/usr/bin/env bash
set -euo pipefail
d=$(mktemp -d "${TMPDIR:?}/shapes.XXXXXXXX")
. oracle/join.sh
cat oracle/{fixtures,polygons,horizontal,boundaries}.jsonl >"$d/cases.jsonl"
"$LASER" build "$d/shapes.lsrk" --target=wasm32 --release --lean -o "$d/replay.wasm" >"$d/build.log"
node oracle/replay.mjs "$d/replay.wasm" "$d/cases.jsonl"
