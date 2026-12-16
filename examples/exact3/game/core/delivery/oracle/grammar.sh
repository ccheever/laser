#!/bin/bash
set -euo pipefail
out=$1
d=$(cd "$(dirname "$0")" && pwd -P)
cd "$out"
libs=()
while IFS= read -r libdir; do libs+=("$libdir"); done < <(python3 "$d/libs.py" libs.jsonl)
cp "$d/grammar.rs" "$d/cursor.rs" .
GC_DETACHED="$out/detached/abi/transfer.rs" GC_PENDING="$out/pending/abi/pending.rs" GC_ABI="$out/abi/gc.rs" GC_LZ="$d/adapter/lz.rs" GC_ADAPTER="$d/adapter/outbox.rs" \
rustc --edition 2021 -O -C overflow-checks=yes "${libs[@]}" -Lnative="$out" -lstatic=gc -lstatic=pending -lstatic=detached \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" grammar.rs -o grammar
./grammar | tee grammar.log
