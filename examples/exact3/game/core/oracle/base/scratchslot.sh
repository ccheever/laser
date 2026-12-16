#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/scratchslot_fixture.py")
cp "$g/oracle/base/scratchslot.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/scratchslot.rs" -o "$out/scratchslot"
SCRATCHSLOT_ABI="$out/shared/scratchslot-abi/scratchslot_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/scratchslot_client.rs" -Lnative="$out/shared" -lstatic=scratchslot -o "$out/scratchslot-client"
cd "$out"
./scratchslot > scratchslot-rust.txt 2> scratchslot-input.txt
cmp "$g/oracle/base/scratchslot-input.txt" scratchslot-input.txt
cmp "$g/oracle/base/scratchslot.txt" scratchslot-rust.txt
./scratchslot-client > scratchslot-k.txt
cmp scratchslot-rust.txt scratchslot-k.txt
for fault in skip replace; do
    GC_SCRATCHSLOT_CONTROL="$fault" ./scratchslot-client > "scratchslot-$fault.txt"
    if cmp -s scratchslot-rust.txt "scratchslot-$fault.txt"; then
        echo "accepted scratchslot $fault" >&2
        exit 1
    fi
    echo "refused scratchslot $fault"
done
