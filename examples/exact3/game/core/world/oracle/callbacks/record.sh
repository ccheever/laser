#!/bin/bash
set -euo pipefail
out=${1:?output directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/callbacks"
cd "$out/callbacks"
export CARGO_PROFILE_DEV_DEBUG=0
python3 "$here/observe.py"
work=$PWD
cd "$RUST_TREE/game"
cargo build --offline --locked -p exact-game-core --message-format=json > "$work/libs.jsonl"
mapfile -t libs < <(python3 - "$work/libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
paths = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(paths):
    print('-Ldependency=' + str(path))
PY
)
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    "${libs[@]}" "$work/callbacks.rs" -o "$work/record"
cd "$work"
./record --test-threads=1 > rust.log 2>&1 || { tail -18 rust.log; exit 1; }
grep '^test result:' rust.log
