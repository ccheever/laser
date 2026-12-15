#!/bin/bash
source /Users/ccheever/k-port/lanes/game-math/lane-env.sh
set -euo pipefail
export O="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch/"
cd "$LANE_ROOT/rust/game"
soft=$(cargo test --offline --locked --release -p exact-game-math --no-run --message-format=json |
    python3 -c 'import json,sys
for v in map(json.loads,sys.stdin):
    if v.get("target",{}).get("name")=="libm" and "force-soft-floats" in v["features"]:
        print(next(p for p in v["filenames"] if p.endswith(".rlib")))')
rustc --edition 2021 -O --extern libm="$soft" "$LANE_ROOT/laser/examples/exact3/game/math/oracle/exhaustive.rs" \
    -C link-arg="$O/math.o" -o "$O/exhaustive"
"$O/exhaustive"
