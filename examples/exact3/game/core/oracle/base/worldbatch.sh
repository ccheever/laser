#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/worldbatch_fixture.py")
cp "$g/oracle/base/worldbatch.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/worldbatch.rs" -o "$out/worldbatch"
WORLDBATCH_ABI="$out/shared/worldbatch-abi/worldbatch_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/worldbatch_client.rs" -Lnative="$out/shared" -lstatic=worldbatch -o "$out/worldbatch-client"
cd "$out"
./worldbatch > worldbatch-rust.txt 2> worldbatch-input.txt
cmp "$g/oracle/base/worldbatch-input.txt" worldbatch-input.txt
cmp "$g/oracle/base/worldbatch.txt" worldbatch-rust.txt
./worldbatch-client > worldbatch-k.txt
cmp worldbatch-rust.txt worldbatch-k.txt
for fault in skip replace; do
    GC_WORLDBATCH_CONTROL="$fault" ./worldbatch-client > "worldbatch-$fault.txt"
    if cmp -s worldbatch-rust.txt "worldbatch-$fault.txt"; then
        echo "accepted worldbatch $fault" >&2
        exit 1
    fi
    echo "refused worldbatch $fault"
done
