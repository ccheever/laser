#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
cp "$g/oracle/base/loadhook.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/loadhook.rs" -o "$out/loadhook"
LOADHOOK_ABI="$out/shared/loadhook-abi/loadhook_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/loadhook_client.rs" -Lnative="$out/shared" -lstatic=loadhook -o "$out/loadhook-client"
cd "$out"
./loadhook > loadhook-rust.txt 2> loadhook-input.txt
cmp "$g/oracle/base/loadhook-input.txt" loadhook-input.txt
cmp "$g/oracle/base/loadhook.txt" loadhook-rust.txt
./loadhook-client > loadhook-k.txt
cmp loadhook-rust.txt loadhook-k.txt
for fault in skip replace; do
    GC_LOADHOOK_CONTROL="$fault" ./loadhook-client > "loadhook-$fault.txt"
    if cmp -s loadhook-rust.txt "loadhook-$fault.txt"; then
        echo "accepted loadhook $fault" >&2
        exit 1
    fi
    echo "refused loadhook $fault"
done
