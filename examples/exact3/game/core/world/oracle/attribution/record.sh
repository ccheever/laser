#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/attribution"
cd "$out/attribution"
d=$PWD
cat "$RUST_TREE/game/core/tests/scratch.rs" "$here/observe.rs" > scratch.rs
echo 'mod scratch;' > suite.rs
mapfile -t libs < <(python3 - "$out/order/libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
dirs = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(dirs):
    print('-Ldependency=' + str(path))
PY
)
(
    cd "$RUST_TREE/game"
    CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test -C debug-assertions=yes -C overflow-checks=yes \
        --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
        "${libs[@]}" "$d/suite.rs" -o "$d/record"
)
./record --test-threads=1 > rust.log 2>&1 || { tail -20 rust.log; exit 1; }
grep '^test result:' rust.log
# Preserve the stock assertion. Detect both a new pass and a different failure.
case_name=scratch::a_failed_proof_names_only_scratch_whose_reset_changes_the_hash
status=0
./record --ignored --exact "$case_name" > ignored.log 2>&1 || status=$?
test "$status" = 101
grep -F 'left: ["suite::scratch::Buffer", "suite::scratch::Leaking"]' ignored.log
grep -F 'right: ["suite::scratch::Leaking"]' ignored.log
grep -F '0 passed; 1 failed' ignored.log
