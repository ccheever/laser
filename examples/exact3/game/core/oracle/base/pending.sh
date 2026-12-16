#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/pending_fixture.py")
cp "$g/oracle/base/pending.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/pending.rs" -o "$out/pending-observer"
PENDING_ABI="$out/shared/pending-abi/pending_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/pending_client.rs" -Lnative="$out/shared" -lstatic=pending -o "$out/pending-client"
cd "$out"
./pending-observer > pending-rust.txt
cmp "$g/oracle/base/pending.txt" pending-rust.txt
./pending-client > pending-k.txt
cmp pending-rust.txt pending-k.txt
for fault in skip replace; do
    GC_PENDING_CONTROL="$fault" ./pending-client > "pending-$fault.txt"
    if cmp -s pending-rust.txt "pending-$fault.txt"; then
        echo "accepted pending $fault" >&2
        exit 1
    fi
    echo "refused pending $fault"
done
