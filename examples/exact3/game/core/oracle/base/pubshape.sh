#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/pubshape_fixture.py")
cp "$g/oracle/base/pubshape.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/pubshape.rs" -o "$out/pubshape"
PUBSHAPE_ABI="$out/shared/pubshape-abi/pubshape_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/pubshape_client.rs" -Lnative="$out/shared" -lstatic=pubshape -o "$out/pubshape-client"
cd "$out"
./pubshape > pubshape-rust.txt 2> pubshape-input.txt
cmp "$g/oracle/base/pubshape-input.txt" pubshape-input.txt
cmp "$g/oracle/base/pubshape.txt" pubshape-rust.txt
./pubshape-client > pubshape-k.txt
cmp pubshape-rust.txt pubshape-k.txt
for fault in skip replace; do
    GC_PUBSHAPE_CONTROL="$fault" ./pubshape-client > "pubshape-$fault.txt"
    if cmp -s pubshape-rust.txt "pubshape-$fault.txt"; then
        echo "accepted pubshape $fault" >&2
        exit 1
    fi
    echo "refused pubshape $fault"
done
