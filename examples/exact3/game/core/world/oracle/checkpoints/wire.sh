#!/bin/bash
# Run in the directory containing the checked Rust saves.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
(
    cd "$here/../../.."
    mapfile -t parts < base/join
    cat "${parts[@]}" delivery/reader.lsrk delivery/vendor/game/data/codec.lsrk \
        saves/write.lsrk world/vendor/game/store/{types,query/dense,store/allocator}.lsrk \
        world/dense/{geometry,twins}.lsrk "$here/wire.lsrk"
) > wire.lsrk
python3 "$here/wire.py"
"$LASER" test wire_tests.lsrk --target=native64 | tee wire-tests.log
"$LASER" build wire.lsrk --lean --release --target=native64 --emit-abi wire_abi --static-lib libwire.a > wire-build.log
"$LASER" build wire.lsrk --lean --release --target=wasm32 -o wire.wasm
cp "$here/wire.rs" .
d="$PWD"
(
    cd "$RUST_TREE/game"
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "$d/wire.rs" -Lnative="$d" -lstatic=wire -o "$d/checkwire"
)
./checkwire | tee native-save.log
node "$here/wire.mjs" | tee wasm-save.log
python3 "$here/../sweep.py" "$here/wire_mutate.py" -- wire.lsrk save-* "$here/wire.mjs" "$here/wire.sh" | tee wire-mutations.log
