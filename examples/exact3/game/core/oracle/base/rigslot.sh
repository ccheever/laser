#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/rigslot_fixture.py")
cp "$g/oracle/base/rigslot.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/rigslot.rs" -o "$out/rigslot"
RIGSLOT_ABI="$out/shared/rigslot-abi/rigslot_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/rigslot_client.rs" -Lnative="$out/shared" -lstatic=rigslot -o "$out/rigslot-client"
cd "$out"
./rigslot > rigslot-rust.txt 2> rigslot-input.txt
cmp "$g/oracle/base/rigslot-input.txt" rigslot-input.txt
cmp "$g/oracle/base/rigslot.txt" rigslot-rust.txt
./rigslot-client > rigslot-k.txt
cmp rigslot-rust.txt rigslot-k.txt
for fault in skip replace; do
    GC_RIGSLOT_CONTROL="$fault" ./rigslot-client > "rigslot-$fault.txt"
    if cmp -s rigslot-rust.txt "rigslot-$fault.txt"; then
        echo "accepted rigslot $fault" >&2
        exit 1
    fi
    echo "refused rigslot $fault"
done
