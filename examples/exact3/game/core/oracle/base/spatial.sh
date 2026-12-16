#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/spatial_fixture.py")
cp "$g/oracle/base/spatial.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/spatial.rs" -o "$out/spatial"
SPATIAL_ABI="$out/shared/spatial-abi/spatial_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/spatial_client.rs" -Lnative="$out/shared" -lstatic=spatial -o "$out/spatial-client"
cd "$out"
./spatial > spatial-rust.txt 2> spatial-input.txt
cmp "$g/oracle/base/spatial-input.txt" spatial-input.txt
cmp "$g/oracle/base/spatial.txt" spatial-rust.txt
./spatial-client > spatial-k.txt
cmp spatial-rust.txt spatial-k.txt
for fault in skip replace; do
    GC_SPATIAL_CONTROL="$fault" ./spatial-client > "spatial-$fault.txt"
    if cmp -s spatial-rust.txt "spatial-$fault.txt"; then
        echo "accepted spatial $fault" >&2
        exit 1
    fi
    echo "refused spatial $fault"
done
