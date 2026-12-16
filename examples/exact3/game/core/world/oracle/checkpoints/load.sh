#!/bin/bash
# Called alongside wire.sh after the original fixtures and histories agree.
set -euo pipefail
out=${1:?World work directory}
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
(
    cd "$here/../../.."
    mapfile -t parts < base/join
    python3 "$here/../save_name.py"
    cat "${parts[@]}" delivery/reader.lsrk delivery/vendor/game/data/{codec,shape}.lsrk \
        saves/{head,parse}.lsrk world/vendor/game/store/{types,query/dense,store/allocator,base/page/table,base/page/decode}.lsrk \
        world/dense/{geometry,twins,digest}.lsrk "$here/load.lsrk"
) > reload.lsrk
python3 "$here/load.py"
"$LASER" test reload_tests.lsrk --target=native64 | tee load-tests.log
"$LASER" build reload.lsrk --lean --release --target=native64 --emit-abi reload_abi --static-lib libreload.a > reload-build.log
"$LASER" build reload.lsrk --lean --release --target=wasm32 -o reload.wasm
cp "$here"/{load,generate}.rs .
cmp "$RUST_TREE/game/core/tests/dense/twins.rs" dense/twins.rs
mapfile -t libs < "$out/libs"
d="$PWD"
(
    cd "$RUST_TREE/game"
    export CARGO_PKG_NAME=exact-game-core
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "$d/load.rs" -Lnative="$d" -lstatic=reload -o "$d/checkload"
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
        --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
        "${libs[@]}" -Lnative="$d" -lstatic=reload "$d/generate.rs" -o "$d/generate"
)
./checkload | tee native-load.log
node "$here/load.mjs" | tee wasm-load.log
./generate | tee generated.json
python3 "$here/../sweep.py" "$here/load_mutate.py" -- reload.lsrk save-* hashes-* "$here/load.mjs" "$here/load.sh" | tee load-mutations.log
