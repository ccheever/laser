#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/resource_text"
cd "$out/resource_text"
d="$PWD"
cp "$here/observe.rs" resource_text.rs
cat > driver.rs <<'EOF'
mod resource_text;
fn main() { print!("{}", resource_text::observe()); }
EOF
mapfile -t libs < <(python3 - "$out/order/libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
items = [json.loads(line) for line in open(sys.argv[1])]
dirs = {Path(f).parent for item in items for f in item.get('filenames', [])}
store, = {f for item in items if item.get('target',{}).get('name') == 'exact_game_store'
          for f in item.get('filenames', []) if f.endswith('.rlib')}
print('--extern=exact_game_store='+store)
for path in sorted(dirs):
    print('-Ldependency=' + str(path))
PY
)
(
    cd "$RUST_TREE/game"
    CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
        "${libs[@]}" --crate-name bypass "$d/driver.rs" -o "$d/record"
)
./record > observed.txt 2> record.log
cmp observed.txt "$here/observed.txt"
python3 "$here/vectors.py"
"$LASER" test resource_text_tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/../mutate.py" resource_text -- resource_text_tests.lsrk "$here/check.sh" | tee mutations.log
