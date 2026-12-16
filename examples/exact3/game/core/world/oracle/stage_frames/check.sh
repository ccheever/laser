#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/stage_frames_check"
cd "$out/stage_frames_check"
cp ../{stage_hashes.txt,staging.txt,stage_frames} .
cmp stage_hashes.txt "$here/stage_hashes.txt"
sha256sum -c "$here/frames.sha256"
(
    cd "$here/../../.."
    mapfile -t parts < base/join
    python3 "$here/../save_name.py"
    cat "${parts[@]}" delivery/reader.lsrk delivery/vendor/game/data/{codec,shape}.lsrk \
        saves/{head,parse,write}.lsrk world/vendor/game/store/{types,query/dense,store/allocator,save/staged}.lsrk \
        world/dense/{geometry,twins,digest}.lsrk world/{world,staged}.lsrk \
        "$here/../replay.lsrk" "$here/../checkpoints/wire.lsrk" "$here"/{digest,frame,replay}.lsrk
) > driver.lsrk
python3 "$here/vectors.py"
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
"$LASER" test frame_tests.lsrk --target=native64 | tee tests.log
python3 "$here/../sweep.py" "$here/mutate.py" -- driver.lsrk stage.bin "$here/wasm.mjs" "$here/check.sh" | tee mutations.log
