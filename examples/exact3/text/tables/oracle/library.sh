#!/bin/bash
set -eu
cd "$TT_ROOT"
cat gen_{lb,bidi,grapheme,script}.lsrk trie.lsrk lb.lsrk bidi.lsrk grapheme.lsrk script.lsrk > "$TMPDIR/tables.lsrk"
cd "$TMPDIR"
for target in native64 wasm32; do
    "$LASER" verify tables.lsrk --target="$target" --lean --json > "$target.json"
done
"$LASER" build tables.lsrk --lean --target=native64 --release --emit-abi native
"$LASER" build tables.lsrk --lean --target=wasm32 --release -o tables.wasm
