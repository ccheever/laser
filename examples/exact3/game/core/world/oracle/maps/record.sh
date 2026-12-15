#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/maps"
cd "$out/maps"
python3 - "$here" <<'PY'
from pathlib import Path
import os, sys
src = (Path(os.environ['RUST_TREE'])/'game/core/tests/miri.rs').read_text()
start = src.index('#[test]\nfn small_paged_map_splits_removes_and_preserves_forks()')
fixture = src[start:src.index('\n}', start)+2]
name = 'exact_game_core::PagedMap::<u32, u32>::new()'
assert fixture.count(name) == 1
Path('record.rs').write_text((Path(sys.argv[1])/'record.rs').read_text() +
                             '\n' + fixture.replace(name, 'Observed::new()') + '\n')
PY
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
rustc --edition 2021 --test -C overflow-checks=yes \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/maps/record.rs" -o "$out/maps/record"
cd "$out/maps"
./record --test-threads=1 > rust.log 2>&1 || { tail -16 rust.log; exit 1; }
grep '^test result:' rust.log
