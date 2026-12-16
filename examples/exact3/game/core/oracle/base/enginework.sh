#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g=$GC_ROOT
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-core -p exact-game-physics-3d \
    --message-format=json > "$out/enginework.jsonl"
mapfile -t libs < <(python3 - "$out/enginework.jsonl" <<'PY'
import json, sys
from pathlib import Path
dirs = {str(Path(f).parent) for item in open(sys.argv[1]) for f in json.loads(item).get("filenames", [])}
for path in sorted(dirs):
    print("-Ldependency=" + path)
PY
)
cp "$g/oracle/base/enginework.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    --extern exact_game_physics_3d="$CARGO_TARGET_DIR/release/libexact_game_physics_3d.rlib" \
    "${libs[@]}" "$out/enginework.rs" -o "$out/enginework"
ENGINEWORK_ABI="$out/shared/enginework-abi/enginework_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/enginework_client.rs" -Lnative="$out/shared" -lstatic=enginework -o "$out/enginework-client"
cd "$out"
./enginework > enginework-rust.txt 2> enginework-input.txt
cmp "$g/oracle/base/enginework-input.txt" enginework-input.txt
cmp "$g/oracle/base/enginework.txt" enginework-rust.txt
./enginework-client > enginework-k.txt
cmp enginework-rust.txt enginework-k.txt
for fault in skip replace; do
    GC_ENGINEWORK_CONTROL="$fault" ./enginework-client > "enginework-$fault.txt"
    if cmp -s enginework-rust.txt "enginework-$fault.txt"; then
        echo "accepted enginework $fault" >&2
        exit 1
    fi
    echo "refused enginework $fault"
done
