#!/usr/bin/env bash
set -euo pipefail
python3 oracle/shared.py
s="$EA_BUILD"
d="$s/consumer"
mkdir -p "$d"
cp shared/api.lsrk shared/consumer.lsrk "$d/"
"$LASER" test "$d/consumer.lsrk" --target=native64 --native-timeout-ms 3600000
PATH="$s:$PATH" "$LASER" build "$d/consumer.lsrk" --target=wasm32 --release --lean -o "$s/consumer.wasm"
node oracle/wasm.js "$s/consumer.wasm"
