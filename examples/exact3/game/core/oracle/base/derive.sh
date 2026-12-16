#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
owner="$g/../derive/oracle"
work="$out/derive-rows"
mkdir -p "$work"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
python3 - "$work" "$CARGO_TARGET_DIR" "${libs[@]}" <<'PY'
from pathlib import Path
import json,sys
work=Path(sys.argv[1])
rlib=Path(sys.argv[2])/'release/libexact_game_core.rlib'
cmd=['rustc','--edition=2021','--extern','exact_game_core='+str(rlib),*sys.argv[3:]]
(work/'rustc.json').write_text(json.dumps(cmd))
PY
TMPDIR="$work" CARGO_PKG_NAME=exact-game-core python3 "$owner/core_shapes.py" > "$work/shapes.txt"
cmp "$owner/core_shapes.txt" "$work/shapes.txt"
echo "Verified $(wc -l < "$work/shapes.txt") Core shapes with Game Derive"
