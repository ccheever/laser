#!/usr/bin/env bash
set -eu
source env.sh
python3 publish.py
# Import only the files an independent consumer vendors.
consumer="$S/shared"
mkdir -p "$consumer"
cp shared/sc_*.lsrk oracle/consumer.lsrk "$consumer/"
"$LASER" test "$consumer/consumer.lsrk" --target=native64
"$LASER" build "$consumer/consumer.lsrk" --target=wasm32 --lean --release -o "$consumer/schema.wasm"
S="$consumer" node oracle/wasm.js
