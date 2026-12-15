#!/bin/bash
source "${LANE_ROOT:?source lane-env.sh first}/lane-env.sh"
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch"
g="$LANE_ROOT/laser/examples/exact3/game/core"
out=$(mktemp -d "$TMPDIR/base.XXXXXXXX")
echo "Results in $out"
cd "$g"
cat types.lsrk base/{fnv,utf8,chance,world_chance}.lsrk oracle/base/growth.lsrk > "$out/gc.lsrk"
cat "$out/gc.lsrk" base/{roll_at,shared_tests,chance_tests}.lsrk > "$out/tests.lsrk"
cd "$out"
"$LASER" test tests.lsrk --target=native64
for target in native64 wasm32; do
    "$LASER" verify gc.lsrk --lean --target="$target" > "$target.log"
    grep 'LEAN CHECKED' "$target.log"
done
"$LASER" build gc.lsrk --lean --release --target=native64 --emit-abi abi --static-lib libgc.a > build.log
"$LASER" build gc.lsrk --lean --release --target=wasm32 -o gc.wasm
export GC_ABI="$out/abi/gc.rs"
cd "$LANE_ROOT/rust/game"
cargo build --offline --locked --release -p exact-game-core --message-format=json > "$out/cargo.jsonl"
mapfile -t libs < <(python3 - "$out/cargo.jsonl" <<'PY'
import json, sys
from pathlib import Path
artifacts = [json.loads(row) for row in open(sys.argv[1])]
dirs = {str(Path(f).parent) for a in artifacts for f in a.get("filenames", [])}
for path in sorted(dirs):
    print("-Ldependency=" + path)
PY
)
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" -Lnative="$out" -lstatic=gc "$g/oracle/base/reference.rs" -o "$out/oracle"
cd "$out"
./oracle > reference.txt
node "$g/oracle/base/wasm.mjs"
python3 "$g/oracle/base/mutate.py"
python3 "$g/oracle/base/measure.py" roll
