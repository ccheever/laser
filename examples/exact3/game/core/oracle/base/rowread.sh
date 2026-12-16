#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/rowread_fixture.py")
cp "$g/oracle/base/rowread.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/rowread.rs" -o "$out/rowread"
ROWREAD_ABI="$out/shared/rowread-abi/rowread_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/rowread_client.rs" -Lnative="$out/shared" -lstatic=rowread -o "$out/rowread-client"
cd "$out"
./rowread > rowread-rust.txt 2> rowread-input.txt
cmp "$g/oracle/base/rowread-input.txt" rowread-input.txt
cmp "$g/oracle/base/rowread.txt" rowread-rust.txt
./rowread-client > rowread-k.txt
cmp rowread-rust.txt rowread-k.txt
for fault in skip replace; do
    GC_ROWREAD_CONTROL="$fault" ./rowread-client > "rowread-$fault.txt"
    if cmp -s rowread-rust.txt "rowread-$fault.txt"; then
        echo "accepted rowread $fault" >&2
        exit 1
    fi
    echo "refused rowread $fault"
done
