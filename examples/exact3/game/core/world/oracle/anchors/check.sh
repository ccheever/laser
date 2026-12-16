#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
mkdir "$out/anchors"
cd "$out/anchors"
cp ../guards/anchors.txt .
cmp anchors.txt "$here/anchors.txt"
(
    cd "$here/../../.."
    mapfile -t parts < base/join
    cat "${parts[@]}" delivery/reader.lsrk delivery/vendor/game/data/{codec,shape}.lsrk world/vendor/game/store/{types,query/dense,store/allocator,save/staged}.lsrk \
        world/dense/{geometry,twins,digest}.lsrk world/{world,staged,holds,guards}.lsrk \
        "$here/../stage_frames/digest.lsrk" "$here/replay.lsrk"
) > driver.lsrk
python3 "$here/vectors.py"
"$LASER" build driver.lsrk --lean --release --target=wasm32 -o driver.wasm
node "$here/wasm.mjs" | tee wasm.log
"$LASER" test anchor_tests.lsrk --target=native64 | tee tests.log
python3 "$here/../sweep.py" "$here/mutate.py" -- driver.lsrk anchors.bin "$here/wasm.mjs" "$here/check.sh" | tee mutations.log
