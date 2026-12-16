#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/calls_fixture.py")
cp "$g/oracle/base/calls.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/calls.rs" -o "$out/calls"
CALLS_ABI="$out/shared/calls-abi/calls_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/calls_client.rs" -Lnative="$out/shared" -lstatic=calls -o "$out/calls-client"
cd "$out"
./calls > calls-rust.txt
cmp "$g/oracle/base/calls.txt" calls-rust.txt
./calls-client > calls-k.txt
cmp calls-rust.txt calls-k.txt
for fault in skip replace; do
    GC_CALLS_CONTROL="$fault" ./calls-client > "calls-$fault.txt"
    if cmp -s calls-rust.txt "calls-$fault.txt"; then
        echo "accepted calls $fault" >&2
        exit 1
    fi
    echo "refused calls $fault"
done
