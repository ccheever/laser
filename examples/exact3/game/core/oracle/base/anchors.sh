#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/anchors_fixture.py")
cp "$g/oracle/base/anchors.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --cfg exact_game_two_contacts --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/anchors.rs" -o "$out/anchors"
ANCHORS_ABI="$out/shared/anchors-abi/anchors_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/anchors_client.rs" -Lnative="$out/shared" -lstatic=anchors -o "$out/anchors-client"
cd "$out"
./anchors > anchors-rust.txt 2> anchors-input.txt
cmp "$g/oracle/base/anchors-input.txt" anchors-input.txt
cmp "$g/oracle/base/anchors.txt" anchors-rust.txt
./anchors-client > anchors-k.txt
cmp anchors-rust.txt anchors-k.txt
for fault in skip replace; do
    GC_ANCHORS_CONTROL="$fault" ./anchors-client > "anchors-$fault.txt"
    if cmp -s anchors-rust.txt "anchors-$fault.txt"; then
        echo "accepted anchors $fault" >&2
        exit 1
    fi
    echo "refused anchors $fault"
done
