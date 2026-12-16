#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/held_fixture.py")
cp "$g/oracle/base/held.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc -C debug-assertions=yes --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/held.rs" -o "$out/held"
HELD_ABI="$out/shared/held-abi/held_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/held_client.rs" -Lnative="$out/shared" -lstatic=held -o "$out/held-client"
cd "$out"
./held > held-rust.txt 2> held-input.txt
cmp "$g/oracle/base/held-input.txt" held-input.txt
cmp "$g/oracle/base/held.txt" held-rust.txt
./held-client > held-k.txt
cmp held-rust.txt held-k.txt
for fault in skip replace; do
    GC_HELD_CONTROL="$fault" ./held-client > "held-$fault.txt"
    if cmp -s held-rust.txt "held-$fault.txt"; then
        echo "accepted held $fault" >&2
        exit 1
    fi
    echo "refused held $fault"
done
