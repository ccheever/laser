#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/resourcewire_fixture.py")
cp "$g/oracle/base/resourceedit.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/resourceedit.rs" -o "$out/resourceedit"
RESOURCEEDIT_ABI="$out/shared/resourceedit-abi/resourceedit_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/resourceedit_client.rs" -Lnative="$out/shared" -lstatic=resourceedit -o "$out/resourceedit-client"
cd "$out"
./resourceedit > resourceedit-rust.txt 2> resourceedit-input.txt
cmp "$g/oracle/base/resourceedit-input.txt" resourceedit-input.txt
cmp "$g/oracle/base/resourceedit.txt" resourceedit-rust.txt
./resourceedit-client > resourceedit-k.txt
cmp resourceedit-rust.txt resourceedit-k.txt
for fault in skip replace; do
    GC_RESOURCEEDIT_CONTROL="$fault" ./resourceedit-client > "resourceedit-$fault.txt"
    if cmp -s resourceedit-rust.txt "resourceedit-$fault.txt"; then
        echo "accepted resourceedit $fault" >&2
        exit 1
    fi
    echo "refused resourceedit $fault"
done
