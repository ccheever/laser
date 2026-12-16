#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/ordkeys_fixture.py")
cp "$g/oracle/base/ordkeys.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_store="$(cat "$out/ordkeys-store")" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/ordkeys.rs" -o "$out/ordkeys"
ORDKEYS_ABI="$out/shared/ordkeys-abi/ordkeys_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/ordkeys_client.rs" -Lnative="$out/shared" -lstatic=ordkeys -o "$out/ordkeys-client"
cd "$out"
./ordkeys > ordkeys-rust.txt 2> ordkeys-input.txt
cmp "$g/oracle/base/ordkeys-input.txt" ordkeys-input.txt
cmp "$g/oracle/base/ordkeys.txt" ordkeys-rust.txt
./ordkeys-client > ordkeys-k.txt
cmp ordkeys-rust.txt ordkeys-k.txt
for fault in skip replace; do
    GC_ORDKEYS_CONTROL="$fault" ./ordkeys-client > "ordkeys-$fault.txt"
    if cmp -s ordkeys-rust.txt "ordkeys-$fault.txt"; then
        echo "accepted ordkeys $fault" >&2
        exit 1
    fi
    echo "refused ordkeys $fault"
done
