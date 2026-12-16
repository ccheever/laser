#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/notes"
cd "$out/notes"
cp ../entities/notes.{save,hashes} .
cmp notes.hashes "$here/notes.hashes"
sha256sum -c "$here/notes.sha256"
(
    cd "$here/../../.."
    mapfile -t parts < base/join
    mapfile -t maps < pages/join
    python3 "$here/../save_name.py"
    cat "${parts[@]}" delivery/reader.lsrk delivery/vendor/game/data/{codec,shape}.lsrk \
        saves/{head,parse,write}.lsrk "${maps[@]/#/pages/}" \
        world/vendor/game/store/{types,query/dense,store/allocator,save/staged,base/page/table,base/page/decode}.lsrk \
        world/dense/{geometry,twins,digest}.lsrk world/{world,staged}.lsrk \
        "$here/../checkpoints/"{wire,load}.lsrk "$here/"{digest,frame,replay}.lsrk
) > driver.lsrk
python3 "$here/vectors.py"
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
"$LASER" test notes_tests.lsrk --target=native64 | tee tests.log
python3 "$here/../sweep.py" "$here/mutate.py" -- driver.lsrk notes.bin "$here/wasm.mjs" "$here/check.sh" | tee mutations.log
