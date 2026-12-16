#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/payloadread_fixture.py")
cp "$g/oracle/base/payloadread.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/payloadread.rs" -o "$out/payloadread"
PAYLOADREAD_ABI="$out/shared/payloadread-abi/payloadread_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/payloadread_client.rs" -Lnative="$out/shared" -lstatic=payloadread -o "$out/payloadread-client"
cd "$out"
./payloadread > payloadread-rust.txt 2> payloadread-input.txt
cmp "$g/oracle/base/payloadread-input.txt" payloadread-input.txt
cmp "$g/oracle/base/payloadread.txt" payloadread-rust.txt
./payloadread-client > payloadread-k.txt
cmp payloadread-rust.txt payloadread-k.txt
for fault in skip replace; do
    GC_PAYLOADREAD_CONTROL="$fault" ./payloadread-client > "payloadread-$fault.txt"
    if cmp -s payloadread-rust.txt "payloadread-$fault.txt"; then
        echo "accepted payloadread $fault" >&2
        exit 1
    fi
    echo "refused payloadread $fault"
done
