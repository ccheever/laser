#!/bin/bash
set -euo pipefail
out=$1
d=$(cd "$(dirname "$0")" && pwd -P)
cd "$out"
libs=()
while IFS= read -r libdir; do libs+=("$libdir"); done < <(python3 "$d/libs.py" libs.jsonl)
GC_ROOT="$d/../.." python3 "$d/../../oracle/base/payloadread_fixture.py"
GC_PAYLOAD_DIR="$out" GC_REGISTERED="$out/registered/abi/delivery.rs" rustc --edition 2021 -O -C overflow-checks=yes \
    "${libs[@]}" -Lnative="$out" -lstatic=delivery_data \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$d/registered.rs" -o compare_records
./compare_records | tee registered.log
