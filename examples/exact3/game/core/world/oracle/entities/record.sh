#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/entities"
cd "$out/entities"
python3 "$here/observe.py"
# The copy observer already built the exact same fixture dependencies.
mapfile -t libs < <(python3 - "$out/cow/libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
paths = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(paths):
    print('-Ldependency=' + str(path))
PY
)
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    "${libs[@]}" "$out/entities/entities.rs" -o "$out/entities/record"
cd "$out/entities"
./record --test-threads=1 --exact paged_map_ergonomics_and_poisoning seeded_entity_maps wide_values > rust.log 2>&1 || { tail -20 rust.log; exit 1; }
grep '^test result:' rust.log
