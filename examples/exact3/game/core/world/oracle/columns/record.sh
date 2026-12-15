#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$out/scratch-target"
export GC_STAGE_LOG="$out/columns.txt" GC_SCRATCH_LOG="$out/columns-loans"
mkdir "$GC_SCRATCH_LOG"
cd "$out/scratch-source/game"
cat core/tests/staged.rs "$here/seed.rs" > "$out/columns.rs"
cargo build --offline --locked -p exact-game-core -p exact-game-store --message-format=json > "$out/columns-libs.jsonl"
mapfile -t libs < <(python3 - "$out/columns-libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
paths = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(paths):
    print('-Ldependency=' + str(path))
PY
)
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test --crate-name columns \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    --extern exact_game_store="$CARGO_TARGET_DIR/debug/libexact_game_store.rlib" \
    "${libs[@]}" "$out/columns.rs" -o "$out/columns"
cd "$out"
./columns --test-threads=1 > columns.log 2>&1 || { tail -35 columns.log; exit 1; }
grep '^test result:' columns.log
test -s columns.txt
