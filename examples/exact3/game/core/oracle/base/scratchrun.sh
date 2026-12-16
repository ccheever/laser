#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
cd "$RUST_TREE/game"
cargo build --locked --offline -p exact-game-core --message-format=json >"$out/scratchrun-libs.jsonl"
mapfile -t libs < <(python3 - "$out/scratchrun-libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
paths = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(paths):
    print('-Ldependency=' + str(path))
PY
)
(cd "$out"; python3 "$g/oracle/base/scratchrun_fixture.py")
cp "$g/oracle/base/scratchrun.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc -C debug-assertions=yes --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
    "${libs[@]}" "$out/scratchrun.rs" -o "$out/scratchrun"
SCRATCHRUN_ABI="$out/shared/scratchrun-abi/scratchrun_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/scratchrun_client.rs" -Lnative="$out/shared" -lstatic=scratchrun -o "$out/scratchrun-client"
cd "$out"
./scratchrun > scratchrun-rust.txt 2> scratchrun-input.txt
cmp "$g/oracle/base/scratchrun-input.txt" scratchrun-input.txt
cmp "$g/oracle/base/scratchrun.txt" scratchrun-rust.txt
./scratchrun-client > scratchrun-k.txt
cmp scratchrun-rust.txt scratchrun-k.txt
for fault in skip replace; do
    GC_SCRATCHRUN_CONTROL="$fault" ./scratchrun-client > "scratchrun-$fault.txt"
    if cmp -s scratchrun-rust.txt "scratchrun-$fault.txt"; then
        echo "accepted scratchrun $fault" >&2
        exit 1
    fi
    echo "refused scratchrun $fault"
done
