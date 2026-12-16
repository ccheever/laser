#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/maker_fixture.py")
cp "$g/oracle/base/maker.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/maker.rs" -o "$out/maker"
MAKER_ABI="$out/shared/maker-abi/maker_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/maker_client.rs" -Lnative="$out/shared" -lstatic=maker -o "$out/maker-client"
cd "$out"
./maker > maker-rust.txt 2> maker-input.txt
cmp "$g/oracle/base/maker-input.txt" maker-input.txt
cmp "$g/oracle/base/maker.txt" maker-rust.txt
./maker-client > maker-k.txt
cmp maker-rust.txt maker-k.txt
for fault in skip replace; do
    GC_MAKER_CONTROL="$fault" ./maker-client > "maker-$fault.txt"
    if cmp -s maker-rust.txt "maker-$fault.txt"; then
        echo "accepted maker $fault" >&2
        exit 1
    fi
    echo "refused maker $fault"
done
