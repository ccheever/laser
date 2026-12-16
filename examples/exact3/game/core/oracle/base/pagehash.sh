#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/pagehash_fixture.py")
cp "$g/oracle/base/pagehash.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/pagehash.rs" -o "$out/pagehash"
PAGEHASH_ABI="$out/shared/pagehash-abi/pagehash_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/pagehash_client.rs" -Lnative="$out/shared" -lstatic=pagehash -o "$out/pagehash-client"
cd "$out"
./pagehash > pagehash-rust.txt 2> pagehash-input.txt
cmp "$g/oracle/base/pagehash-input.txt" pagehash-input.txt
cmp "$g/oracle/base/pagehash.txt" pagehash-rust.txt
./pagehash-client > pagehash-k.txt
cmp pagehash-rust.txt pagehash-k.txt
for fault in skip replace; do
    GC_PAGEHASH_CONTROL="$fault" ./pagehash-client > "pagehash-$fault.txt"
    if cmp -s pagehash-rust.txt "pagehash-$fault.txt"; then
        echo "accepted pagehash $fault" >&2
        exit 1
    fi
    echo "refused pagehash $fault"
done
