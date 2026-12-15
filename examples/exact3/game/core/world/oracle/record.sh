#!/bin/bash
set -euo pipefail
out=${1:?output directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cd "$out"
mkdir trace
python3 "$here/harvest.py"
cd "$RUST_TREE/game"
rustc --version > "$out/rust-version"
cargo build --offline --locked --release -p exact-game-core --message-format=json > "$out/cargo.jsonl"
mapfile -t libs < <(python3 - "$out/cargo.jsonl" <<'PY'
import json, sys
from pathlib import Path
artifacts = [json.loads(row) for row in open(sys.argv[1])]
dirs = {str(Path(f).parent) for a in artifacts for f in a.get("filenames", [])}
for path in sorted(dirs):
    print("-Ldependency=" + path)
PY
)
printf '%s\n' "${libs[@]}" > "$out/libs"
rustc --edition 2021 --test -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/staged.rs" -o "$out/staged"
cd "$out"
./staged --test-threads=1 | tee fixtures.log
python3 "$here/vectors.py"
