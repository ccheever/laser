#!/bin/bash
set -euo pipefail
out=$1
here=$(cd "$(dirname "$0")" && pwd -P)
cd "$out"
libs=()
while IFS= read -r libdir; do libs+=("$libdir"); done < <(python3 "$here/../libs.py" libs.jsonl)
cp "$here/directions.rs" .
GC_ABI="$out/probed.rs" GC_LZ="$here/lz.rs" \
rustc --edition 2021 -O -C overflow-checks=yes "${libs[@]}" -Lnative="$out" -lstatic=gc \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" directions.rs -o directions
python3 "$here/directions.py" "$out"
