#!/bin/bash
set -euo pipefail
out=${1:?output directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cd "$out"
export GC_SCRATCH_LOG="$out/loans" CARGO_TARGET_DIR="$out/scratch-target" CARGO_PROFILE_DEV_DEBUG=0
mkdir "$GC_SCRATCH_LOG"
python3 "$here/harvest.py"
python3 "$here/../proof/observe.py" "$out/scratch-source"
python3 "$here/../hash/observe.py" "$out/scratch-source"
python3 "$here/../restore/observe.py" "$out/scratch-source"
python3 "$here/../columns/observe.py" "$out/scratch-source"
python3 "$here/../writes/observe.py" "$out/scratch-source"
python3 "$here/../directory/observe.py" "$out/scratch-source"
cd scratch-source/game
cargo test --locked --offline -p exact-game-core --test suite --test scratch_seed scratch -- --test-threads=1 > "$out/loans.log" 2>&1 || {
    tail -30 "$out/loans.log"
    exit 1
}
grep '^test result:' "$out/loans.log"
