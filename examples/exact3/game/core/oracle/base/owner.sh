#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
cp "$g/oracle/base/owner.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/owner.rs" -o "$out/owner"
OWNER_ABI="$out/shared/owner-abi/owner_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/owner_client.rs" -Lnative="$out/shared" -lstatic=owner -o "$out/owner-client"
cd "$out"
./owner > owner-rust.txt
cmp "$g/oracle/base/owner.txt" owner-rust.txt
./owner-client > owner-k.txt
cmp owner-rust.txt owner-k.txt
for fault in skip replace; do
    GC_OWNER_CONTROL="$fault" ./owner-client > "owner-$fault.txt"
    if cmp -s owner-rust.txt "owner-$fault.txt"; then
        echo "accepted owner $fault" >&2
        exit 1
    fi
    echo "refused owner $fault"
done
