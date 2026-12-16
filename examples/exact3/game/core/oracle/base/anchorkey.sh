#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/anchorkey_fixture.py")
cp "$g/oracle/base/anchorkey.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/anchorkey.rs" -o "$out/anchorkey"
ANCHORKEY_ABI="$out/shared/anchorkey-abi/anchorkey_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/anchorkey_client.rs" -Lnative="$out/shared" -lstatic=anchorkey -o "$out/anchorkey-client"
cd "$out"
./anchorkey > anchorkey-rust.txt 2> anchorkey-input.txt
cmp "$g/oracle/base/anchorkey-input.txt" anchorkey-input.txt
cmp "$g/oracle/base/anchorkey.txt" anchorkey-rust.txt
./anchorkey-client > anchorkey-k.txt
cmp anchorkey-rust.txt anchorkey-k.txt
for fault in skip replace; do
    GC_ANCHORKEY_CONTROL="$fault" ./anchorkey-client > "anchorkey-$fault.txt"
    if cmp -s anchorkey-rust.txt "anchorkey-$fault.txt"; then
        echo "accepted anchorkey $fault" >&2
        exit 1
    fi
    echo "refused anchorkey $fault"
done
