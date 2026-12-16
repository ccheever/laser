#!/bin/bash
set -euo pipefail
out=$1
d=$(cd "$(dirname "$0")" && pwd -P)
cd "$out"
libs=()
while IFS= read -r libdir; do libs+=("$libdir"); done < <(python3 "$d/libs.py" libs.jsonl)
lib="$CARGO_TARGET_DIR/debug"
cp "$d/bench.rs" .
GC_ABI="$out/abi/gc.rs" GC_DETACHED="$out/detached/abi/transfer.rs" GC_PENDING="$out/pending/abi/pending.rs" GC_CAPS="$d/adapter/caps.rs" GC_ADAPTER="$d/adapter/outbox.rs" \
rustc --edition 2021 -O -C debug-assertions=yes -C overflow-checks=yes "${libs[@]}" \
    -Lnative="$out" -lstatic=gc -lstatic=pending -lstatic=detached \
    --extern exact_game_core="$lib/libexact_game_core.rlib" \
    --extern exact_game_store="$lib/libexact_game_store.rlib" bench.rs -o compare
./compare compare | tee owner.log
