#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/pubvalue_fixture.py")
cp "$g/oracle/base/pubvalue.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/pubvalue.rs" -o "$out/pubvalue"
PUBVALUE_ABI="$out/shared/pubvalue-abi/pubvalue_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/pubvalue_client.rs" -Lnative="$out/shared" -lstatic=pubvalue -o "$out/pubvalue-client"
cd "$out"
./pubvalue > pubvalue-rust.txt 2> pubvalue-input.txt
cmp "$g/oracle/base/pubvalue-input.txt" pubvalue-input.txt
cmp "$g/oracle/base/pubvalue.txt" pubvalue-rust.txt
./pubvalue-client > pubvalue-k.txt
cmp pubvalue-rust.txt pubvalue-k.txt
for fault in skip replace; do
    GC_PUBVALUE_CONTROL="$fault" ./pubvalue-client > "pubvalue-$fault.txt"
    if cmp -s pubvalue-rust.txt "pubvalue-$fault.txt"; then
        echo "accepted pubvalue $fault" >&2
        exit 1
    fi
    echo "refused pubvalue $fault"
done
