#!/bin/bash
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cd "$out/drift"
sha256sum -c "$here/frame.sha256"
(
    cd "$here/../../.."
    mapfile -t parts < base/join
    python3 "$here/../save_name.py"
    cat "${parts[@]}" delivery/reader.lsrk delivery/vendor/game/data/{codec,shape}.lsrk \
        saves/{head,parse,write}.lsrk world/vendor/game/store/{types,query/dense,store/allocator,save/staged}.lsrk \
        world/dense/{geometry,twins,digest}.lsrk world/{world,staged,body_pages}.lsrk \
        world/oracle/vendor/{turn_types,turn}.lsrk world/oracle/checkpoints/wire.lsrk \
        "$here"/{move,digest,frame,wide}.lsrk
) > frame_driver.lsrk
python3 "$here/frame.py"
"$LASER" build frame_driver.lsrk --lean --release --target=wasm32 -o frame.wasm
node "$here/frame.mjs" | tee frame-wasm.log
node "$here/wide.mjs" | tee wide-wasm.log
"$LASER" test narrow_tests.lsrk --target=native64 | tee frame-tests.log
python3 "$here/../sweep.py" "$here/frame_mutate.py" -- frame_driver.lsrk narrow.save wide.bin "$here/frame.mjs" "$here/wide.mjs" "$here/frame.sh" | tee frame-mutations.log
