#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/factory_fixture.py")
cp "$g/oracle/base/factory.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/factory.rs" -o "$out/factory"
FACTORY_ABI="$out/shared/factory-abi/factory_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/factory_client.rs" -Lnative="$out/shared" -lstatic=factory -o "$out/factory-client"
cd "$out"
./factory > factory-rust.txt 2> factory-input.txt
cmp "$g/oracle/base/factory-input.txt" factory-input.txt
cmp "$g/oracle/base/factory.txt" factory-rust.txt
./factory-client > factory-k.txt
cmp factory-rust.txt factory-k.txt
for fault in skip replace; do
    GC_FACTORY_CONTROL="$fault" ./factory-client > "factory-$fault.txt"
    if cmp -s factory-rust.txt "factory-$fault.txt"; then
        echo "accepted factory $fault" >&2
        exit 1
    fi
    echo "refused factory $fault"
done
