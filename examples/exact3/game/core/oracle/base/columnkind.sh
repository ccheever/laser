#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/columnkind_fixture.py")
cp "$g/oracle/base/columnkind.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/columnkind.rs" -o "$out/columnkind"
COLUMNKIND_ABI="$out/shared/columnkind-abi/columnkind_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/columnkind_client.rs" -Lnative="$out/shared" -lstatic=columnkind -o "$out/columnkind-client"
cd "$out"
./columnkind > columnkind-rust.txt 2> columnkind-input.txt
cmp "$g/oracle/base/columnkind-input.txt" columnkind-input.txt
cmp "$g/oracle/base/columnkind.txt" columnkind-rust.txt
./columnkind-client > columnkind-k.txt
cmp columnkind-rust.txt columnkind-k.txt
for fault in skip replace; do
    GC_COLUMNKIND_CONTROL="$fault" ./columnkind-client > "columnkind-$fault.txt"
    if cmp -s columnkind-rust.txt "columnkind-$fault.txt"; then
        echo "accepted columnkind $fault" >&2
        exit 1
    fi
    echo "refused columnkind $fault"
done
