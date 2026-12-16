#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/bake_fixture.py")
cp "$g/oracle/base/bake.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/bake.rs" -o "$out/bake"
BAKE_ABI="$out/shared/bake-abi/bake_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/bake_client.rs" -Lnative="$out/shared" -lstatic=bake -o "$out/bake-client"
cd "$out"
./bake > bake-rust.txt 2> bake-input.txt
cmp "$g/oracle/base/bake-input.txt" bake-input.txt
cmp "$g/oracle/base/bake.txt" bake-rust.txt
./bake-client > bake-k.txt
cmp bake-rust.txt bake-k.txt
for fault in skip replace; do
    GC_BAKE_CONTROL="$fault" ./bake-client > "bake-$fault.txt"
    if cmp -s bake-rust.txt "bake-$fault.txt"; then
        echo "accepted bake $fault" >&2
        exit 1
    fi
    echo "refused bake $fault"
done
