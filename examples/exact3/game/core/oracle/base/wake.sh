#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/wake_fixture.py")
cp "$g/oracle/base/wake.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_store="$(cat "$out/wake-store")" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/wake.rs" -o "$out/wake"
WAKE_ABI="$out/shared/wake-abi/wake_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/wake_client.rs" -Lnative="$out/shared" -lstatic=wake -o "$out/wake-client"
cd "$out"
./wake > wake-rust.txt 2> wake-input.txt
cmp "$g/oracle/base/wake-input.txt" wake-input.txt
cmp "$g/oracle/base/wake.txt" wake-rust.txt
./wake-client > wake-k.txt
cmp wake-rust.txt wake-k.txt
for fault in skip replace; do
    GC_WAKE_CONTROL="$fault" ./wake-client > "wake-$fault.txt"
    if cmp -s wake-rust.txt "wake-$fault.txt"; then
        echo "accepted wake $fault" >&2
        exit 1
    fi
    echo "refused wake $fault"
done
