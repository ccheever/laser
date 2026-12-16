#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g=$GC_ROOT
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-core -p exact-game-drift \
    --message-format=json > "$out/gamecatalog.jsonl"
mapfile -t libs < <(python3 - "$out/gamecatalog.jsonl" <<'PY'
import json, sys
from pathlib import Path
dirs = {str(Path(f).parent) for item in open(sys.argv[1]) for f in json.loads(item).get("filenames", [])}
for path in sorted(dirs):
    print("-Ldependency=" + path)
PY
)
(cd "$out"; python3 "$g/oracle/base/gamecatalog_fixture.py")
cp "$g/oracle/base/gamecatalog.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --crate-name suite --edition 2021 -O -C overflow-checks=yes \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    --extern exact_game_drift="$CARGO_TARGET_DIR/release/libexact_game_drift.rlib" \
    "${libs[@]}" "$out/gamecatalog.rs" -o "$out/gamecatalog"
GAMECATALOG_ABI="$out/shared/gamecatalog-abi/gamecatalog_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/gamecatalog_client.rs" -Lnative="$out/shared" -lstatic=gamecatalog -o "$out/gamecatalog-client"
cd "$out"
./gamecatalog > gamecatalog-rust.txt 2> gamecatalog-input.txt
cmp "$g/oracle/base/gamecatalog-input.txt" gamecatalog-input.txt
cmp "$g/oracle/base/gamecatalog.txt" gamecatalog-rust.txt
./gamecatalog-client > gamecatalog-k.txt
cmp gamecatalog-rust.txt gamecatalog-k.txt
for fault in skip replace; do
    GC_GAMECATALOG_CONTROL="$fault" ./gamecatalog-client > "gamecatalog-$fault.txt"
    if cmp -s gamecatalog-rust.txt "gamecatalog-$fault.txt"; then
        echo "accepted gamecatalog $fault" >&2
        exit 1
    fi
    echo "refused gamecatalog $fault"
done
