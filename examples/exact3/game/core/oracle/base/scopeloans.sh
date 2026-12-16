#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/scopeloans_fixture.py")
cp "$g/oracle/base/scopeloans.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_store="$(cat "$out/proof-store")" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/scopeloans.rs" -o "$out/scopeloans"
SCOPELOANS_ABI="$out/shared/scopeloans-abi/scopeloans_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/scopeloans_client.rs" -Lnative="$out/shared" -lstatic=scopeloans -o "$out/scopeloans-client"
cd "$out"
./scopeloans > scopeloans-rust.txt 2> scopeloans-input.txt
cmp "$g/oracle/base/scopeloans-input.txt" scopeloans-input.txt
cmp "$g/oracle/base/scopeloans.txt" scopeloans-rust.txt
./scopeloans-client > scopeloans-k.txt
cmp scopeloans-rust.txt scopeloans-k.txt
for fault in skip replace; do
    GC_SCOPELOANS_CONTROL="$fault" ./scopeloans-client > "scopeloans-$fault.txt"
    if cmp -s scopeloans-rust.txt "scopeloans-$fault.txt"; then
        echo "accepted scopeloans $fault" >&2
        exit 1
    fi
    echo "refused scopeloans $fault"
done
