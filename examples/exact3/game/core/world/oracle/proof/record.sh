#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
export GC_SCRATCH_LOG="$out/proof-loans" GC_PROOF_LOG="$out/proof.txt"
mkdir "$GC_SCRATCH_LOG"
cd "$out/scratch-source/game"
cat core/tests/scratch.rs "$here/seed.rs" > "$out/proof.rs"
mapfile -t libs < <(python3 - "$out/columns-libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
libs = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(libs):
    print('-Ldependency=' + str(path))
PY
)
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test --crate-name proof \
    --extern exact_game_core="$out/scratch-target/debug/libexact_game_core.rlib" \
    "${libs[@]}" "$out/proof.rs" -o "$out/proof"
cd "$out"
./proof --test-threads=1 proof > proof.log 2>&1 || { tail -30 proof.log; exit 1; }
grep '^test result:' proof.log
