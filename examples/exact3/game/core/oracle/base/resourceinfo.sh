#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/resourceinfo_fixture.py")
cp "$g/oracle/base/resourceinfo.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/resourceinfo.rs" -o "$out/resourceinfo"
RESOURCEINFO_ABI="$out/shared/resourceinfo-abi/resourceinfo_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/resourceinfo_client.rs" -Lnative="$out/shared" -lstatic=resourceinfo -o "$out/resourceinfo-client"
cd "$out"
./resourceinfo > resourceinfo-rust.txt 2> resourceinfo-input.txt
cmp "$g/oracle/base/resourceinfo-input.txt" resourceinfo-input.txt
cmp "$g/oracle/base/resourceinfo.txt" resourceinfo-rust.txt
./resourceinfo-client > resourceinfo-k.txt
cmp resourceinfo-rust.txt resourceinfo-k.txt
for fault in skip replace; do
    GC_RESOURCEINFO_CONTROL="$fault" ./resourceinfo-client > "resourceinfo-$fault.txt"
    if cmp -s resourceinfo-rust.txt "resourceinfo-$fault.txt"; then
        echo "accepted resourceinfo $fault" >&2
        exit 1
    fi
    echo "refused resourceinfo $fault"
done
