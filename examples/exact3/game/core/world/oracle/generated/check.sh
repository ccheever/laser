#!/bin/bash
set -euo pipefail
out=${1:?scratch directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
world="$(cd "$here/../.." && pwd -P)"
mkdir "$out/generated"
cd "$out/generated"
# Expose the private operations to the differential without changing their bodies.
python3 - "$world" <<'PY'
from pathlib import Path
import sys
w = Path(sys.argv[1])
parts = (w/'join').read_text().splitlines()
paths = [w.parent/'types.lsrk'] + [w/p for p in parts[:parts.index('transform.lsrk')+1]]
s = '\n'.join(p.read_text() for p in paths)
for name in ('world_staging', 'staging_stage', 'staging_commit', 'world_despawn', 'world_release_breaks'):
    marker = f'\nfn gc_{name}('
    assert s.count(marker) == 1
    s = s.replace(marker, f'\n@export_abi\npub fn gc_{name}(')
Path('staging.lsrk').write_text(s)
PY
"$LASER" build staging.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libstaging.a > build.log
mapfile -t libs < "$out/libs"
work=$PWD
cd "$RUST_TREE/game"
GC_ABI="$work/abi/staging.rs" rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" -Lnative="$work" -lstatic=staging "$here/rows.rs" -o "$work/rows"
cd "$work"
./rows | tee counts.json
