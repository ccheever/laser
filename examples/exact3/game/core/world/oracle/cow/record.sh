#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/cow"
cd "$out/cow"
export CARGO_PROFILE_DEV_DEBUG=0
python3 - "$here" <<'PY'
from pathlib import Path
import os, sys
s = (Path(os.environ['RUST_TREE']) / 'game/core/tests/cow_paging_020.rs').read_text()
for sim, page, held in [('sim_no_cp', 512, 'false'), ('sim_512', 512, 'true'), ('sim_64', 64, 'true')]:
    target = f'{sim}.step(1);'
    assert s.count(target) == 1
    s = s.replace(target, target + f'\n    observe(&{sim}, 8192, {page}, {held}, "step");')
s = s.replace('let after_reset =', 'observe(&sim_512, 8192, 512, true, "reset");\n    let after_reset =')
Path('cow.rs').write_text(s + '\n' + (Path(sys.argv[1]) / 'record.rs').read_text())
PY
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
    "${libs[@]}" "$work/cow.rs" -o "$work/record"
cd "$work"
./record --test-threads=1 > rust.log 2>&1 || { tail -15 rust.log; exit 1; }
grep '^test result:' rust.log
