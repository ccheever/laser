#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/scratch_restore"
cd "$out/scratch_restore"
d="$PWD"
mapfile -t libs < <(python3 - "$out/order/libs.jsonl" <<'PY'
import json, sys
from pathlib import Path
dirs = {Path(f).parent for line in open(sys.argv[1]) for f in json.loads(line).get('filenames', [])}
for path in sorted(dirs):
    print('-Ldependency=' + str(path))
PY
)
python3 "$here/observe.py"
(
    cd "$RUST_TREE/game"
    CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" \
        "${libs[@]}" "$d/scratch_restore.rs" -o "$d/record"
)
./record scratch_clears_once_and_survives_restore_load_and_separate_sims --exact > record.log
grep '^test result:' record.log
cmp hashes.txt "$here/hashes.txt"
sha256sum -c "$here/scratch.sha256"
(
    cd "$here/../../.."
    mapfile -t parts < base/join
    python3 "$here/../save_name.py"
    cat "${parts[@]}" delivery/reader.lsrk delivery/vendor/game/data/{codec,shape}.lsrk \
        saves/{head,parse,write}.lsrk world/vendor/game/store/{types,query/dense,store/allocator}.lsrk \
        world/dense/{geometry,twins,digest}.lsrk world/{scratch,proof}.lsrk \
        "$here/../proof/games.lsrk" "$here/../checkpoints/wire.lsrk" "$here/schema.lsrk" "$here/replay.lsrk"
) > driver.lsrk
python3 "$here/vectors.py"
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
"$LASER" test example_tests.lsrk --target=native64 | tee tests.log
python3 "$here/../sweep.py" "$here/mutate.py" -- driver.lsrk example.bin "$here/wasm.mjs" "$here/check.sh" | tee mutations.log
