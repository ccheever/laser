#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$g/oracle/base/payload.rs" -o "$out/payload"
PAYLOAD_ABI="$out/shared/payload-abi/payload_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/payload_client.rs" -Lnative="$out/shared" -lstatic=payload -o "$out/payload-client"
cd "$out"
./payload > payload-rust.txt
cmp "$g/oracle/base/payload.txt" payload-rust.txt
./payload-client > payload-k.txt
cmp payload-rust.txt payload-k.txt
for fault in skip replace; do
    GC_PAYLOAD_CONTROL="$fault" ./payload-client > "payload-$fault.txt"
    if cmp -s payload-rust.txt "payload-$fault.txt"; then
        echo "accepted payload $fault" >&2
        exit 1
    fi
    echo "refused payload $fault"
done
