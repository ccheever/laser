#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/drift"
cd "$out/drift"
python3 "$here/observe.py"
cp -R "$RUST_TREE/game/core/tests/games" .
cp "$RUST_TREE/game/core/tests/lending.rs" .
mapfile -t libs < <(python3 - "$out/guards/libs.jsonl" <<'PY'
from pathlib import Path
import json, sys
dirs = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(dirs):
    print('-Ldependency=' + str(path))
PY
)
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    --extern exact_game_drift="$CARGO_TARGET_DIR/debug/libexact_game_drift.rlib" \
    "${libs[@]}" "$out/drift/miri.rs" -o "$out/drift/record"
cd "$out/drift"
./record --exact a_checkpoint_guards_a_restore_and_forks_dropped_in_either_order > rust.log 2>&1 || { tail -16 rust.log; exit 1; }
grep '^test result:' rust.log
