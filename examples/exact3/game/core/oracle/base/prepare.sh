#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/prepare_fixture.py")
cp "$g/oracle/base/prepare.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/prepare.rs" -o "$out/prepare"
PREPARE_ABI="$out/shared/prepare-abi/prepare_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/prepare_client.rs" -Lnative="$out/shared" -lstatic=prepare -o "$out/prepare-client"
cd "$out"
./prepare > prepare-rust.txt 2> prepare-input.txt
cmp "$g/oracle/base/prepare-input.txt" prepare-input.txt
cmp "$g/oracle/base/prepare.txt" prepare-rust.txt
./prepare-client > prepare-k.txt
cmp prepare-rust.txt prepare-k.txt
for fault in skip replace; do
    GC_PREPARE_CONTROL="$fault" ./prepare-client > "prepare-$fault.txt"
    if cmp -s prepare-rust.txt "prepare-$fault.txt"; then
        echo "accepted prepare $fault" >&2
        exit 1
    fi
    echo "refused prepare $fault"
done
