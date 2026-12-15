#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$out/scratch-target"
export GC_HASH_LOG="$out/hash-seed.txt" GC_SCRATCH_LOG="$out/hash-loans"
cd "$out/scratch-source/game"
cat core/tests/paged.rs "$here/seed.rs" "$here/../restore/seed.rs" "$here/../writes/seed.rs" > "$out/hash-seed.rs"
cargo build --offline --locked -p exact-game-core -p exact-game-store --message-format=json > "$out/hash-libs.jsonl"
mapfile -t libs < <(python3 - "$out/hash-libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
paths = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(paths):
    print('-Ldependency=' + str(path))
PY
)
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test --crate-name hash_seed \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    --extern exact_game_store="$CARGO_TARGET_DIR/debug/libexact_game_store.rlib" \
    "${libs[@]}" "$out/hash-seed.rs" -o "$out/hash-seed"
cd "$out"
./hash-seed --exact missing_page_and_cached_ordinary > hash-seed.log 2>&1 || {
    tail -25 hash-seed.log
    exit 1
}
grep '^test result:' hash-seed.log
test -s hash-seed.txt
