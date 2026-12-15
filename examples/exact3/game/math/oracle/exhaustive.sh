#!/bin/bash
set -euo pipefail
cd "$RUST_TREE/game"
soft=$(cargo test --offline --locked --release -p exact-game-math --no-run --message-format=json |
    python3 -c 'import json,sys
for v in map(json.loads,sys.stdin):
    if v.get("target",{}).get("name")=="libm" and "force-soft-floats" in v["features"]:
        print(next(p for p in v["filenames"] if p.endswith(".rlib")))')
rustc --edition 2021 -O --extern libm="$soft" "$(dirname "$0")/exhaustive.rs" \
    -C link-arg="$O/math.o" -o "$O/exhaustive"
"$O/exhaustive"
