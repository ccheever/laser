#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/checkpoints"
cd "$out/checkpoints"
python3 "$here/observe.py"
work=$PWD
mapfile -t libs < <(python3 - "$out/order/libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
dirs = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(dirs):
    print('-Ldependency=' + str(path))
PY
)
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    "${libs[@]}" "$work/dense.rs" -o "$work/record"
cd "$work"
./record --test-threads=1 both_forms_keep_the_same_world seeded_a_restore seeded_a_run_lent small_checkpoint > rust.log 2>&1 || { tail -23 rust.log; exit 1; }
grep '^test result:' rust.log
