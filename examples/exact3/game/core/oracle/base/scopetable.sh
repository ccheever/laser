#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/scopetable_fixture.py")
cp "$g/oracle/base/scopetable.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc -C debug-assertions=yes --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/scopetable.rs" -o "$out/scopetable"
SCOPETABLE_ABI="$out/shared/scopetable-abi/scopetable_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/scopetable_client.rs" -Lnative="$out/shared" -lstatic=scopetable -o "$out/scopetable-client"
cd "$out"
./scopetable > scopetable-rust.txt 2> scopetable-input.txt
cmp "$g/oracle/base/scopetable-input.txt" scopetable-input.txt
cmp "$g/oracle/base/scopetable.txt" scopetable-rust.txt
./scopetable-client > scopetable-k.txt
cmp scopetable-rust.txt scopetable-k.txt
for fault in skip replace; do
    GC_SCOPETABLE_CONTROL="$fault" ./scopetable-client > "scopetable-$fault.txt"
    if cmp -s scopetable-rust.txt "scopetable-$fault.txt"; then
        echo "accepted scopetable $fault" >&2
        exit 1
    fi
    echo "refused scopetable $fault"
done
