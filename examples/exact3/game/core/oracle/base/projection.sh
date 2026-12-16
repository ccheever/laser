#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/projection_fixture.py")
cp "$g/oracle/base/projection.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/projection.rs" -o "$out/projection"
PROJECTION_ABI="$out/shared/projection-abi/projection_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/projection_client.rs" -Lnative="$out/shared" -lstatic=projection -o "$out/projection-client"
cd "$out"
./projection > projection-rust.txt 2> projection-input.txt
cmp "$g/oracle/base/projection-input.txt" projection-input.txt
cmp "$g/oracle/base/projection.txt" projection-rust.txt
./projection-client > projection-k.txt
cmp projection-rust.txt projection-k.txt
for fault in skip replace; do
    GC_PROJECTION_CONTROL="$fault" ./projection-client > "projection-$fault.txt"
    if cmp -s projection-rust.txt "projection-$fault.txt"; then
        echo "accepted projection $fault" >&2
        exit 1
    fi
    echo "refused projection $fault"
done
