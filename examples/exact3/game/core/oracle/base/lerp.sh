#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
cp "$g/oracle/base/lerp.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/lerp.rs" -o "$out/lerp"
LERP_ABI="$out/shared/lerp-abi/lerp_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/lerp_client.rs" -Lnative="$out/shared" -lstatic=lerp -o "$out/lerp-client"
cd "$out"
./lerp > lerp-rust.txt
cmp "$g/oracle/base/lerp.txt" lerp-rust.txt
./lerp-client > lerp-k.txt
cmp lerp-rust.txt lerp-k.txt
for fault in skip replace; do
    GC_LERP_CONTROL="$fault" ./lerp-client > "lerp-$fault.txt"
    if cmp -s lerp-rust.txt "lerp-$fault.txt"; then
        echo "accepted lerp $fault" >&2
        exit 1
    fi
    echo "refused lerp $fault"
done
