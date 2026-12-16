#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
world="$(cd "$here/../.." && pwd -P)"
mkdir "$out/diagnostics"
cd "$out/diagnostics"
cat "$world/../vendor/game/data/text.lsrk" "$world/vendor/game/data/escape.lsrk" "$world/scratch_text.lsrk" > message.lsrk
"$LASER" build message.lsrk --lean --release --target=native64 --emit-abi message_abi --static-lib libmessage.a > build.log
cp "$here/message.rs" "$here/recursive.rs" .
d="$PWD"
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
    rustc --crate-name bypass --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
        "${libs[@]}" -Lnative="$d" -lstatic=message "$d/message.rs" -o "$d/checkmessage"
)
./checkmessage | tee native.log
cmp busy.txt "$here/busy.txt"
cmp message.bin "$here/message.bin"
python3 "$here/vectors.py"
"$LASER" test message_tests.lsrk --target=native64 | tee tests.log
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
python3 "$here/../sweep.py" "$here/../mutate.py" diagnostics -- message_tests.lsrk "$here/check.sh" | tee mutations.log
