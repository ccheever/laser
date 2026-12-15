#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
testfile="shared/${1}_tests.lsrk"
"$LASER" test "$testfile" --target=native64 --json
if [[ $1 = pages || $1 = cache || $1 = patches || $1 = tree || $1 = frames ]]; then
    "$LASER" build "$testfile" --target=wasm32 --release --lean -o "$TMPDIR/guards.wasm"
    node oracle/guards.mjs "$TMPDIR/guards.wasm" "$1"
fi
