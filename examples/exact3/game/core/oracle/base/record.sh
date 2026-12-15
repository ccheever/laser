#!/bin/bash
source "${LANE_ROOT:?}/lane-env.sh"
set -euo pipefail
out=${1:?scratch directory}
g="$LANE_ROOT/laser/examples/exact3/game/core"
export TMPDIR="$LANE_ROOT/scratch"
if [[ ${2:-} != bench ]]; then python3 "$g/oracle/base/inputs.py" "$out"; fi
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
printf '%s\n' "${libs[@]}" > "$out/libs"
if [[ ${2:-} == bench ]]; then exit 0; fi
cp "$g/oracle/base/vectors.rs" "$out/"
printf '#[path="%s/core/src/save/lz.rs"] mod lz;\n' "$PWD" > "$out/source.rs"
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/vectors.rs" -o "$out/record"
cd "$out"
./record
cd "$LANE_ROOT/rust/game"
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$g/oracle/base/reference.rs" -o "$out/addresses"
"$out/addresses" > "$out/reference.txt"
