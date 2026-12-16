#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/seal_fixture.py")
cp "$g/oracle/base/seal.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/seal.rs" -o "$out/seal"
SEAL_ABI="$out/shared/seal-abi/seal_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/seal_client.rs" -Lnative="$out/shared" -lstatic=seal -o "$out/seal-client"
cd "$out"
./seal > seal-rust.txt 2> seal-input.txt
cmp "$g/oracle/base/seal-input.txt" seal-input.txt
cmp "$g/oracle/base/seal.txt" seal-rust.txt
./seal-client > seal-k.txt
cmp seal-rust.txt seal-k.txt
for fault in skip replace; do
    GC_SEAL_CONTROL="$fault" ./seal-client > "seal-$fault.txt"
    if cmp -s seal-rust.txt "seal-$fault.txt"; then
        echo "accepted seal $fault" >&2
        exit 1
    fi
    echo "refused seal $fault"
done
