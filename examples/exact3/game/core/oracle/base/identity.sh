#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/identity_fixture.py")
cp "$g/oracle/base/identity.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/identity.rs" -o "$out/identity"
IDENTITY_ABI="$out/shared/identity-abi/identity_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/identity_client.rs" -Lnative="$out/shared" -lstatic=identity -o "$out/identity-client"
cd "$out"
./identity > identity-rust.txt 2> identity-input.txt
cmp "$g/oracle/base/identity-input.txt" identity-input.txt
cmp "$g/oracle/base/identity.txt" identity-rust.txt
./identity-client > identity-k.txt
cmp identity-rust.txt identity-k.txt
for fault in skip replace; do
    GC_IDENTITY_CONTROL="$fault" ./identity-client > "identity-$fault.txt"
    if cmp -s identity-rust.txt "identity-$fault.txt"; then
        echo "accepted identity $fault" >&2
        exit 1
    fi
    echo "refused identity $fault"
done
