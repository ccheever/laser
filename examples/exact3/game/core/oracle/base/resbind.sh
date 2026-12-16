#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/resbind_fixture.py")
cp "$g/oracle/base/resbind.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/resbind.rs" -o "$out/resbind"
RESBIND_ABI="$out/shared/resbind-abi/resbind_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/resbind_client.rs" -Lnative="$out/shared" -lstatic=resbind -o "$out/resbind-client"
cd "$out"
./resbind > resbind-rust.txt 2> resbind-input.txt
cmp "$g/oracle/base/resbind-input.txt" resbind-input.txt
cmp "$g/oracle/base/resbind.txt" resbind-rust.txt
./resbind-client > resbind-k.txt
cmp resbind-rust.txt resbind-k.txt
for fault in skip replace; do
    GC_RESBIND_CONTROL="$fault" ./resbind-client > "resbind-$fault.txt"
    if cmp -s resbind-rust.txt "resbind-$fault.txt"; then
        echo "accepted resbind $fault" >&2
        exit 1
    fi
    echo "refused resbind $fault"
done
